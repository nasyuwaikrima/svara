# Arsitektur Svara

Dokumen ini menjelaskan arsitektur Svara di HEAD (0.10.0): kompilator Svara
Core yang **self-hosted dan mandiri**. Tidak ada kode Rust, Cargo, atau
bahasa implementasi lain di jalur build. Implementasi Rust lama (interpreter
dinamis, backend natif F2, dan CLI `svara`) diarsipkan di histori Git pada
rilis 0.6.0 ke bawah dan hanya menjadi catatan sejarah.

## Prinsip

1. **Satu unit kompilasi, sumber modular.** Seluruh kompilator adalah Svara
   Core yang dipecah menurut tanggung jawab di `compiler_native/utama.svr`
   (CLI/driver) dan `compiler_native/modul/*.svr` (inti, lekser, parser,
   tipe, emitor, kode, ELF, diagnostik). Driver mendukung beberapa berkas
   masukan (`svarac a.svr b.svr ... -o out`) dan menggabungkan isinya dengan
   newline menjadi satu unit kompilasi. Ini organisasi sumber, bukan sistem
   modul/impor bahasa pengguna.
2. **Tanpa runtime bersama.** Biner hasil adalah ELF64 statis yang hanya
   memakai syscall Linux langsung (`read`, `write`, `open`, `close`,
   `mmap`, `exit`). Tidak ada libc, interpreter, atau tabel simbol.
3. **Deterministik.** Output tidak mengandung timestamp, path absolut, build
   ID, atau alamat alokasi. Dua generasi terakhir kompilator harus identik
   byte demi byte.
4. **Seed diawetkan, bukan dibangun ulang.** Titik awal bootstrap adalah
   biner `seed/svarac` yang hash SHA-256-nya dicatat di
   `alat/jalankan.svr`. Fondasi ini kecil dan beku; semua perubahan
   perilaku masuk lewat sumber di `compiler_native/`. Satu-satunya
   pengecualian adalah rotasi seed yang disengaja bila algoritma emisi atau
   sintaks sumber berubah (terjadi pada optimasi codegen 0.7.0, migrasi
   sintaks 0.8.0, langkah rilis 0.9.0, dan 0.10.0; prosedurnya di
   `docs/native/bootstrap.md` §7).

## Peta Komponen

```text
seed/svarac                    Biner seed 0.10.0 (diawetkan, get-only)
   │
   │  mengompilasi sumber compiler_native/ (9 berkas .svr)
   ▼
build/native/svarac-gen2       Kompilator self-hosted generasi 2
   │
   │  mengompilasi sumber compiler_native/ (9 berkas .svr)
   ▼
build/native/svarac-gen3       Kompilator self-hosted generasi 3
   │
   └─ sha256(gen2) == sha256(gen3)   (mode `bangun` pada `alat/jalankan.svr`)
```

Komponen di repo:

| Komponen | Tanggung jawab |
|----------|----------------|
| `compiler_native/utama.svr` | Antarmuka CLI dan driver multi-berkas: argumen, status keluar, pembacaan berkas, penggabungan sumber, inisialisasi konteks, orkestrasi |
| `compiler_native/modul/inti.svr` | Struct data, arena/mmap, helper hash nama dan teks |
| `compiler_native/modul/lekser.svr` | Tokenisasi sumber Svara Core |
| `compiler_native/modul/urai.svr` | Parser tipe, deklarasi, pernyataan, ekspresi |
| `compiler_native/modul/tipe.svr` | Pemeriksaan tipe, kompatibilitas, cast, validasi builtin, pengetatan operator |
| `compiler_native/modul/emitor.svr` | Emitor x86-64: byte kode, instruksi, lompatan, relokasi |
| `compiler_native/modul/kode.svr` | Codegen AST→x86-64: alamat, ekspresi, pernyataan, fungsi, layout |
| `compiler_native/modul/elf.svr` | Penulis ELF64 statis satu `PT_LOAD` |
| `compiler_native/modul/diagnostik.svr` | Tabel pesan/petunjuk, pemetaan posisi ke berkas, format diagnostik berposisi |
| `seed/svarac` | Biner seed beku 0.10.0 untuk memulai bootstrap tanpa toolchain lain |
| `alat/jalankan.svr` | Alat bootstrap Svara: verifikasi hash seed (SHA-256), bangun gen2/gen3, uji corpus+multi-berkas dan contoh, pasang/hapus `svarac` |
| `alat/format.svr` | Formatter konservatif (`svara-fmt`): normalisasi tab/spasi akhir baris/CRLF/baris kosong/newline akhir, mode `--check` untuk CI |
| `tests/native/*.svr` | Corpus Svara Core (49 berkas: 27 positif + 22 negatif) dengan kode keluar harap tetap |
| `tests/multiberkas/*.svr` | Uji driver multi-berkas: pasangan sukses dan pasangan duplikat lintas berkas |
| `examples/*.svr` | Contoh program yang dijalankan mode `contoh` (4 berkas) |
| `docs/native/` | Spesifikasi Core, prosedur bootstrap, dan gerbang fase F0–F5 |

## Pipeline di Dalam Kompilator

Semua tahap berbagi satu konteks (`struct Konteks` di
`compiler_native/modul/inti.svr`) yang areanya dialokasikan dengan `mmap`:

```text
berkas sumber (.svr, satu atau beberapa)
   │  driver `utama.svr`: baca + gabung dengan newline + catat Berkas[]
   ▼
lekser ──► token[] ──► parser ──► node[] (AST arena)
                                  │
                    pemeriksaan tipe (tipe_ekspresi, cek_nilai, operator)
                                  │
                                  ▼
                    codegen x86-64 ──► byte kode + relokasi
                                  │
                                  ▼
                    penulis ELF64 ──► biner statis (satu PT_LOAD)
```

