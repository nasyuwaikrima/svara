# Svara

**Svara** adalah bahasa pemrograman sistem statis untuk Linux x86-64 dengan
kompilator **self-hosted** yang ditulis sepenuhnya di Svara Core. Tidak ada
Rust, Cargo, libc, interpreter, assembler, atau linker eksternal di jalur
build; biner hasil adalah ELF64 statis yang memakai syscall Linux langsung.

```svara
enum Warna { Merah, Hijau = 5, Biru }
struct Titik {
    x: i64
    y: i64
}

fn main() -> i64 {
    let mut t: Titik = Titik { x: 3, y: 4 }
    let mut p: *mut Titik = &mut t
    p.x += 1
    if Warna.Biru != 6 { return 1 }
    cetak(p.x + p.y)
    return 0
}
```

```bash
./install.sh          # bootstrap, uji, lalu pasang ke $HOME/.local/bin
svarac program.svr -o program
./program
```

## Status

- Versi kompilator: **0.10.0** (`svarac --version`).
- Model eksekusi: kompilator self-hosted → ELF64 x86-64 statis.
- Sintaks kanonik: `fn`, `struct`, `enum`, `let`, `let mut`, `const` (global
  compile-time), `if`/`else`, `while`, `for`, `return`, `break`, `continue`,
  `true`/`false`, `void`, `and`/`or`/`not`, `*mut T`/`*const T`, `[T; N]`,
  cast `as`, `&x`/`&mut x`, serta `unsafe {}` dan `unsafe fn`.
- Tipe yang diimplementasikan: `i64`, `u8`, `bool`, `usize`/`isize` (alias
  64-bit pada x86-64), pointer mentah, array tetap, struct, enum C-like tanpa
  payload, dan `void`.
- Lisensi: MIT.

