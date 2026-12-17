# Changelog

Semua perubahan penting pada Svara dicatat di berkas ini.
Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/).

## [0.10.0] - 2026-12-17

Pematangan menuju 1.0.0: sistem tipe diperketat, diagnostik dibuat kaya dan
berposisi per berkas, driver mendukung multi-berkas, dan sumber kompilator
dipecah menjadi modul logis. Belum 1.0.0: slice/`str`, tagged union, generics,
closure, modul/impor bahasa, `defer`, float, copy-by-value aggregate
penuh/sret, dan gating `unsafe` untuk deref/indeks/field pointer tetap belum
tersedia (lihat [docs/roadmap-1.0.md](docs/roadmap-1.0.md)).

### Ditambahkan

- Diagnostik kaya ke stderr: `GAGAL: <pesan> (galat N)`, posisi
  `--> berkas:baris:kolom` yang dipetakan ke berkas asal, potongan baris
  sumber dengan caret `^`, `= diharapkan`/`= didapat` untuk galat tipe,
  operator, argumen, cast, dan `return`, serta `= petunjuk` untuk kode umum.
  Berlaku untuk galat lexer (10), parser (11), `main` hilang (12), dan
  codegen/tipe (13), termasuk validasi argumen builtin yang menunjuk ke
  argumen salah.
- Driver multi-berkas: `svarac <masuk.svr>... -o <keluar>` membaca satu atau
  lebih berkas (maks 1 MiB per berkas), menggabungkannya dengan newline
  menjadi satu unit kompilasi, dan menghasilkan satu biner ELF64 statis.
  Deklarasi lintas berkas berbagi satu ruang nama; duplikat lintas berkas
  ditolak (galat 118). Belum ada `import`/modul bahasa.
- Sumber kompilator modular di `compiler_native/modul/`: `inti.svr`,
  `lekser.svr`, `urai.svr`, `tipe.svr`, `emitor.svr`, `kode.svr`,
  `elf.svr`, `diagnostik.svr`, plus `compiler_native/utama.svr` sebagai
  CLI/driver; `alat/jalankan.svr` mengompilasi daftar berkas berurutan.
- Pengetatan tipe: pelebaran aman `u8`→`i64` dan enum→`i64`; narrowing
  implisit `i64`→`u8`, `i64`→enum, campuran enum berbeda, dan pointer beda
  tipe elemen ditolak; cast `as` wajib untuk narrowing. Literal `u8`
  divalidasi 0..255, literal enum harus cocok varian terdaftar, jumlah
  elemen array literal diperiksa, operator logika/unary/perbandingan
  pointer divalidasi, ekspresi pernyataan diperiksa, dan penugasan majemuk
  memeriksa tipe kanan.
- Penolakan pembagian/modulo dengan nol konstan (galat 122), termasuk `/=`
  dan `%=`.
- Corpus bertambah menjadi 49 berkas di `tests/native/` (27 positif + 22
  negatif) dengan kasus pelebaran/narrowing, literal `u8`, enum berbeda,
  operator, pembagian/modulo nol, penugasan majemuk, dan ekspresi
  pernyataan; ditambah uji multi-berkas di `tests/multiberkas/` (pasangan
  sukses kode 42 dan pasangan duplikat lintas berkas kode 11) yang
  dijalankan mode `uji`.

### Diubah

- Versi kompilator naik menjadi `svarac 0.10.0`; `INSTALLER_VERSION` 0.10.0;
  catatan versi wrapper `svara` diselaraskan.
- Seed `seed/svarac` dirotasi keempat kalinya ke `gen2` 0.10.0 (hash
  `9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`);
  hash di `alat/jalankan.svr` diperbarui dan dari keadaan bersih
  `sha256(seed) == sha256(gen2) == sha256(gen3)`. Seed 0.9.0 sebelumnya
  (`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`) tetap
  ada di histori Git.
- `alat/format.svr` dan `alat/jalankan.svr` memakai cast `as` eksplisit
  untuk memenuhi aturan pengetatan tipe; helper `salin_cstr` dan literal
  teks dipakai di `alat/jalankan.svr`.
- Dokumentasi (`svara-core.md`, `bootstrap.md`, `roadmap-1.0.md`,
  `benchmark.md`, `ARCHITECTURE.md`, `README.md`, `compiler_native/README.md`,
  `docs/native/README.md`, `docs/install.md`) dan peta file/direktori
  diperbarui untuk struktur modular dan batasan yang berlaku.

### Dibatasi (tetap belum tersedia)

