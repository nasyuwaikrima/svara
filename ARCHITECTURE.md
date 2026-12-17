# Arsitektur Svara

Dokumen ini menjelaskan arsitektur Svara di HEAD: kompilator Svara Core yang
**self-hosted dan mandiri**. Tidak ada kode Rust, Cargo, atau bahasa
implementasi lain di jalur build. Implementasi Rust lama (interpreter
dinamis, backend natif F2, dan CLI `svara`) diarsipkan di histori Git pada
rilis 0.6.0 ke bawah dan hanya menjadi catatan sejarah.

## Prinsip

1. **Satu sumber kebenaran.** Seluruh kompilator adalah satu berkas Svara
   Core, `compiler_native/utama.svr`. Driver saat ini membaca satu unit
   kompilasi, jadi memecahnya menjadi modul harus menunggu dukungan
   multi-berkas.
2. **Tanpa runtime bersama.** Biner hasil adalah ELF64 statis yang hanya
   memakai syscall Linux langsung (`read`, `write`, `open`, `close`,
   `mmap`, `exit`). Tidak ada libc, interpreter, atau tabel simbol.
3. **Deterministik.** Output tidak mengandung timestamp, path absolut, build
   ID, atau alamat alokasi. Dua generasi terakhir kompilator harus identik
   byte demi byte.
4. **Seed diawetkan, bukan dibangun ulang.** Titik awal bootstrap adalah
   biner `seed/svarac` yang hash SHA-256-nya dicatat di
   `alat/jalankan.svr`. Fondasi ini kecil dan beku; semua perubahan
   perilaku masuk lewat `utama.svr`. Satu-satunya pengecualian adalah
   rotasi seed yang disengaja bila algoritma emisi atau sintaks sumber
   berubah (terjadi pada optimasi codegen 0.7.0, migrasi sintaks 0.8.0, dan
   sebagai langkah rilis 0.9.0; prosedurnya di
   `docs/native/bootstrap.md` §7).

## Peta Komponen

```text
seed/svarac                    Biner seed 0.9.0 (diawetkan, get-only)
   │
   │  mengompilasi compiler_native/utama.svr
   ▼
build/native/svarac-gen2       Kompilator self-hosted generasi 2
   │
   │  mengompilasi compiler_native/utama.svr
   ▼
build/native/svarac-gen3       Kompilator self-hosted generasi 3
   │
   └─ sha256(gen2) == sha256(gen3)   (mode `bangun` pada `alat/jalankan.svr`)
```

Komponen di repo:

| Komponen | Tanggung jawab |
|----------|----------------|
| `compiler_native/utama.svr` | Lexer, parser, inferensi tipe, code generator x86-64, dan penulis ELF64 — semuanya di Svara Core |
| `seed/svarac` | Biner seed beku untuk memulai bootstrap tanpa toolchain lain |
| `alat/jalankan.svr` | Alat bootstrap Svara: verifikasi hash seed (SHA-256), bangun gen2/gen3, uji corpus dan contoh, pasang/hapus `svarac` |
| `alat/format.svr` | Formatter konservatif (`svara-fmt`): normalisasi tab/spasi akhir baris/CRLF/baris kosong/newline akhir, mode `--check` untuk CI |
| `tests/native/*.svr` | Corpus Svara Core dengan kode keluar harap yang tetap |
| `docs/native/` | Spesifikasi Core, prosedur bootstrap, dan gerbang fase F0–F5 |

## Pipeline di Dalam `utama.svr`

Semua tahap berbagi satu konteks (`struct Konteks`) yang areanya dialokasikan
dengan `mmap`:

```text
berkas sumber (.svr)
   │
   ▼
lekser ──► token[] ──► parser ──► node[] (AST arena)
                                  │
                    inferensi tipe (tipe_ekspresi, forward refs)
                                  │
                                  ▼
                    codegen x86-64 ──► byte kode + relokasi
                                  │
                                  ▼
                    penulis ELF64 ──► biner statis (satu PT_LOAD)
```

