# Svara Native — Audit dan Peta Jalan Self-Hosting

Dokumen ini adalah **titik masuk** untuk proyek perubahan besar: dari
interpreter dinamis berbasis Rust menjadi kompilator natif yang suatu hari
mengompilasi dirinya sendiri.

Status saat dokumen ini dibuat: **belum ada backend natif**. Repository masih
berisi interpreter tree-walking Rust. Karena itu, tahapan pada brief awal tidak
bisa dijalankan persis berurutan. Dokumen ini menjelaskan koreksinya dan
menetapkan gerbang yang harus dilewati sebelum self-hosting diklaim berhasil.

**Status terkini (0.10.0):** F0–F5 selesai. Backend natif menghasilkan ELF64
statis tanpa GNU binutils, dengan pointer, struct, array tetap, arena, dan
syscall berkas. F3 memindahkan lexer, parser, inferensi tipe, code generator,
dan emitter ELF ke Svara Core di `compiler_native/` (sejak 0.10.0 dipecah
menjadi `utama.svr` + `modul/*.svr`); F4 membuktikan bootstrap
(`sha256(gen2) == sha256(gen3)`); dan F5 mengarsipkan implementasi Rust.
Tidak ada berkas `.rs` atau Cargo di HEAD: build utama berjalan dari biner
seed yang diawetkan di `seed/svarac` lewat alat `alat/jalankan.svr`. Sejak
0.10.0 driver kompilator menerima beberapa berkas `.svr` (`svarac a.svr
b.svr ... -o out`) dan menggabungkannya sebagai satu unit kompilasi.

Pematangan 0.7.0 (setelah F5) memperluas Core yang dijamin kompilator
self-hosted: literal teks/karakter/angka, literal array tetap dan struct,
perulangan `for` gaya-C, penugasan majemuk dan indeks penunjuk yang
benar, builtin `cetak`/`baca`/`tulis`/`buka`/`tutup`/`keluar`/`mmap`, CLI
`--help`/`--version`, serta diagnostik berposisi yang menggagalkan
kompilasi yang gagal. Kecepatan juga dinaikkan (arena tipe pada
kompilator; immediate 32-bit dan pintasan push/pop pada codegen).

**Redesain 0.8.0** memigrasikan kompilator, alat bootstrap, dan corpus ke
sintaks internasional (`fn`, `struct`, `let`/`let mut`/`const`, `if`/`else`,
`while`, `for`, `return`, `break`, `continue`, `true`/`false`, `void`,
`*mut T`/`*const T`, `[T; N]`, `and`/`or`/`not`, komentar `//` dan
`/* */`), menambah penegakan binding immutable dan penolakan tulis lewat
`*const T` (galat 95), serta short-circuit untuk `and`/`or`. Seed
dirotasi sekali lagi ke hash
`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`
(§7 di [bootstrap.md](bootstrap.md)). Corpus kini 21 program positif dan
4 negatif di `tests/native/`. Ini adalah subset 0.8 yang diimplementasikan;
slice/`str`, `unsafe`, enum, bounds check, dan copy-by-value aggregate
masih proposal ([svara-core.md](svara-core.md)).

**Pematangan 0.9.0 menuju 1.0.0:** enum C-like tanpa payload, `const`
global compile-time, cast `as`, `&mut`, `unsafe {}`/`unsafe fn` terbatas,
bounds check array (kode keluar 134), layout struct natural, pemeriksaan
tipe yang diperluas, builtin stdlib (`salin_memori`, `isi_memori`,
`panjang_teks`, `teks_sama`, `tulis_semua`, `baca_semua`), mode
`jalankan contoh`, alat format konservatif `alat/format.svr`
(`svara-fmt`), serta CI untuk contoh/format/smoke installer. Seed
dirotasi ketiga kalinya ke `gen2` 0.9.0
(`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`;
`sha256(seed) == sha256(gen2) == sha256(gen3)`), dengan corpus saat itu
38 berkas (24 positif + 14 negatif).