- Slice/`str` fat pointer, tagged union, generics, closure, modul/impor
  bahasa, `defer`, float, optimizer, ARM64, dan copy-by-value aggregate
  penuh/sret. Model aggregate tetap penunjuk ke data frame.
- `unsafe` belum menggating dereference/indeks/field pointer maupun konversi
  implisit `*void`; `unsafe` saat ini hanya untuk cast pointer berbahaya dan
  pemanggilan `unsafe fn`. Ini celah keamanan yang diketahui dan tercatat
  sebagai syarat 1.0.0.

## [0.9.0] - 2026-12-17

Pematangan menuju 1.0.0: semantik inti diperkuat dan stdlib minimal
ditambahkan, tanpa mengklaim fitur yang belum ada (slice/`str` fat pointer,
tagged union, generics, closure, modul/multi-berkas, `defer`, float,
copy-by-value aggregate penuh/sret tetap belum tersedia; lihat
[docs/roadmap-1.0.md](docs/roadmap-1.0.md)).

### Ditambahkan

- Enum C-like tanpa payload (`enum Warna { Merah, Hijau = 5, Biru }`,
  akses `Warna.Biru`) dan `const` global compile-time (ekspresi konstan
  termasuk aritmetika, identitas `const` lain, varian enum, cast skalar).
- Cast eksplisit `expr as Tipe` (`300 as u8 == 44`, `0 as bool == false`);
  cast pointer↔integer dan antar-pointer berbeda wajib di dalam `unsafe`.
- `&x` menghasilkan `*const T` dan `&mut x` menghasilkan `*mut T`;
  `unsafe { ... }` dan `unsafe fn` (galat 99 bila konteks unsafe kurang).
- Bounds check indeks array tetap `[T; N]` termasuk indeks negatif:
  program berhenti dengan kode keluar 134. Indeks pointer tetap unchecked.
- Layout struct natural dengan padding penyelarasan field dan ukuran data
  aggregate yang konsisten untuk array-of-struct.
- Builtin stdlib: `salin_memori`, `isi_memori`, `panjang_teks`,
  `teks_sama`, `tulis_semua`, `baca_semua`, dengan validasi aritas dan tipe
  argumen untuk semua builtin.
- Pemeriksaan tipe yang diperluas: `let`, penugasan, argumen, `return`,
  kondisi (harus `bool`), elemen array literal, dan literal struct;
  penolakan deklarasi duplikat lintas fungsi/`const`/struct/enum dan
  parameter ganda (galat 118); galat codegen dilaporkan dengan posisi.
- Alat bootstrap: mode `jalankan contoh` untuk `examples/`; alat baru
  `alat/format.svr` (format konservatif `--check` untuk CI, terpasang
  sebagai `svara-fmt`).
- Wrapper `svara fmt` dan `svara test` (test memerlukan pohon sumber);
  installer memasang `svara-fmt` dan menyertakannya dalam smoke test dan
  `--uninstall`.
- CI: uji contoh, cek format seluruh `.svr`, smoke installer ke prefix
  sementara, dan benchmark bootstrap informasional. Dokumentasi baru:
  `docs/roadmap-1.0.md` dan `docs/benchmark.md`.
- Corpus bertambah menjadi 38 berkas (24 positif + 14 negatif), termasuk
  `fitur_090.svr`, `stdlib_bawaan.svr`, `batas_array.svr` (kode keluar 134),
  dan negatif tipe/argumen/`return`/kondisi/`unsafe`/cast/duplikat/builtin.
  Contoh baru `examples/fitur_090.svr`.

### Diubah

- `let` tanpa initializer kini zero-init untuk skalar dan aggregate
  bertipe jelas; `let` tanpa initializer dan tanpa tipe ditolak (galat 112).
- Versi kompilator naik menjadi `svarac 0.9.0`; `INSTALLER_VERSION` 0.9.0.
  Seed `seed/svarac` dirotasi secara eksplisit ke `gen2` 0.9.0 (hash
  `3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`) dan
  hash tercatat di `alat/jalankan.svr` diperbarui; dari keadaan bersih
  `sha256(seed) == sha256(gen2) == sha256(gen3)`. Seed 0.8.0 sebelumnya
  (`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`) tetap
  ada di histori Git.

### Dibatasi (tetap belum tersedia)

- Slice/`str` fat pointer, tagged union, generics, closure, modul/impor,
  `defer`, float, optimizer, ARM64, dan copy-by-value aggregate
  penuh/sret. Model aggregate tetap penunjuk ke data frame.

## [0.8.0] - 2026-12-16

### Diubah (breaking) — Redesain sintaks dan semantik inti 0.8.0