> **Status jujur:** kompilator sudah self-hosting dan deterministik.
> `seed/svarac` (0.10.0, hasil rotasi eksplisit dari `gen2` 0.10.0, hash
> `9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`)
> mengompilasi seluruh sumber kompilator (9 berkas `.svr` di
> `compiler_native/`) menjadi `gen2`, lalu `gen2` mengompilasi sumber yang
> sama menjadi `gen3` dengan
> `sha256(seed) == sha256(gen2) == sha256(gen3)`. Seed 0.9.0 sebelumnya
> (`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`) dan
> 0.8.0 (`e2936647…deb3b`) tetap tersedia di histori Git (lihat
> [docs/native/bootstrap.md](docs/native/bootstrap.md)). 0.10.0 adalah
> **irisan sintaks/semantik yang diimplementasikan**, bukan seluruh proposal
> RFC dan belum 1.0.0; lihat [Batas 0.10.0](#batas-0100) di bawah,
> [docs/native/svara-core.md](docs/native/svara-core.md), dan
> [docs/roadmap-1.0.md](docs/roadmap-1.0.md).

## Fitur yang tersedia

- Sintaks internasional: `fn`, `struct`, `enum`, `let`/`let mut`/`const`,
  `if`/`else`, `while`, `for init; kondisi; langkah`, `return`, `break`,
  `continue`, `true`/`false`, `void`, `and`/`or`/`not`, `*mut T`/`*const T`,
  `[T; N]`, komentar `//` dan `/* ... */`.
- `const` global compile-time: nilai ekspresi konstan (literal, identitas
  `const` lain, varian `enum`, aritmetika, cast skalar); dipakai inline.
- Enum C-like tanpa payload: `enum Warna { Merah, Hijau = 5, Biru }`,
  diakses `Warna.Biru`, bernilai `i64`, dapat dipakai dalam ekspresi konstan.
- Cast eksplisit `expr as Tipe` untuk skalar (`i64`/`u8`/`bool`/enum,
  termasuk truncasi `300 as u8 == 44`) dan, di dalam `unsafe`, antar-pointer
  dan pointer↔integer.
- Referensi eksplisit: `&x` menghasilkan `*const T`, `&mut x` menghasilkan
  `*mut T`. Tulis melalui `*const T` ditolak saat kompilasi.
- `unsafe {}` dan `unsafe fn`: pemanggilan `unsafe fn` dan cast
  pointer↔integer / antar-pointer berbeda wajib berada dalam konteks
  `unsafe`. Isi `unsafe fn` sendiri adalah konteks unsafe penuh.
- Binding immutable dengan `let`/`const`; penugasan lewat binding immutable
  ditolak saat kompilasi (galat 95). `let mut` mutable. `let` tanpa
  initializer menghasilkan nol untuk skalar dan aggregate yang bertipe.
- Pointer mentah: `&x`/`&aggregate`, `*p`, auto-deref bidang `p.x`, indeks
  `p[i]`, aritmetika pointer yang diskalakan ukuran elemen, serta penolakan
  tulis melalui `*const T`.
- Pemeriksaan tipe saat kompilasi untuk: initializer `let`, penugasan dan
  penugasan majemuk, argumen (fungsi pengguna dan builtin), `return`,
  elemen dan jumlah elemen array literal, kondisi `if`/`while`/`for`
  (harus `bool`), literal struct, operator aritmetika/bitwise/perbandingan/
  logika, serta ekspresi yang berdiri sebagai pernyataan. Deklarasi duplikat
  lintas fungsi/`const`/struct/enum dan parameter ganda ditolak (galat 118).
- Pengetatan tipe ala TypeScript: pelebaran aman `u8`→`i64` dan enum→`i64`
  diizinkan; penyempitan implisit `i64`→`u8`, `i64`→enum, campuran enum
  berbeda, dan pointer ke tipe elemen berbeda ditolak (galat 96/113). Cast
  eksplisit `as` wajib untuk penyempitan. Literal untuk konteks `u8` harus
  dalam rentang 0..255; literal enum harus cocok dengan varian terdaftar.
  Pembagian/modulo dengan nol konstan ditolak saat kompilasi (galat 122).
- Diagnostik kaya ke stderr: `GAGAL: <pesan> (galat N)`, posisi
  `--> berkas:baris:kolom` per berkas masukan, potongan baris sumber dengan
  caret `^`, baris `= diharapkan`/`= didapat` untuk galat tipe/operator/
  argumen/cast/`return`, dan `= petunjuk` untuk kode umum. Galat lexer (10),
  parser (11), `main` hilang (12), dan codegen (13) memakai format yang sama.
- Driver multi-berkas: `svarac a.svr b.svr ... -o out` membaca satu atau
  lebih berkas (maks 1 MiB per berkas), menggabungkannya dengan newline
  sebagai satu unit kompilasi, dan memetakan posisi galat kembali ke berkas
  asal. Ini belum sistem modul/impor bahasa; semua deklarasi berbagi satu
  ruang nama dan deklarasi ganda lintas berkas ditolak (galat 118).
- Bounds check indeks array tetap `[T; N]`: indeks di luar rentang (termasuk
  negatif) menghentikan program dengan kode keluar 134. Indeks pointer tetap
  tidak diperiksa (unsafe).
- Layout struct natural dengan padding per penyelarasan field
  (`{a: u8, b: i64, c: u8}`: offset `b` di 8, `c` di 16); array-of-struct
  memakai ukuran data struct termasuk padding akhir.
- Operator logika short-circuit: `and`/`&&`, `or`/`||`, `not`/`!`.
- Literal: teks NUL-terminated dengan escape `\n`, `\t`, `\r`, `\0`, `\"`,
  `\\`, `\'`, `\xHH`; karakter ASCII; angka desimal/hex/biner dengan `_`;
  array tetap; dan literal struct.
- Struct, array tetap, perulangan C-style, penugasan majemuk (`+=`, `-=`,
  `*=`, `/=`, `%=`), serta builtin `cetak`, `baca`, `tulis`, `buka`, `tutup`,
  `keluar`, `mmap`, `syscall`, `ke_penunjuk`, `ke_bilangan`,
  `jumlah_argumen`, `argumen_mentah`, dan builtin stdlib minimal
  `salin_memori`, `isi_memori`, `panjang_teks`, `teks_sama`, `tulis_semua`,
  `baca_semua` (dengan validasi aritas dan tipe argumen).
- ELF64 statis dibuat langsung oleh kompilator tanpa `as`, `ld`, atau libc.
- CLI `svarac`, alat bootstrap `alat/jalankan.svr` (mode `bangun`, `uji`,
  `contoh`, `pasang`, `hapus`), alat format konservatif `alat/format.svr`
  (terpasang sebagai `svara-fmt`), installer `install.sh`, dan wrapper
  `svara` (`run`, `build`, `check`, `fmt`, `test`, `init`/`new`, `version`).

### Batas 0.10.0

Belum diimplementasikan; jangan dianggap tersedia:

- Slice/fat pointer `[]T`, `[]mut T`, dan tipe `str`; literal teks saat ini
  berupa pointer byte (dapat dianotasi `*const u8`).
- Tagged union/enum berpayload, generics, closure, dan `defer`.
- Modul/impor bahasa: driver multi-berkas menggabungkan isi berkas menjadi
  satu unit kompilasi; tidak ada `import`, namespace terpisah, atau
  kompilasi per modul.
- Gating `unsafe` untuk dereference/indeks/field pointer biasa dan konversi
  implisit `*void`: `unsafe` saat ini hanya diwajibkan untuk cast pointer
  berbahaya dan pemanggilan `unsafe fn`. Ini celah keamanan yang diketahui,
  bukan jaminan keamanan penuh sebelum 1.0.
- Copy-by-value aggregate penuh/sret: variabel struct/array tetap berupa
  penunjuk ke data frame dan argumen aggregate diteruskan sebagai penunjuk
  tersebut. Ini batasan model nilai yang diketahui, bukan detail tersembunyi.
- Type checker umum penuh (misalnya deteksi siklus/aliasing canggih,
  inference umum) dan optimizer.
- Float/floating-point, ARM64, dan sisipan berkas lewat `#`.

Alias kata kunci lama (`fungsi`, `variabel`, `tetap`, `jika`, `selainnya`,
`selama`, `untuk`, `kembali`, `hentikan`, `lanjut`, `benar`, `salah`,
`kosong`, `dan`, `atau`, `tidak`, `var`) dan bentuk `[N]T` masih diterima
lekser/parser untuk transisi, tetapi bukan sintaks kanonik dan tidak dipakai
di repo.

## Instalasi

Tidak perlu Rust, Cargo, assembler, linker, atau libc. Yang dibutuhkan hanya
seed `seed/svarac` (sudah disertakan) dan `sh` POSIX; mode remote juga
membutuhkan `git`.

### Cepat (disarankan)

```bash
./install.sh
```

Atau mode remote sekali jalan:

```bash
curl -fsSL https://raw.githubusercontent.com/nasyuwaikrima/svara/main/install.sh | sh
```

Installer akan:

1. mengompilasi alat bootstrap dengan seed,
2. membangun `gen2` dan `gen3` serta memverifikasi fixpoint,
3. menjalankan corpus uji (kecuali `--no-test`),
4. memasang `svarac`, `svara-fmt`, dan wrapper `svara` ke `$HOME/.local/bin`,
5. menjalankan smoke test `svara init`/`run`/`fmt --check`.

Opsi:

```bash
./install.sh --prefix "$HOME/.svara"   # lokasi lain
./install.sh --no-test                 # lewati corpus
./install.sh --no-build                # pakai build/native/svarac-gen2 yang ada
./install.sh --uninstall               # hapus svarac, svara, dan svara-fmt
./install.sh --version                 # versi installer
```

Jika `$HOME/.local/bin` belum ada di `PATH`:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

Dokumentasi lengkap: [docs/install.md](docs/install.md).

### Bootstrap manual

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun    # seed -> gen2 -> gen3, verifikasi sha256(gen2) == sha256(gen3)
./jalankan uji       # compile + jalankan corpus pada gen2 dan gen3
./jalankan contoh    # compile + jalankan examples/ pada gen2 dan gen3
```

Contoh pemakaian langsung:

```bash
./build/native/svarac-gen2 examples/fibonacci.svr -o /tmp/fib
/tmp/fib
```

## Pemakaian CLI

```bash
svarac <input.svr>... -o <output>
svarac --help
svarac --version
```

Lebih dari satu berkas masukan dibaca berurutan dan digabung dengan newline
menjadi satu unit kompilasi (maksimal 1 MiB per berkas); deklarasi lintas
berkas saling terlihat dan deklarasi ganda ditolak. Ini bukan `import`/modul
bahasa.

Wrapper `svara` (dihasilkan installer):

```bash
svara init proyek-saya       # buat proyek baru (utama.svr)
cd proyek-saya
svara run utama.svr          # kompilasi lalu jalankan
svara build utama.svr        # kompilasi ke ./utama
svara check utama.svr        # cek kompilasi tanpa menyimpan biner
svara fmt utama.svr          # format konservatif di tempat
svara fmt --check utama.svr  # keluar 1 bila belum ternormalkan
svara test                   # corpus repo, dari pohon sumber (./jalankan uji)
svara version
```

`svara fmt` mendelegasikan ke biner `svara-fmt` di folder yang sama
(dikompilasi installer dari `alat/format.svr`). Format ini konservatif —
normalisasi tab, spasi akhir baris, CRLF, baris kosong berlebih, dan newline
akhir — bukan formatter indentasi penuh. `svara test` hanya tersedia di
pohon sumber Svara; di luar itu ia memberi pesan yang jelas dan memakai
`svara check`/`run` untuk satu berkas.

`svara` adalah wrapper tipis di atas `svarac`; program yang dijalankan
adalah biner native mandiri.

## Pengujian

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun
./jalankan uji
./jalankan contoh
```

Mode `uji` mengompilasi setiap berkas terdaftar di `tests/native/` dengan
`gen2` dan `gen3`, memeriksa binernya identik byte demi byte, menjalankannya,
dan membandingkan kode keluar dengan nilai harap. Corpus saat ini 49 berkas:
27 program positif (termasuk contoh bounds-check yang berhenti dengan kode
134) dan 22 program negatif (penolakan sintaks/tipe/mutability/`unsafe`/cast/
duplikat/builtin/operator/pembagian nol). Mode `uji` juga menjalankan uji
multi-berkas di `tests/multiberkas/`: pasangan `bantu.svr` + `utama.svr`
harus menghasilkan biner identik dengan kode keluar 42, dan pasangan
`ganda_a.svr` + `ganda_b.svr` harus ditolak dengan kode keluar 11. Mode
`contoh` melakukan hal yang sama untuk `examples/` (4 berkas, kode keluar 0).
CI menjalankan langkah yang sama, cek format seluruh `.svr` dengan
`svara-fmt --check`, smoke test installer ke prefix sementara, menolak
berkas `.rs`, `.sh` selain `install.sh`, atau `Makefile`, dan mencatat
benchmark bootstrap informasional (lihat [docs/benchmark.md](docs/benchmark.md)).

## Struktur Proyek

```text
seed/
  svarac               Biner seed 0.10.0 (diawetkan, trust anchor bootstrap)
compiler_native/
  utama.svr            Antarmuka CLI dan driver multi-berkas
  modul/
    inti.svr           Struct data, arena/mmap, helper dasar
    lekser.svr         Tokenisasi sumber Svara Core
    urai.svr           Parser tipe, deklarasi, pernyataan, ekspresi
    tipe.svr           Pemeriksaan tipe, kompatibilitas, cast, validasi builtin
    emitor.svr         Emitor x86-64: byte kode, instruksi, relokasi
    kode.svr           Codegen AST→x86-64: alamat, ekspresi, pernyataan, fungsi
    elf.svr            Penulis ELF64 statis
    diagnostik.svr     Pesan/petunjuk dan format diagnostik berposisi
  README.md            Kontrak direktori kompilator
alat/
  jalankan.svr         Alat bootstrap Svara: bangun, uji, contoh, pasang, hapus
  format.svr           Formatter konservatif: tab, spasi akhir baris, CRLF,
                       baris kosong, newline akhir (--check untuk CI)
tests/native/          Corpus Svara Core (27 positif + 22 negatif)
tests/multiberkas/     Uji driver multi-berkas (2 sukses + 2 duplikat lintas berkas)
examples/              Contoh program yang dapat dikompilasi (4 berkas)
docs/
  native/              Spesifikasi Core, bootstrap, arsitektur fase
  rfc/                 Proposal desain (status implementasi dicatat)
  roadmap-1.0.md       Kriteria dan sisa pekerjaan menuju 1.0.0
  benchmark.md         Metodologi dan angka benchmark bootstrap
  install.md           Panduan instalasi
install.sh             Installer satu berkas (satu-satunya .sh di repo)
README.md
CHANGELOG.md
ARCHITECTURE.md
```

Implementasi dinamis era interpreter 0.6.0 dan backend Rust F2 hanya tersisa
di histori Git; tidak ada berkas `.rs`, `Cargo.toml`, atau toolchain luar di
HEAD.

## Dokumentasi

- [docs/native/svara-core.md](docs/native/svara-core.md) — spesifikasi subset
  0.10.0 yang diimplementasikan.
- [docs/native/bootstrap.md](docs/native/bootstrap.md) — prosedur
  `seed → gen2 → gen3`, verifikasi hash, dan rotasi seed.
- [docs/native/README.md](docs/native/README.md) — peta jalan dan gerbang
  fase F0–F5.
- [docs/roadmap-1.0.md](docs/roadmap-1.0.md) — apa yang masih kurang untuk
  1.0.0.
- [docs/benchmark.md](docs/benchmark.md) — benchmark bootstrap.
- [docs/rfc/README.md](docs/rfc/README.md) — indeks proposal desain dan
  status implementasinya.
- [ARCHITECTURE.md](ARCHITECTURE.md) — arsitektur kompilator dan invariant.
- [CHANGELOG.md](CHANGELOG.md) — riwayat perubahan.

## Lisensi

MIT. Lihat [LICENSE](LICENSE).
