# Svara

**Svara** adalah bahasa pemrograman sistem statis untuk Linux x86-64 dengan
kompilator **self-hosted** yang ditulis sepenuhnya di Svara Core. Tidak ada
Rust, Cargo, libc, interpreter, assembler, atau linker eksternal di jalur
build; biner hasil adalah ELF64 statis yang memakai syscall Linux langsung.

```svara
struct Titik {
    x: i64
    y: i64
}

fn main() -> i64 {
    let mut t: Titik = Titik { x: 3, y: 4 }
    let p: *mut Titik = &t
    p.x += 1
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

- Versi kompilator: **0.8.0** (`svarac --version`).
- Model eksekusi: kompilator self-hosted → ELF64 x86-64 statis.
- Sintaks kanonik 0.8: `fn`, `struct`, `let`, `let mut`, `const`, `if`/`else`,
  `while`, `for`, `return`, `break`, `continue`, `true`/`false`, `void`,
  `and`/`or`/`not`, `*mut T`/`*const T`, dan `[T; N]`.
- Tipe yang diimplementasikan: `i64`, `u8`, `bool`, `usize`/`isize` (alias
  64-bit pada x86-64), pointer mentah, array tetap, struct, dan `void`.
- Lisensi: MIT.

> **Status jujur:** kompilator sudah self-hosting dan deterministik.
> `seed/svarac` mengompilasi `compiler_native/utama.svr` menjadi `gen2`,
> lalu `gen2` mengompilasi sumber yang sama menjadi `gen3` dengan
> `sha256(gen2) == sha256(gen3)`. Seed 0.8.0 dan kedua generasi memiliki
> hash `e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`.
> 0.8.0 adalah **irisan sintaks/semantik yang diimplementasikan**, bukan
> seluruh proposal RFC; lihat [Batas 0.8.0](#batas-080) di bawah dan
> [docs/native/svara-core.md](docs/native/svara-core.md).

## Fitur yang tersedia

- Sintaks internasional 0.8: `fn`, `struct`, `let`/`let mut`/`const`,
  `if`/`else`, `while`, `for init; kondisi; langkah`, `return`, `break`,
  `continue`, `true`/`false`, `void`, `and`/`or`/`not`, `*mut T`/`*const T`,
  `[T; N]`, komentar `//` dan `/* ... */`.
- Binding immutable dengan `let`/`const`; penugasan lewat binding immutable
  ditolak saat kompilasi (galat 95). `let mut` mutable.
- Pointer mentah: `&x`/`&aggregate`, `*p`, auto-deref bidang `p.x`, indeks
  `p[i]`, aritmetika pointer yang diskalakan ukuran elemen, serta penolakan
  tulis melalui `*const T`.
- Operator logika short-circuit: `and`/`&&`, `or`/`||`, `not`/`!`.
- Literal: teks NUL-terminated dengan escape `\n`, `\t`, `\r`, `\0`, `\"`,
  `\\`, `\'`, `\xHH`; karakter ASCII; angka desimal/hex/biner dengan `_`;
  array tetap; dan literal struct.
- Struct, array tetap, perulangan C-style, penugasan majemuk (`+=`, `-=`,
  `*=`, `/=`, `%=`), serta builtin `cetak`, `baca`, `tulis`, `buka`, `tutup`,
  `keluar`, `mmap`, `syscall`, `ke_penunjuk`, `ke_bilangan`,
  `jumlah_argumen`, dan `argumen_mentah`.
- ELF64 statis dibuat langsung oleh kompilator tanpa `as`, `ld`, atau libc.
- CLI `svarac`, alat bootstrap `alat/jalankan.svr`, installer `install.sh`,
  dan wrapper `svara`.

### Batas 0.8.0

Belum diimplementasikan; jangan dianggap tersedia:

- Slice/fat pointer `[]T`, `[]mut T`, dan tipe `str`; literal teks saat ini
  berupa pointer byte (`*mut u8` internal, dapat dianotasi `*const u8`).