- Seluruh sumber kompilator `compiler_native/utama.svr`, alat bootstrap
  `alat/jalankan.svr`, corpus `tests/native/`, dan contoh dimigrasikan ke
  sintaks internasional: `fn`, `struct`, `let`, `let mut`, `const`,
  `if`/`else`, `while`, `for`, `return`, `break`, `continue`,
  `true`/`false`, `void`, `and`/`or`/`not`, `*mut T`/`*const T`, `[T; N]`,
  komentar `//` dan `/* ... */`. Alias kata kunci lama dan `[N]T` masih
  diterima sementara oleh lekser/parser untuk transisi, bukan sintaks
  kanonik.
- Binding immutable ditegakkan: `let` dan `const` menolak penugasan ke
  binding, bidang, elemen array, dan `*p` dengan galat 95 (kode keluar 13).
  `let mut` adalah binding mutable; `usize`/`isize` saat ini alias 64-bit.
- Tulis melalui `*const T` ditolak saat kompilasi (galat 95).
- Operator logika `and`/`or`/`not` dan `&&`/`||`/`!` memakai short-circuit;
  bug codegen yang sebelumnya mengevaluasi operan kanan diperbaiki.
- Operator alamat `&aggregate` (struct/array) mengembalikan alamat data
  aggregate, bukan alamat slot penunjuk lokal; akses field/indeks melalui
  pointer struct/array kembali benar.
- Seed `seed/svarac` dirotasi ke hash
  `e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`;
  bukti bootstrap `sha256(gen2) == sha256(gen3)` diverifikasi ulang dan
  hash seed diperbarui di `alat/jalankan.svr`.
- Corpus bertambah menjadi 25 berkas (21 positif + 4 negatif), termasuk
  `fitur_080.svr`, `immutabel_gagal.svr`, dan `ptr_konst_gagal.svr`.
- Versi kompilator naik menjadi `svarac 0.8.0`; installer
  `INSTALLER_VERSION` 0.8.0 dan proyek hasil `svara init` memakai sintaks
  baru.
- Contoh interpreter-era di `examples/` yang tidak dikompilasi `svarac`
  dibersihkan dan diganti contoh 0.8 yang berjalan (`halo`, `fibonacci`,
  `struct_pointer`); dokumen `README.md`, `ARCHITECTURE.md`,
  `docs/native/*`, dan `docs/rfc/*` diselaraskan dengan batas implementasi
  nyata (slice/`str`, `unsafe`, enum, bounds check, copy-by-value aggregate
  tetap proposal).

Catatan: entri di bawah yang menyebut sintaks lama (`fungsi`, `variabel`,
`tetap`, `[N]T`, `untuk`, `*T`) adalah catatan historis evolusi 0.7.x yang
kini dimigrasikan ke sintaks 0.8.0.

### Ditambahkan

- Installer `install.sh`: bootstrap `seed → gen2 → gen3`, verifikasi fixpoint,
  uji corpus, pasang `svarac` + wrapper `svara` ke `$PREFIX/bin` (default
  `$HOME/.local/bin`), opsi `--prefix`, `--no-test`, `--no-build`,
  `--uninstall`, dan mode remote `curl | sh` (butuh `git`).
- Wrapper CLI `svara`: `init/new`, `build`, `run`, `check`, `version`, `help`,
  serta `svara <berkas.svr>` untuk kompilasi+eksekusi.
- Dokumentasi `docs/install.md` dan RFC desain `docs/rfc/RFC-010`.
- Indeks teks berbasis karakter (termasuk negatif), `kode_karakter(teks)`,
  dan `karakter(kode)` untuk pemrosesan Unicode pada backend natif.
- `potong(teks|daftar, mulai[, akhir])` berbasis karakter untuk teks dan
  elemen untuk daftar, termasuk indeks negatif.
- Variabel global level atas yang dapat diakses dan diubah dari fungsi;
  dengan `fungsi utama()`, deklarasi global dijalankan sebelum `utama`.
- Dukungan `impor "svara:berkas"` dengan `berkas_baca`, `berkas_tulis`,
  `berkas_tambah`, dan `berkas_ada` melalui syscall Linux langsung.
- Daftar teks `["a", "b"]` di arena: `panjang`, indeks baca/tulis, `cetak`
  dengan tanda kutip, `untuk ... dalam`, `potong`, serta parameter dan nilai
  kembali fungsi, sejajar dengan daftar bilangan.
- `untuk ... dalam teks` mengiterasi per karakter Unicode, dengan indeks
  opsional, mengikuti semantik interpreter.