**Pematangan 0.10.0 menuju 1.0.0:** pengetatan tipe (pelebaran aman
`u8`/enum→`i64`, narrowing wajib cast `as`, validasi literal `u8`/enum,
validasi operator dan penugasan majemuk, penolakan pembagian/modulo nol
konstan dengan galat 122), diagnostik berposisi per berkas dengan potongan
baris/caret/`diharapkan`/`didapat`/`petunjuk`, driver multi-berkas
(`svarac a.svr b.svr ... -o out`, penggabungan sumber satu unit, maks 1 MiB
per berkas, tanpa `import`/modul bahasa), dan pemecahan sumber kompilator
menjadi `compiler_native/modul/` (inti, lekser, urai, tipe, emitor, kode,
elf, diagnostik) plus `compiler_native/utama.svr`. Seed dirotasi keempat
kalinya ke `gen2` 0.10.0
(`9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`;
`sha256(seed) == sha256(gen2) == sha256(gen3)`). Corpus kini 49 berkas di
`tests/native/` (27 positif + 22 negatif) ditambah uji driver multi-berkas
di `tests/multiberkas/` (2 berkas sukses + 2 berkas duplikat lintas berkas).
Slice/`str`, tagged union, generics, closure, modul/impor bahasa, `defer`,
float, copy-by-value aggregate, dan gating `unsafe` untuk deref/indeks/field
pointer tetap belum tersedia — lihat
[../../docs/roadmap-1.0.md](../../docs/roadmap-1.0.md) dan
[svara-core.md](svara-core.md).

Tabel audit di §1 adalah potret kondisi awal proyek (F0), bukan kondisi HEAD.

---

## 1. Audit kondisi nyata

| Area | Kondisi saat ini | Dibutuhkan untuk self-hosting |
|------|------------------|-------------------------------|
| Model eksekusi | Interpreter AST `runtime/evaluator.rs` + backend natif F2 `natif/` | Code generator Core + emitter ELF sudah ada; IR belum |
| Tipe nilai | Dinamis di interpreter; natif F2: `i64`, `u8`, `bool`, `teks`, `*T`, `[N]T`, struct | Tipe statis dasar sudah tersedia; type checker terpisah belum |
| Memori | `Rc<RefCell<...>>` + `HashMap` di interpreter; natif F2: stack + arena bump 1 MiB | Model memori eksplisit tanpa GC sudah tersedia |
| String | `Rc<str>` dinamis; natif F2: pointer ke blok panjang+byte di arena | Buffer byte + panjang, alokasi eksplisit |
| Koleksi | `Vec`/`HashMap` Rust di kompilator | Vektor/arena yang ditulis di Svara Core (F3) |
| I/O | Builtin Rust di interpreter; natif F2: syscall langsung | `baca`/`tulis`/`buka`/`tutup`/`mmap` sudah tersedia |
| Backend | Assembly x86-64 dirakit dan ditulis sebagai ELF64 internal (F2) | Emitter ELF internal sudah ada |
| ABI | System V AMD64 diterapkan pada backend natif sejak M1 dan dipertahankan F2 | System V AMD64, stack alignment 16 byte |
| Bootstrap | Tidak ada | gen1 → gen2 → gen3, hash gen2 == gen3 |
| Determinisme | Terverifikasi F2: dua kompilasi sumber sama menghasilkan byte identik | Build reproducible, tanpa timestamp/path absolut |

**Kesimpulan audit:** tahap awal yang benar bukan "porting kompilator", tetapi
**membuat backend natif di Rust untuk subset bahasa yang terdefinisi**. Milestone
M1 menghasilkan ELF64 statis untuk subset integer; F2 melengkapinya dengan
pointer, struct, array tetap, arena, syscall, dan emitter ELF internal. Berikutnya
adalah F3: memindahkan lexer, parser, type checker, codegen, dan emitter ke
Svara Core sebelum bootstrap dapat dimulai.

---

## 2. Koreksi urutan tahapan

Urutan pada brief awal:

```text
Rust interpreter → porting compiler ke Svara → bootstrap → hapus Rust
```

Urutan yang realistis:

