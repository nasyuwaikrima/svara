# compiler_native — Kompilator Svara di Svara

Direktori ini berisi **kompilator self-hosted** yang ditulis sepenuhnya di
Svara Core. Kompilator membaca satu atau lebih berkas sumber `.svr` (driver
multi-berkas menggabungkannya sebagai satu unit kompilasi; belum ada
`import`/modul bahasa), lalu menulis biner ELF64 x86-64 statis secara langsung
lewat syscall. Tidak ada libc, interpreter, runtime bersama, assembler
eksternal, Rust, atau Cargo yang terlibat.

Status: **selesai dan dapat dibangun sendiri (F3–F5).** Biner seed di
`../seed/svarac` (0.10.0) mengompilasi seluruh berkas sumber kompilator
menjadi `gen2`, lalu `gen2` mengompilasi sumber yang sama menjadi `gen3`
dengan hash identik:

```text
sha256(seed) == sha256(gen2) == sha256(gen3)
9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815
```

Sejak pematangan 0.7.0 kompilator mendukung literal teks, karakter, dan
angka (hex/biner), literal array tetap, perulangan `for` gaya-C, penugasan
majemuk yang benar, dan builtin `cetak`, `baca`, `tulis`, `buka`, `tutup`,
`keluar`, serta `mmap`.

Redesain 0.8.0 memigrasikan sumber ke sintaks internasional (`fn`, `struct`,
`let`/`let mut`/`const`, `if`/`else`, `while`, `for`, `return`,
`break`/`continue`, `true`/`false`, `void`, `*mut`/`*const`, `[T; N]`,
`and`/`or`/`not`, komentar `//` dan `/* */`), menegakkan binding immutable
dan tulis melalui `*const` (galat 95), serta mempertahankan semantik
short-circuit. Seed dirotasi ke hash
`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b` saat itu.

Pematangan 0.9.0 menambahkan enum C-like, `const` global compile-time, cast
`as`, `&mut`, `unsafe {}`/`unsafe fn` terbatas, bounds check array, layout
struct natural, pemeriksaan tipe yang diperluas, dan builtin stdlib minimal;
seed dirotasi ketiga kalinya ke `gen2` 0.9.0
(`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`).

Pematangan 0.10.0 memperketat sistem tipe (pelebaran aman `u8`/enum→`i64`,
narrowing wajib cast, validasi literal `u8`/enum, validasi operator dan
penugasan majemuk, penolakan pembagian/modulo nol kode 122), menambahkan
diagnostik berposisi per berkas dengan potongan baris/caret/`diharapkan`/
`didapat`/`petunjuk`, menambahkan driver multi-berkas
(`svarac a.svr b.svr ... -o out`), dan memecah sumber monolit menjadi modul
logis di `modul/` yang dikompilasi bersama. Seed dirotasi keempat kalinya ke
hash di atas. Fitur proposal yang belum diimplementasikan (slice/`str`,
tagged union, generics, closure, modul/impor bahasa, `defer`, float,
copy-by-value aggregate penuh/sret, gating `unsafe` untuk deref/indeks/field
pointer) tidak boleh diklaim tersedia; daftar lengkap dan syarat 1.0.0 ada di
[../docs/native/svara-core.md](../docs/native/svara-core.md) dan
[../docs/roadmap-1.0.md](../docs/roadmap-1.0.md).

Lihat:

- [../docs/native/README.md](../docs/native/README.md)
- [../docs/native/svara-core.md](../docs/native/svara-core.md)
- [../docs/native/bootstrap.md](../docs/native/bootstrap.md)

---

## Isi direktori

Sumber kompilator dipecah menurut tanggung jawab. Driver multi-berkas
menggabungkan berkas-berkas ini sesuai urutan dependensi; semuanya adalah satu
unit kompilasi dan berbagi satu ruang nama:

```text
compiler_native/
  utama.svr              Antarmuka CLI dan driver multi-berkas: argumen,
                         status keluar, pembacaan berkas (maks 1 MiB/berkas),
                         penggabungan sumber, inisialisasi konteks, orkestrasi
  modul/
    inti.svr             Struct data (Token, Node, Tipe, Fungsi, Konteks,
                         Berkas, dll.), arena/mmap, hash nama, helper dasar
    lekser.svr           Tokenisasi sumber Svara Core
    urai.svr             Parser tipe, deklarasi, pernyataan, dan ekspresi
    tipe.svr             Pemeriksaan tipe, kompatibilitas, cast, validasi
                         builtin, pengetatan operator/penugasan
    emitor.svr           Emitor x86-64: byte kode, instruksi, lompatan,
                         relokasi
    kode.svr             Codegen AST→x86-64: alamat, ekspresi, pernyataan,
                         fungsi, layout/offset
    elf.svr              Penulis ELF64 statis satu PT_LOAD
    diagnostik.svr       Tabel pesan/petunjuk, pemetaan posisi ke berkas,
                         format diagnostik GAGAL/--> /potongan baris/caret
  README.md              Dokumen ini
```

Dokumen peta file lengkap ada di [../ARCHITECTURE.md](../ARCHITECTURE.md) dan
[../README.md](../README.md#struktur-proyek).

Bangun dan ujinya:

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun   # seed -> gen2 -> gen3, verifikasi hash
./jalankan uji      # corpus tests/native/ + tests/multiberkas/
./jalankan contoh   # examples/ pada gen2 dan gen3
```

`jalankan bangun` memanggil kompilator dengan daftar berkas di atas secara
berurutan (multi-berkas). Untuk kompilasi manual dengan seed:

```bash
./seed/svarac compiler_native/modul/inti.svr \
  compiler_native/modul/lekser.svr \
  compiler_native/modul/urai.svr \
  compiler_native/modul/tipe.svr \
  compiler_native/modul/emitor.svr \
  compiler_native/modul/kode.svr \
  compiler_native/modul/elf.svr \
  compiler_native/modul/diagnostik.svr \
  compiler_native/utama.svr -o build/native/svarac-gen2
```

---

## Aturan direktori ini

1. Hanya memakai fitur yang tercantum di `svara-core.md`.
2. Tidak boleh mengimpor modul yang bergantung pada runtime lama; tidak ada
   implementasi dengan bahasa lain yang boleh masuk ke jalur build.
3. Semua struktur data dibangun langsung di atas arena `mmap` dan syscall.
4. Tidak ada closures, `kamus` dinamis, atau exception.
5. Output harus deterministik: tanpa timestamp, path absolut, atau alamat
   alokasi yang tertanam.
6. Setiap perubahan harus menjaga `sha256(gen2) == sha256(gen3)` dan corpus
   di `tests/native/` serta `tests/multiberkas/` harus tetap lulus pada gen2
   dan gen3.
7. Semua berkas `.svr` di direktori ini harus lolos
   `./svara-fmt --check <berkas>`.

Pelanggaran aturan ini membuat bootstrap gagal, meskipun program berjalan di
interpreter lama.

---

## Antarmuka driver

```text
svarac <input.svr>... -o <output>
svarac --help
svarac --version
```

Setiap berkas masukan boleh sampai 1 MiB; semua digabung dengan newline menjadi
satu unit kompilasi. Deklarasi ganda lintas berkas ditolak (galat 118), dan
diagnostik menunjuk ke berkas/baris/kolom asal. Tidak ada sintaks `import` atau
isolasi modul.