- Blok/fungsi `unsafe {}`/`unsafe fn`, `&mut x`, dan cast eksplisit `as`.
- Enum/tagged union, generics, closure, modul/impor, dan `defer`.
- Bounds checking indeks (indeks di luar batas adalah undefined behavior).
- Layout struct dengan padding natural (saat ini satu field = satu slot 8 byte)
  dan copy-by-value aggregate (variabel aggregate berupa penunjuk/alias).
- Evaluasi compile-time penuh untuk `const` (`const` saat ini binding
  immutable yang nilainya runtime) dan type checker penuh.
- Multi-berkas: driver mengompilasi satu unit `.svr`.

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
4. memasang `svarac` dan wrapper `svara` ke `$HOME/.local/bin`,
5. menjalankan smoke test `svara init`/`run`.

Opsi:

```bash
./install.sh --prefix "$HOME/.svara"   # lokasi lain
./install.sh --no-test                 # lewati corpus
./install.sh --no-build                # pakai build/native/svarac-gen2 yang ada
./install.sh --uninstall               # hapus svarac dan svara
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
```

Contoh pemakaian langsung:

```bash
./build/native/svarac-gen2 examples/fibonacci.svr -o /tmp/fib
/tmp/fib
```

## Pemakaian CLI

```bash
svarac <input.svr> -o <output>
svarac --help
svarac --version
```

Wrapper `svara` (dihasilkan installer):

```bash
svara init proyek-saya       # buat proyek baru (utama.svr)
cd proyek-saya
svara run utama.svr          # kompilasi lalu jalankan
svara build utama.svr        # kompilasi ke ./utama
svara check utama.svr        # cek kompilasi tanpa menyimpan biner
svara version
```

`svara` adalah wrapper tipis di atas `svarac`; program yang dijalankan
adalah biner native mandiri.

## Pengujian

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun
./jalankan uji
```

Mode `uji` mengompilasi setiap berkas di `tests/native/` dengan `gen2` dan
`gen3`, memeriksa binernya identik byte demi byte, menjalankannya, dan
membandingkan kode keluar dengan nilai harap. Corpus saat ini 25 berkas:
21 program positif dan 4 program negatif (penolakan sintaks/tipe/mutability).
CI menjalankan langkah yang sama dan menolak berkas `.rs`, `.sh` selain
`install.sh`, atau `Makefile`.

## Struktur Proyek

```text
seed/
  svarac               Biner seed 0.8.0 (diawetkan, trust anchor bootstrap)
compiler_native/
  utama.svr            Kompilator self-hosted: lexer, parser, inferensi tipe,
                       codegen x86-64, penulis ELF64
  README.md            Kontrak direktori kompilator
alat/
  jalankan.svr         Alat bootstrap Svara: bangun, uji, pasang, hapus
tests/native/          Corpus Svara Core 0.8 (21 positif + 4 negatif)
examples/              Contoh program 0.8 yang dapat dikompilasi
docs/
  native/              Spesifikasi Core, bootstrap, arsitektur fase
  rfc/                 Proposal desain 0.8 (status implementasi dicatat)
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
  0.8.0 yang diimplementasikan.
- [docs/native/bootstrap.md](docs/native/bootstrap.md) — prosedur
  `seed → gen2 → gen3`, verifikasi hash, dan rotasi seed.
- [docs/native/README.md](docs/native/README.md) — peta jalan dan gerbang
  fase F0–F5.
- [docs/rfc/README.md](docs/rfc/README.md) — indeks proposal desain 0.8 dan
  status implementasinya.
- [ARCHITECTURE.md](ARCHITECTURE.md) — arsitektur kompilator dan invariant.
- [CHANGELOG.md](CHANGELOG.md) — riwayat perubahan.

## Lisensi

MIT. Lihat [LICENSE](LICENSE).