```text
F0  Audit + feature freeze + spec Svara Core
F1  Backend natif M1 (subset integer) di Rust          [selesai 0.5.0]
F2  Perluas backend: pointer, struct, array, syscall, emitter ELF [selesai]
F3  Tulis kompilator Svara Core di Svara Core (lexer/parser/typechecker/codegen) [selesai]
F4  Bootstrap gen1 → gen2 → gen3 dan verifikasi hash                       [selesai]
F5  Arsipkan Rust; pemeliharaan 100% di Svara Core                         [selesai]
```

Alasannya sederhana:

1. Kompilator self-hosted tetap butuh **kompilator seed** yang bisa menghasilkan
   biner natif.
2. Kompilator seed itu harus mendukung fitur yang dipakai kompilator target:
   pointer, array, struct, alokasi, syscall, dan operasi file.
3. Fitur-fitur tersebut belum ada di Svara hari ini.
4. Karena itu, backend Rust untuk **Svara Core** harus lahir lebih dulu.

---

## 3. Definisi "Svara Core"

Self-hosting tidak berarti "seluruh bahasa dinamis harus dikompilasi natif".
Yang dibutuhkan adalah **subset tertutup** yang cukup untuk menulis kompilator.

Svara Core adalah subset statis, tanpa GC, dengan:

- `i64`, `u8`, `bool`, `usize`/`isize`, pointer `*mut T`/`*const T`, array
  `[T; N]`, dan `struct`
- `fn` dengan parameter dan return type eksplisit
- `let`, `let mut`, `const`, `if`/`else`, `while`, `for`, `return`
- alokasi arena eksplisit
- syscall Linux x86-64
- pustaka inti: vektor, string builder, map deterministik, I/O file

Fitur dinamis interpreter (`kamus` bebas, closure, `Nilai` tagged) **tidak**
menjadi bagian dari Core sampai backend mampu merepresentasikannya secara
deterministik. Ini keputusan sadar: lebih baik subset kecil yang benar daripada
seluruh bahasa yang setengah jadi.

Spesifikasi lengkap ada di [svara-core.md](svara-core.md).

---

## 4. Gerbang penerimaan per fase

### F0 — Freeze dan kontrak

- [x] Audit ditulis
- [x] Ruang lingkup Core ditetapkan
- [x] Prosedur bootstrap dan verifikasi ditulis
- [x] Direktori `compiler_native/` disiapkan sebagai kontrak
- [x] Daftar fitur interpreter dibekukan untuk rilis 0.4.x
- [x] Dokumen freeze diterbitkan di [freeze.md](freeze.md)

**Gate:** tidak ada fitur bahasa baru yang menambah beban backend sampai M1
selesai.

### F1 — Backend M1

Target: `svara native program.svr -o program` menghasilkan executable Linux
x86-64 untuk subset integer.

- [x] Command `svara native`
- [ ] IR sederhana (three-address atau stack machine)
- [x] Pemeriksaan tipe `i64`/`bool` inline di codegen
- [x] Inferensi tanda tangan fungsi: parameter dan tipe kembali
- [x] Codegen `cetak(i64)`, aritmetika, perbandingan
- [x] `variabel`, `tetap`, `jika`, `selama`, `untuk`, `pilih`
- [x] `untuk ... dalam rentang(...)`, `untuk ... dalam daftar`, dan
  `untuk ... dalam teks` (per karakter)
- [x] Fungsi dan rekursi (System V AMD64)
- [x] Arena bump allocator statis, `ke_teks`, dan penggabungan teks campuran
- [x] Daftar homogen di arena (bilangan dan teks): literal, indeks baca/tulis,
  indeks negatif, `panjang`, `cetak`, dan iterasi
- [x] `potong` untuk teks (berbasis karakter) dan daftar (berbasis elemen)
- [x] `gabung(daftar_teks, pemisah)` di arena
- [x] `berisi`, `mulai_dengan`, `berakhir_dengan`, dan `cari` untuk teks
- [x] Indeks teks, `kode_karakter`, dan `karakter` untuk pemrosesan Unicode
- [x] Variabel global level atas yang dapat dipakai dari fungsi
- [x] `impor "svara:berkas"`: baca, tulis, tambah, dan cek berkas via syscall
- [x] Test end-to-end: compile lalu jalankan biner hasil

**Gate:** biner hasil berjalan tanpa interpreter dan tanpa runtime Svara.

