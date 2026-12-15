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
   `scripts/bangun-sendiri.sh`. Fondasi ini kecil dan beku; semua perubahan
   perilaku masuk lewat `utama.svr`.

## Peta Komponen

```text
seed/svarac                    Biner seed gen1 (diawetkan, get-only)
   │
   │  mengompilasi compiler_native/utama.svr
   ▼
build/native/svarac-gen2       Kompilator self-hosted generasi 2
   │
   │  mengompilasi compiler_native/utama.svr
   ▼
build/native/svarac-gen3       Kompilator self-hosted generasi 3
   │
   └─ sha256(gen2) == sha256(gen3)   (verifikasi-bootstrap.sh)
```

Komponen di repo:

| Komponen | Tanggung jawab |
|----------|----------------|
| `compiler_native/utama.svr` | Lexer, parser, inferensi tipe, code generator x86-64, dan penulis ELF64 — semuanya di Svara Core |
| `seed/svarac` | Biner seed beku untuk memulai bootstrap tanpa toolchain lain |
| `scripts/bangun-sendiri.sh` | Memeriksa hash seed, membangun gen2/gen3, memverifikasi fixpoint |
| `scripts/uji-native.sh` | Mengompilasi corpus `tests/native/` dengan gen2/gen3 dan memeriksa kode keluarnya |
| `scripts/verifikasi-bootstrap.sh` | Membandingkan SHA-256 dua biner |
| `tests/native/*.svr` | Corpus Svara Core dengan kode keluar harap yang tetap |
| `install.sh` / `Makefile` | Memasang `gen2` sebagai `svarac`; delegasi ke skrip bootstrap |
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
aritmetika pointer yang diskalakan menurut ukuran elemen. Logika `dan`/
`atau` dievaluasi short-circuit, dan `untuk`/`lanjut`/`hentikan` memakai
label perulangan yang ditambal setelah blok selesai dikompilasi.

## Invariant Penting

- Hash `seed/svarac` harus selalu sama dengan catatan di
  `scripts/bangun-sendiri.sh`; perubahan seed adalah perubahan fondasi yang
  disengaja, bukan pekerjaan rutin.
- `sha256(gen2) == sha256(gen3)` adalah kontrak yang tidak bisa ditawar.
  Penyebab umumnya: alamat arena tertanam, urutan simbol/HashMap, timestamp,
  atau path absolut masuk ke output.
- Pointer hasil `mmap`/arena adalah alamat proses. Nilai seperti itu tidak
  boleh pernah ditulis ke biner hasil kompilasi.
- Emitter ELF menulis satu segmen `PT_LOAD` tanpa section header, simbol,
  debug info, atau build ID.
- Cakupan yang dijamin HEAD adalah Svara Core yang dipakai `utama.svr` dan
  corpus `tests/native/`. Fitur dinamis interpreter lama (string, daftar,
  kamus, closure, modul `svara:*`) tidak dikompilasi oleh `svarac` saat ini
  dan ditolak secara eksplisit, bukan diterjemahkan diam-diam.
- Corpus uji adalah program `fungsi utama() -> i64` tanpa `cetak`: kebenaran
  mereka dinyatakan lewat kode keluar, supaya bisa diperiksa oleh gen2 dan
  gen3 dengan cara yang sama.

## Resep Ekstensi

### Mengubah kompilator

1. Edit `compiler_native/utama.svr`.
2. Jalankan `./scripts/bangun-sendiri.sh` — seed harus tetap bisa membangun
   sumber baru menjadi gen2, dan gen2 harus menghasilkan gen3 yang identik.
3. Jalankan `./scripts/uji-native.sh`.
4. Bila seed menolak sumber baru (fitur Core belum didukung seed), perluas
   dahulu dukungan seed secara eksplisit dan perbarui hash seed secara
   sadar; jangan diam-diam mengganti seed.

### Menambah corpus uji

1. Tambah berkas `tests/native/<nama>.svr` berisi `fungsi utama()`.
2. Daftarkan nama dan kode keluar harapnya di `scripts/uji-native.sh`.
3. Pastikan program hanya memakai fitur Core yang didukung gen2 dan gen3.

### Menambah fitur bahasa Core

Fitur baru harus bisa diekspresikan dan diuji di dalam `utama.svr` itu
sendiri, lulus bootstrap, dan didokumentasikan di
[`docs/native/svara-core.md`](docs/native/svara-core.md). Spesifikasi
mendahului implementasi, bukan sebaliknya.