- `gabung(daftar_teks, pemisah)` menyatukan daftar teks dengan pemisah,
  termasuk daftar kosong dan elemen kosong.
- `berisi`, `mulai_dengan`, `berakhir_dengan`, dan `cari` untuk pemeriksaan
  serta pencarian teks; `cari` mengembalikan indeks karakter atau `-1`.
- Nama variabel dalam blok bersaudara dapat dipakai ulang; pesan galat
  shadowing tetap muncul untuk deklarasi yang menimpa nama aktif.
- Galat runtime yang jelas untuk posisi potong di luar batas dan kegagalan
  membaca/menulis berkas.
- Anotasi tipe eksplisit `: i64`, `: u8`, `: bool`, `*T`, dan `[N]T` pada
  variabel, parameter, serta nilai kembali.
- `struct` dengan tata letak tetap, literal, akses dan ubah bidang, struct
  bersarang, serta auto-deref melalui pointer `*T`.
- Pointer `&` dan dereference `*`, penugasan `*p = v`, `&arr[i]`, `&s.field`,
  dan aritmetika pointer yang diskalakan menurut ukuran elemen.
- Array panjang tetap `[N]T`: literal, inisialisasi nol, indeks baca/tulis, dan
  alamat elemen.
- Arena umum `alok(ukuran)` yang dipakai bersama teks, daftar, struct, array,
  dan pointer, ditambah syscall mentah `syscall` serta pembungkus `baca`,
  `tulis`, `buka`, `tutup`, dan `mmap`.
- Operator bitwise `&`, `|`, `^`, `~` serta geser logis `<<` dan `>>`.
- Perakit x86-64 dan penulis ELF64 internal, sehingga `svara native` tidak lagi
  membutuhkan GNU `as` atau `ld`.
- Test end-to-end untuk struct, pointer, array tetap, syscall berkas, arena,
  `mmap`, dan keluaran ELF64 statis.
- Kompilator Svara Core yang self-hosted di `compiler_native/utama.svr`
  (lexer, parser, inferensi tipe, code generator x86-64, penulis ELF64):
  seed membangun `gen2`, `gen2` membangun `gen3`, dan hash keduanya identik.
- Build mandiri tanpa Rust/Cargo: biner seed gen1 diawetkan sebagai
  `seed/svarac`; alat `alat/jalankan.svr` menjalankan
  `seed → gen2 → gen3` dan memverifikasi fixpoint, serta memeriksa
  corpus `tests/native/` pada gen2/gen3.
- Diagnostik jangka-menengah: aritmetika pointer `+`/`-` pada kompilator
  self-hosted kini diskalakan menurut ukuran elemen, dan logika pendek
  `dan`/`atau` berhenti sebelum dereferensi penunjuk nol.
- **Pematangan Core 0.7.0:** literal teks `"..."` sebagai `*u8` terminasi-nol
  dengan escape termasuk `\xHH`; literal karakter ASCII `'a'`; literal
  angka hex `0x`, biner `0b`, dan pemisah `_`; literal array tetap dan
  deklarasi array tanpa inisialisasi (nol).
- Perulangan `untuk init; kondisi; langkah { ... }` gaya-C dengan
  `lanjut` menuju langkah.
- Builtin berkas dan keluaran yang hilang dari backend Rust kini kembali
  di kompilator self-hosted: `cetak` (teks dan bilangan), `baca`, `tulis`,
  `buka`, `tutup`, `keluar`, dan `mmap`.
- CLI `svarac`: validasi wajib `-o`, `svarac --help`/`-h`, dan
  `svarac --version` (`0.7.0`); berkas masuk dibaca sampai EOF.
- Literal struct `Titik { x: 1, y: 2 }` dengan validasi bidang lengkap
  (hilang/ganda/tidak dikenal ditolak).

### Diubah

- Pemeriksaan CI “tanpa bahasa luar” kini mengecualikan `install.sh` sebagai
  satu-satunya skrip shell bootstrap instalasi; skrip `.sh` lain tetap ditolak.
- **Kecepatan kompilator:** objek tipe dan vektor parameter kini dialokasikan
  dari arena bump (bukan satu `mmap` per tipe), tipe primitif/penunjuk
  di-cache, dan vektor bidang hanya untuk struct. Kompilasi-diri turun
  dari ±41 ms menjadi ±13 ms; batas eksplisit 256 parameter dan 256 bidang
  struct menggantikan overflow diam-diam.