Catatan semantik: interpreter memakai `f64`, sedangkan M1 memakai `i64`.
Pembagian bulat memotong ke arah nol (`7 / 2 == 3`, `-7 / 2 == -3`) dan
pangkat dengan eksponen negatif menghasilkan `1`. Program yang mengandalkan
pecahan atau `2 ** -1 == 0.5` belum kompatibel dengan biner natif. Ini adalah
konsekuensi Svara Core yang tidak memiliki floating-point (lihat
[svara-core.md](svara-core.md)).

Perbandingan lintas tipe juga ditolak saat kompilasi. Interpreter dinamis
menganggap `1 == benar` sebagai salah karena tipe runtime berbeda; Core
memilih galat tipe eksplisit.

Status F1 (0.6.0): gate terpenuhi untuk subset integer dan daftar homogen
(bilangan serta teks). Biner hasil adalah ELF64 statis yang hanya memakai
syscall `write` dan `exit`. Kompilasi deterministik: dua kompilasi sumber yang
sama menghasilkan byte identik. F2 kemudian menambahkan syscall berkas, `mmap`,
arena umum, pointer, struct, array tetap, dan emitter ELF internal.

### F2 — Backend sistem

- [x] Pointer, array, struct (anotasi tipe, literal struct, `&`/`*`, `&arr[i]`,
  `&s.field`, aritmetika pointer, auto-deref bidang `*T`)
- [x] Arena allocator umum (`alok(ukuran)`, bump allocator 1 MiB; teks, daftar,
  struct, dan array tetap memakainya)
- [x] Syscall `read`, `write`, `open`, `close`, `mmap`, `exit` lewat builtin
  `syscall`, `baca`, `tulis`, `buka`, `tutup`, `mmap`
- [x] Emitter ELF64 langsung (tanpa `as`/`ld`; header dan satu `PT_LOAD` ditulis
  internal, `--simpan-asm` tetap tersedia)
- [x] Runtime minimal: memory copy, string length, integer printing

**Gate:** kompilator dapat membaca file, menulis file, dan mengalokasikan
memori tanpa pustaka bahasa lain. Terpenuhi: biner hasil adalah ELF64 statis
yang ditulis emitter internal tanpa memanggil GNU binutils.

### F3 — Porting kompilator

- [x] Lexer Svara Core
- [x] Parser Svara Core
- [x] Type checker Svara Core
- [x] Code generator Svara Core
- [x] Emitter ELF Svara Core
- [x] Test parity: corpus yang sama memberi keluaran sama pada gen2 dan gen3

**Gate:** `compiler_native/` dapat dikompilasi oleh seed, lalu oleh hasil
kompilasinya sendiri. Terpenuhi oleh sumber modular `compiler_native/utama.svr`
+ `compiler_native/modul/*.svr` yang dikompilasi bersama lewat driver
multi-berkas (sejak 0.10.0).

### F4 — Bootstrap

- [x] gen1 (seed yang diawetkan) mengompilasi sumber Core
- [x] gen2 = gen1 mengompilasi sumber Core
- [x] gen3 = gen2 mengompilasi sumber Core
- [x] `sha256(gen2) == sha256(gen3)`
- [x] Corpus uji lulus pada biner gen2 dan gen3

**Gate:** reproduksibilitas terbukti, bukan sekadar "berhasil compile".
Hash gen2/gen3 saat ini (0.10.0, sama dengan seed hasil rotasi):
`9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`
(hash 0.9.0 sebelumnya `3da7edb9…0be354` dan 0.8.0 `e2936647…deb3b` tetap
ada di histori Git).

### F5 — Arsip Rust

- [x] Biner `svarac` seed disimpan sebagai `seed/svarac` di repo
- [x] Build utama tidak lagi memanggil Cargo
- [x] Dokumentasi kontribusi diarahkan ke Svara Core
- [x] Rust hanya disimpan sebagai arsip sejarah (histori Git), bukan jalur build

**Gate:** CI utama tidak memiliki dependensi Rust. Terpenuhi: `.github/workflows/ci.yml`
hanya menjalankan bootstrap seed dan corpus native.