Code generator menerjemahkan AST langsung ke byte mesin x86-64 (tanpa IR
terpisah) dan memakai konvensi System V AMD64 yang sama dengan backend F2:
nilai sementara di stack, `%rsp` selaras 16 byte sebelum `call`, dan
aritmetika pointer yang diskalakan menurut ukuran elemen. Logika `and`/
`or` dievaluasi short-circuit, dan `break`/`continue` memakai label
perulangan yang ditambal setelah blok selesai dikompilasi (`continue` pada
`for` menuju langkah). Literal teks dikumpulkan ke kolam byte di akhir
segmen biner hasil, dirujuk lewat relokasi `lea` rip-relatif; galat
inferensi/codegen menggagalkan kompilasi sebelum emitter ELF dipanggil.

## Invariant Penting

- Hash `seed/svarac` harus selalu sama dengan catatan di
  `alat/jalankan.svr`; perubahan seed adalah perubahan fondasi yang
  disengaja, bukan pekerjaan rutin.
- `sha256(gen2) == sha256(gen3)` adalah kontrak yang tidak bisa ditawar.
  Penyebab umumnya: alamat arena tertanam, urutan simbol/HashMap, timestamp,
  atau path absolut masuk ke output.
- Pointer hasil `mmap`/arena adalah alamat proses. Nilai seperti itu tidak
  boleh pernah ditulis ke biner hasil kompilasi.
- Emitter ELF menulis satu segmen `PT_LOAD` tanpa section header, simbol,
  debug info, atau build ID.
- Cakupan yang dijamin HEAD adalah Svara Core yang dipakai `utama.svr` dan
  corpus `tests/native/`. Fitur dinamis interpreter lama (daftar/kamus
  dinamis, closure, modul `svara:*`, `pilih`, ternary) tidak dikompilasi
  oleh `svarac` saat ini dan ditolak secara eksplisit, bukan diterjemahkan
  diam-diam. Literal teks, array tetap, perulangan `for`, pointer
  `*mut`/`*const`, binding immutable, sintaks internasional, enum C-like,
  `const` compile-time, cast `as`, `&mut`, `unsafe` terbatas, bounds check
  array, layout struct natural, dan builtin stdlib minimal adalah bagian
  Core 0.9.0 (lihat `docs/native/svara-core.md`). Model aggregate tetap
  penunjuk ke data frame — copy-by-value/sret adalah pekerjaan roadmap 1.0.
- Corpus uji adalah program `fn main() -> i64`: kebenaran mereka pada
  umumnya dinyatakan lewat kode keluar, supaya bisa diperiksa oleh gen2
  dan gen3 dengan cara yang sama. Program negatif memeriksa jalur
  penolakan lekser/parser/tipe/mutability/`unsafe`/cast/duplikat/builtin.

## Resep Ekstensi

### Mengubah kompilator

1. Edit `compiler_native/utama.svr`.
2. Kompilasi alatnya dengan `./seed/svarac alat/jalankan.svr -o jalankan`,
   lalu jalankan `./jalankan bangun` — seed harus tetap bisa membangun
   sumber baru menjadi gen2, dan gen2 harus menghasilkan gen3 yang identik.
3. Jalankan `./jalankan uji`.
4. Bila seed menolak sumber baru (fitur Core belum didukung seed), perluas
   dahulu dukungan seed secara eksplisit dan perbarui hash seed secara
   sadar; jangan diam-diam mengganti seed.

### Menambah corpus uji

1. Tambah berkas `tests/native/<nama>.svr` berisi `fn main() -> i64`.
2. Daftarkan nama dan kode keluar harapnya di dalam `alat/jalankan.svr` (mode `uji`).
3. Pastikan program hanya memakai fitur Core yang didukung gen2 dan gen3.

### Menambah fitur bahasa Core

Fitur baru harus bisa diekspresikan dan diuji di dalam `utama.svr` itu
sendiri, lulus bootstrap, dan didokumentasikan di
[`docs/native/svara-core.md`](docs/native/svara-core.md). Spesifikasi
mendahului implementasi, bukan sebaliknya.