- **Kecepatan biner hasil:** literal yang muat i32 memakai immediate 32-bit
  (bukan selalu `movabs`), dan operasi biner/majemuk dengan operand kanan
  sederhana tidak lagi memakai push/pop (kiri disimpan di `rcx`). Benchmark
  loop aritmetika ±1,7× lebih cepat. Karena algoritma emisi berubah, seed
  dirotasi sekali (prosedur di `docs/native/bootstrap.md` §7).
- Daftar natif kini homogen per tipe: daftar bilangan atau daftar teks;
  daftar campuran ditolak saat kompilasi.
- `svara native` menulis header dan segmen ELF langsung tanpa timestamp, path
  sementara, simbol, atau build ID sehingga hasilnya deterministik.
- Tanda tangan fungsi dapat memakai anotasi eksplisit; inferensi dari argumen
  dan `kembali` tetap tersedia untuk kode tanpa anotasi.
- Test bertambah menjadi 51 test natif dan 14 test paritas interpreter/natif.
- **F5 — Rust diarsipkan:** seluruh berkas `.rs`, `Cargo.toml`/`Cargo.lock`,
  dan harness test Rust dihapus dari HEAD (tersimpan di histori Git).
  CI kini hanya menjalankan bootstrap seed dan corpus native melalui
  `alat/jalankan.svr`; tidak ada langkah yang memanggil Cargo, skrip shell,
  atau Makefile.
- Test kini berbasis corpus `tests/native/*.svr` plus verifikasi hash
  bootstrap, bukan harness Rust.
- Seluruh skrip shell dan `Makefile` dihapus; build, uji, pasang, dan
  hapus kini program Svara `alat/jalankan.svr`, dan CI menegaskan tidak
  ada berkas `.rs`, `.sh`, atau `Makefile` di repo.

### Diperbaiki

- Operator alamat `&` kini benar: sebelumnya `&x` menyimpan *nilai* `x`
  sebagai penunjuk, sehingga `*(&x)` segfault pada biner hasil. Berlaku
  untuk variabel lokal, `&a[i]`, `&s.bidang`, dan `&*p`.
- Komentar blok yang tidak ditutup (`/* …`) kini ditolak lekser (galat 59)
  alih-alih diterima diam-diam sampai akhir berkas.
- Penugasan majemuk (`+=`, `-=`, `*=`, `/=`, `%=`) kini benar-benar
  majemuk — sebelumnya token operator diabaikan sehingga `x += 5`
  berperilaku seperti `x = 5` — termasuk untuk bidang struct, `*p`,
  elemen array, dan diskalasi penunjuk.
- Indeks penunjuk `p[i]` kini menghitung alamat elemen yang benar;
  sebelumnya semua indeks menunjuk slot yang sama.
- Galat tipe/codegen (misalnya memanggil fungsi yang tidak terdefinisi)
  kini menggagalkan kompilasi dengan kode keluar `13` dan pesan di stderr,
  alih-alih menulis biner sampah secara diam-diam. Galat lekser/parser
  menyertakan baris dan kolom. Uji negatif `tests/native/harus_gagal.svr`
  mengunci perilaku ini di mode `uji` alat bootstrap.
- Deklarasi variabel tanpa anotasi tipe (`variabel t = 65`) tidak lagi
  membuat kompilator segfault karena dereferensi penunjuk tipe nol;
  inferensinya kini bekerja.
- Angka cacat (`0b102`, `123abc`, `'ab'`) ditolak dengan benar, bukan
  salah kompilasi diam-diam.
- Encoding immediate `movabs` pada perakit seed, sehingga literal 64-bit di
  luar jangkauan `i32` terkompilasi dengan benar (diwariskan ke biner seed).
- Inferensi seed menerima tipe kembali penunjuk yang kompatibel
  (misalnya `*T` dan `*u8`) dalam satu fungsi yang sama.

### Catatan

- F2 selesai: backend natif menghasilkan ELF64 statis langsung tanpa GNU
  binutils.
- F3–F5 selesai: kompilator ditulis di Svara Core, bootstrap deterministik
  terbukti (`sha256(gen2) == sha256(gen3)`), dan Svara tegak sendiri tanpa
  Rust/Cargo. Interpreter dinamis versi 0.6.0 ke bawah hanya ada di histori
  Git.

## [0.6.0] - 2026-12-07

Rilis ini memperluas backend natif M1: tanda tangan fungsi disimpulkan,
teks dapat dikonversi dan digabung, `pilih` serta `rentang` didukung, dan
daftar bilangan dapat dibaca, diubah, dicetak, serta diiterasi. Semua nilai
dinamis memakai arena statis 1 MiB tanpa menambah dependensi Rust.

### Ditambahkan