Urutan berkas yang dikompilasi oleh `alat/jalankan.svr`:
`inti.svr`, `lekser.svr`, `urai.svr`, `tipe.svr`, `emitor.svr`, `kode.svr`,
`elf.svr`, `diagnostik.svr`, lalu `utama.svr`. Karena satu unit kompilasi,
deklarasi lintas berkas dapat saling merujuk dan deklarasi ganda ditolak
dengan galat 118.

Code generator menerjemahkan AST langsung ke byte mesin x86-64 (tanpa IR
terpisah) dan memakai konvensi System V AMD64 yang sama dengan backend F2:
nilai sementara di stack, `%rsp` selaras 16 byte sebelum `call`, dan
aritmetika pointer yang diskalakan menurut ukuran elemen. Logika `and`/
`or` dievaluasi short-circuit, dan `break`/`continue` memakai label
perulangan yang ditambal setelah blok selesai dikompilasi (`continue` pada
`for` menuju langkah). Literal teks dikumpulkan ke kolam byte di akhir
segmen biner hasil, dirujuk lewat relokasi `lea` rip-relatif; galat
pemeriksaan tipe/codegen menggagalkan kompilasi sebelum emitter ELF dipanggil.

Diagnostik (`modul/diagnostik.svr`) menulis ke stderr dengan format
`GAGAL: <pesan> (galat N)`, posisi `--> berkas:baris:kolom` yang dipetakan
ke berkas asal lewat `Berkas[]`, potongan baris sumber dan caret `^`, baris
`= diharapkan`/`= didapat` untuk galat tipe/operator, serta `= petunjuk` untuk
kode umum.

## Invariant Penting

- Hash `seed/svarac` harus selalu sama dengan catatan di
  `alat/jalankan.svr` (`9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`
  untuk seed 0.10.0); perubahan seed adalah perubahan fondasi yang disengaja,
  bukan pekerjaan rutin.
- `sha256(gen2) == sha256(gen3)` adalah kontrak yang tidak bisa ditawar.
  Penyebab umumnya: alamat arena tertanam, urutan simbol/HashMap, timestamp,
  atau path absolut masuk ke output.
- Pointer hasil `mmap`/arena adalah alamat proses. Nilai seperti itu tidak
  boleh pernah ditulis ke biner hasil kompilasi.
- Emitter ELF menulis satu segmen `PT_LOAD` tanpa section header, simbol,
  debug info, atau build ID.
- Cakupan yang dijamin HEAD adalah Svara Core yang dipakai sumber kompilator
  dan corpus `tests/native/`. Fitur dinamis interpreter lama (daftar/kamus
  dinamis, closure, modul `svara:*`, `pilih`, ternary) tidak dikompilasi
  oleh `svarac` saat ini dan ditolak secara eksplisit, bukan diterjemahkan
  diam-diam. Literal teks, array tetap, perulangan `for`, pointer
  `*mut`/`*const`, binding immutable, sintaks internasional, enum C-like,
  `const` compile-time, cast `as`, `&mut`, `unsafe` terbatas, bounds check
  array, layout struct natural, builtin stdlib minimal, diagnostik kaya,
  pengetatan tipe, dan driver multi-berkas adalah bagian Core 0.10.0 (lihat
  `docs/native/svara-core.md`). Model aggregate tetap penunjuk ke data frame —
  copy-by-value/sret adalah pekerjaan roadmap 1.0. Gating `unsafe` untuk
  deref/indeks/field pointer juga masih terbuka.
- Corpus uji adalah program `fn main() -> i64`: kebenaran mereka pada
  umumnya dinyatakan lewat kode keluar, supaya bisa diperiksa oleh gen2
  dan gen3 dengan cara yang sama. Program negatif memeriksa jalur
  penolakan lekser/parser/tipe/mutability/`unsafe`/cast/duplikat/builtin/
  operator/pembagian nol.

## Resep Ekstensi

### Mengubah kompilator

1. Edit berkas modul yang relevan di `compiler_native/modul/` atau driver
   `compiler_native/utama.svr`.
2. Kompilasi alatnya dengan `./seed/svarac alat/jalankan.svr -o jalankan`,
   lalu jalankan `./jalankan bangun` — seed harus tetap bisa membangun
   sumber baru menjadi gen2, dan gen2 harus menghasilkan gen3 yang identik.
3. Jalankan `./jalankan uji` dan `./jalankan contoh`.
4. Jalankan `svara-fmt --check` pada seluruh `.svr` yang diubah
   (`./seed/svarac alat/format.svr -o svara-fmt` bila belum ada).
5. Bila seed menolak sumber baru (fitur Core belum didukung seed), perluas
   dahulu dukungan seed secara eksplisit dan perbarui hash seed secara
   sadar; jangan diam-diam mengganti seed.

### Menambah corpus uji

1. Tambah berkas `tests/native/<nama>.svr` berisi `fn main() -> i64` (atau
   pasangan berkas di `tests/multiberkas/` untuk uji driver multi-berkas).
2. Daftarkan nama dan kode keluar harapnya di dalam `alat/jalankan.svr`
   (mode `uji`; uji multi-berkas ada di `uji_multiberkas`).
3. Pastikan program hanya memakai fitur Core yang didukung gen2 dan gen3.

### Menambah fitur bahasa Core

Fitur baru harus bisa diekspresikan dan diuji di dalam sumber kompilator
itu sendiri, lulus bootstrap, dan didokumentasikan di
[`docs/native/svara-core.md`](docs/native/svara-core.md). Spesifikasi
mendahului implementasi, bukan sebaliknya.