---

## 5. Risiko utama

| Risiko | Dampak | Mitigasi |
|--------|--------|----------|
| Semantik dinamis vs statis | Compiler native tidak kompatibel dengan interpreter | Pisahkan "Svara Core" dari "Svara Script" secara eksplisit |
| Determinisme | gen2 != gen3 | Larang timestamp, path absolut, HashMap iterasi acak; urutkan simbol |
| ABI | Biner crash/segfault | Uji fungsi rekursif dan stack alignment sejak M1 |
| Emitter ELF | Salah header/segment | Mulai dengan `as`/`ld`, ganti emitter sendiri di F2 |
| Scope creep | Tidak pernah sampai bootstrap | Gate per fase; tidak ada fitur di luar Core sebelum F3 |

---

## 6. Keputusan arsitektur awal

1. **Target pertama:** Linux x86-64. Arsitektur lain menyusul setelah bootstrap
   stabil.
2. **Urutan output:** assembly dahulu (mudah diaudit), emitter ELF langsung
   kemudian.
3. **Tanpa libc** pada biner hasil. Syscall langsung.
4. **Tanpa GC.** Arena/allocator eksplisit; kompilator tidak memiliki pause.
5. **Satu biner statis.** Tidak ada runtime bersama.
6. **Rust adalah seed, bukan tujuan.** Rust tidak dihapus sampai F5.

---

## 7. Langkah berikutnya

F2 sudah lulus: pointer, array tetap, struct, arena, syscall
`read`/`write`/`open`/`close`/`mmap`, dan emitter ELF64 internal sudah
berjalan. Biner hasil tidak lagi memanggil GNU `as` atau `ld`.

F3–F5 juga sudah selesai:

1. Lexer, parser, inferensi tipe, code generator, dan emitter ELF Svara Core
   ditulis di `compiler_native/utama.svr`.
2. Bootstrap F4 membuktikan `sha256(gen2) == sha256(gen3)` dan corpus
   `tests/native/` lulus pada gen2 dan gen3.
3. F5 mengarsipkan Rust: tidak ada berkas `.rs`/Cargo di HEAD, seed diawetkan
   sebagai biner `seed/svarac`, dan CI hanya menjalankan bootstrap.

Pematangan 0.7.0, redesain sintaks/semantik 0.8.0, pematangan 0.9.0, dan
pematangan 0.10.0 sudah masuk: sintaks internasional, `let`/`let mut`/`const`,
pointer `*mut`/`*const`, array `[T; N]`, penolakan mutasi binding immutable,
short-circuit `and`/`or`, enum/`const` compile-time, cast `as`, `&mut`,
`unsafe` terbatas, bounds check, layout struct natural, builtin stdlib,
pengetatan tipe dan diagnostik berposisi, driver multi-berkas, sumber
kompilator modular, seed hasil rotasi keempat, serta corpus 49 berkas
(27 positif + 22 negatif) ditambah uji multi-berkas — semuanya diuji
bootstrap dan corpus gen2/gen3. Sisa menuju 1.0.0 (slice/`str`, tagged
union, copy-by-value aggregate/sret, modul/impor bahasa, gating `unsafe`
deref/indeks/field pointer, float, type checker umum penuh, keputusan final
fitur proposal) dirinci di [../../docs/roadmap-1.0.md](../../docs/roadmap-1.0.md)
dan [svara-core.md](svara-core.md).

Fokus berikutnya mengikuti roadmap 1.0: memutuskan model nilai aggregate
(copy-by-value/sret), slice/`str`, serta gating `unsafe` untuk operasi
pointer, tanpa mengubah kontrak determinisme di atas. Driver multi-berkas
tahap awal sudah tersedia, tetapi bukan pengganti sistem modul/impor bahasa.

Setiap langkah tetap harus memiliki test yang mengompilasi lalu menjalankan
biner hasil.

Dokumen pendukung:

- [svara-core.md](svara-core.md) — spesifikasi subset
- [bootstrap.md](bootstrap.md) — prosedur gen1/gen2/gen3
- [../../compiler_native/README.md](../../compiler_native/README.md) — kontrak
  direktori kompilator self-hosted