- Inferensi tanda tangan fungsi: tipe parameter disimpulkan dari argumen dan
  tipe kembali dari `kembali` (`bilangan`, `logika`, `teks`, atau `daftar`),
  termasuk fungsi yang saling memanggil.
- `panjang(teks)` dan perbandingan teks `==`/`!=`/`<`/`>`/`<=`/`>=`.
- `ke_teks(...)` dan penggabungan teks dengan `teks`, `bilangan`, atau
  `logika` melalui arena bump allocator statis 1 MiB di `.bss`.
- `pilih`/`kasus`/`selainnya` pada backend natif.
- `untuk ... dalam rentang(...)` dengan langkah positif, negatif, atau
  bawaan; langkah nol menghentikan biner dengan kode keluar `1`.
- Daftar bilangan `[...]` di arena: `panjang`, indeks baca/tulis (termasuk
  indeks negatif), `cetak` bergaya `[1, 2, 3]`, dan `untuk ... dalam daftar`
  dengan snapshot serta indeks opsional.
- Folder keluaran `-o` dibuat otomatis bila belum ada.
- Galat runtime yang jelas untuk indeks daftar di luar batas.

### Diubah

- Dokumentasi M1 menjelaskan semantik integer, tipe yang disimpulkan, dan
  batasan daftar bilangan.
- Test bertambah menjadi 30 test natif dan 7 test paritas interpreter/natif.

### Catatan

- Backend masih memakai `as`/`ld`. Emitter ELF langsung dan self-hosting
  ditargetkan pada fase F2–F4 di `docs/native/`.

## [0.5.0] - 2026-12-07

Rilis ini menghadirkan jalur kompilasi natif pertama tanpa menambah
dependensi Rust. Interpreter tetap menjadi jalur utama dan paling lengkap.

### Ditambahkan

- Perintah `svara native` (alias `natif`) yang mengompilasi subset integer
  menjadi ELF64 statis x86-64 melalui assembly dan GNU `as`/`ld`.
- Dukungan natif M1: `variabel`, `tetap`, aritmetika `i64`, perbandingan,
  logika, `jika`, `selama`, `untuk`, `hentikan`, `lanjut`, fungsi maksimal
  enam parameter, rekursi, `cetak` bilangan/logika/teks, dan `fungsi utama()`
  sebagai titik masuk.
- Opsi `--simpan-asm` untuk menyimpan assembly perantara.
- Galat kompilasi yang jelas untuk fitur di luar subset: daftar, kamus,
  indeks, closure, `coba`/`tangkap`, `impor`, `pilih`, dan `untuk ... dalam`.
- Pengaman runtime pembagian dengan nol dengan kode keluar `1`.
- Contoh `examples/natif.svr` dan test end-to-end `tests/natif.rs`.

### Diubah

- `JenisGalat` memiliki varian baru `Kompilasi`.
- Dokumentasi status membedakan interpreter dinamis dari backend natif M1.

### Catatan

- Backend masih memakai `as`/`ld`. Emitter ELF langsung dan self-hosting
  ditargetkan pada fase F2–F4 di `docs/native/`.

## [0.4.0] - 2026-12-06

Rilis ini memperluas bahasa, pustaka bawaan, dan CLI secara besar-besaran
tanpa menambah dependensi eksternal.

### Ditambahkan

- Operator pangkat `**` (right-associative) dan compound assignment `**=`.
- Ekspresi ternary `kondisi ? benar : salah` dan operator gabung kosong
  `nilai ?? bawaan`.
- Blok `akhirnya` pada `coba`, termasuk `coba { } akhirnya { }` tanpa `tangkap`.
- Nilai bawaan parameter fungsi, dievaluasi saat panggilan dan boleh merujuk
  parameter sebelumnya.
- Literal daftar, kamus, dan panggilan fungsi multi-baris dengan trailing comma.
- Pembantu teks: `kapital`, `judul`, `ulangi`, `hitung`, `ganti_sekali`,
  `pad_kiri`, `pad_kanan`, `potong_kiri`, `potong_kanan`, `pecah_baris`,
  `kode_karakter`, `karakter`, templat `format`, dan pencocokan pola `cocok`.
  `format` mendukung lebar, perataan, pengisi, dan presisi angka.
- Pembantu koleksi: `pertama`, `terakhir`, `maksimum`, `minimum`, `unik`,
  `ratakan`, `irisan`, `gabungan`, `selisih`, `zip`, `enumerasi`, `ambil`,
  `buang`, `hapus_kunci`, `ambil_kunci`, `gabung_kamus`, `entri`, dan
  `dari_entri`.
- Pembantu koleksi tambahan: `partisi`, `frekuensi`, `indeks_semua`, dan
  `putar`.
- Pembantu koleksi tingkat tinggi: `setiap`, `temukan`, `temukan_indeks`,
  `hitung_saring`, `ambil_selama`, `buang_selama`, `peta_datar`,
  `urutkan_dengan`, `kelompokkan`, `peta_kamus`, dan `saring_kamus`.
- `rentang(n)` sebagai pintasan `rentang(0, n)`.
- Matematika tambahan: `pi`, `e`, `log`, `log10`, `eksp`, `sin`, `cos`, `tan`,
  `asin`, `acos`, `atan`, `atan2`, `ke_derajat`, `ke_radian`, `faktorial`,
  `gcd`, `lcm`, `tanda`, `batasi`, `pecahan`, `acak_pilih`, `waktu_mili`,
  dan `tanggal_utc`.
- JSON bawaan: `json_urai`, `json_tulis`, dan `json_tulis_indah`, termasuk
  escape Unicode dan pasangan surrogate.
- Encoding bawaan: `base64_encode`, `base64_decode`, `hex_encode`,
  `hex_decode`, `url_encode`, dan `url_decode`.
- Pembantu sistem: `argumen`, `lingkungan_ambil`, `lingkungan_semua`, `tidur`,
  `nama_os`, dan `arsitektur`.
- Assertion tambahan: `tegaskan_sama` dan `tegaskan_isi`.
- Modul berkas diperluas: `berkas_info`, `berkas_buat_folder`,
  `berkas_hapus_folder`, `berkas_hapus_pohon`, `berkas_salin`, `berkas_pindah`,
  `berkas_nama`, `berkas_folder`, `berkas_ekstensi`, dan `berkas_gabung`.
- Respons HTTP bisa memakai status kustom, header, dan body terstruktur.
- Perintah CLI `eval`, `check`, dan `run`, serta alias `periksa` dan
  `jalankan`.
- Argumen baris perintah diteruskan ke program dan dibaca lewat `argumen()`,
  dengan pemisah `--`.
- `svara uji` menerima banyak berkas/folder dan menjelajah `.svr` secara
  rekursif, lalu menampilkan total gabungan.
- Contoh `examples/fitur_baru.svr` dan `examples/json.svr`.

### Diubah

- Versi naik menjadi 0.4.0.
- Registri bawaan dipecah menjadi modul `json`, `kode`, dan `sistem`.
- Galat sintaks pada argumen yang tidak ditutup kini menunjuk token penutup
  yang sebenarnya.

### Diperbaiki

- Seluruh lint `cargo clippy --all-targets -- -D warnings` bersih.

## [0.3.1] - 2026-12-05

### Ditambahkan

- `install.sh`, installer mandiri seperti bahasa besar: build otomatis,
  `--prefix`, `--bin-dir`, `--no-path`, `--uninstall`, `--quiet`, dan bantuan.
- Installer mendeteksi shell, menambahkan `PATH` secara idempoten, dan
  memverifikasi biner hasil pemasangan.
- `Makefile` dengan target `build`, `install`, `uninstall`, `test`, dan `clean`.
- `svara install` sekarang memeriksa apakah folder tujuan sudah ada di `PATH`
  dan menampilkan perintah `export` yang tepat bila belum.
- `svara install` menerima `--prefix <folder>` selain `--dir`/`--bin-dir`.

### Diubah

- Dokumentasi instalasi menampilkan jalur cepat `./install.sh`, `make install`,
  dan `cargo install --path .`.
- Versi naik menjadi 0.3.1.

## [0.3.0] - 2026-12-05

### Ditambahkan

- Fungsi sebagai nilai: fungsi bisa disimpan di variabel, dikirim sebagai
  argumen, dan dikembalikan dari fungsi lain.
- Fungsi anonim dengan sintaks `fungsi(x) { ... }`.
- Closure leksikal; variabel yang ditangkap dibaca dan diubah lewat scope
  bersama, sehingga pola penghitung dan state pribadi bisa dibuat.
- Tipe runtime baru `fungsi`, termasuk `tipe()`, perbandingan identitas, dan
  representasi teks.
- Fungsi tingkat tinggi `panggil`, `peta`, `saring`, dan `lipat`.
- Blok uji bawaan `uji "nama" { ... }` dan assertion `tegaskan(kondisi, pesan)`.
- Perintah `svara uji [berkas]` dengan laporan lulus/gagal dan kode keluar `1`
  bila ada kegagalan.
- Perintah `svara init [folder]` untuk membuat `modul.svr`, `utama.svr`,
  `uji.svr`, dan `README.md`.
- Perintah `svara install [--dir <folder>]` untuk memasang biner, default ke
  `$HOME/.local/bin`.
- Alias CLI `pasang`, `inisialisasi`, dan `test`.
- Contoh `examples/closure.svr` dan `examples/uji.svr`.

### Diubah

- Deklarasi fungsi kini mengikat nama di lingkungan leksikal, bukan di tabel
  global terpisah. Fungsi di dalam blok tidak lagi bocor ke luar blok.
- Pemanggilan `nama(...)` mencari nilai fungsi pada variabel lebih dulu, lalu
  fungsi khusus, pustaka bawaan, dan modul.
- Scope `Lingkungan` memakai `Rc<RefCell<...>>` agar bisa ditangkap closure.
- Versi naik menjadi 0.3.0; dokumentasi CLI, README, dan arsitektur diperbarui.

### Diperbaiki

- Pemanggilan fungsi memulihkan lingkungan pemanggil dengan benar, termasuk
  ketika fungsi menghasilkan galat.

## [0.2.0] - 2026-12-04

### Ditambahkan

- Operator logika `dan`/`&&`, `atau`/`||`, `tidak`/`!` dengan short-circuit.
- Operator modulo `%`, perbandingan `>=` dan `<=`.
- Penugasan compound `+=`, `-=`, `*=`, `/=`, `%=`.
- Literal `kosong`, escape string, komentar blok, dan pemisah angka `_`.
- Perulangan `untuk` C-style dan `untuk ... dalam` untuk teks, daftar, kamus.
- `hentikan`, `lanjut`, dan rantai `selainnya jika`.
- Daftar `[...]`, kamus `{...}`, indeks, indeks negatif, dan indeks bersarang.
- Penugasan indeks dan penugasan compound pada indeks.
- Akses properti kamus dengan notasi titik (`orang.nama`, `orang.alamat.kota`).
- Komentar pagar `#` selain `//` dan `/* ... */`.
- Alias `bila` untuk `jika` dan `selama` untuk `ulang`.
- Struktur `pilih` / `kasus` / `selainnya` dengan beberapa pola per kasus.
- Bentuk `untuk indeks, item dalam koleksi` untuk iterasi berindeks.
- Penanganan galat `coba` / `tangkap` / `lempar`.
- Pustaka bawaan teks, matematika, koleksi, konversi, waktu, dan angka acak.
- Bantuan koleksi `salin`, `ada`, `rentang`, `urutkan`, `balik`, `jumlah`,
  dan `rata_rata`; `potong` dan `cari` kini juga menerima daftar.
- Modul `svara:berkas` diperluas: tambah, hapus, dan daftar berkas.
- Impor berkas `.svr` lain dengan resolusi relatif terhadap folder modul,
  pemuatan sekali saja, dan penanganan impor melingkar.
- REPL interaktif dengan state persisten dan prompt multi-baris.
- Opsi CLI `--help`, `--version`, serta mode baca program dari stdin.
- Diagnostik berposisi dengan cuplikan baris dan penanda kolom.
- Tes integrasi end-to-end, contoh program, README, dan CI.

### Diubah

- `Nilai` dipindahkan ke modul `nilai.rs` dan memakai `Rc` untuk teks/koleksi.
- Definisi fungsi memakai `Rc` agar tidak dikloning setiap panggilan.
- Blok `jika`/`selainnya`/perulangan memakai scope sendiri.
- Profil rilis memakai LTO, satu codegen unit, strip, dan `panic = "abort"`.
- Biner keluar dengan kode `1` saat terjadi galat.
- Struktur crate dipisah menjadi library, front-end `bahasa`, runtime, CLI,
  dan fasad `Mesin`.
- Manajemen scope dikurung dalam tipe `Lingkungan`.
- Pustaka bawaan dipecah per domain dan memakai registri penangan.
- Dokumentasi arsitektur ditambahkan di `ARCHITECTURE.md`.

### Diperbaiki

- Unary minus dan plus sekarang didukung (`-5`, `2 - -3`).
- Variabel di dalam blok tidak lagi bocor ke scope luar.
- Posisi kolom token dan pesan galat kini akurat.
- Output yang dipipe ke pembaca yang menutup lebih awal (misalnya `| head`)
  tidak lagi memicu panic broken pipe.

## [0.1.0] - 2026-12-04

### Ditambahkan

- Lexer, parser recursive-descent, AST, dan evaluator awal.
- Variabel, konstanta, fungsi, rekursi, percabangan, dan perulangan `ulang`.
- Fungsi bawaan `cetak` dan modul `svara:berkas` serta `svara:http`.
