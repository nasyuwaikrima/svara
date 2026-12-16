# Spesifikasi Svara Core 0.8 (Subset yang Diimplementasikan)

Dokumen ini adalah kontrak untuk subset bahasa yang **benar-benar
diimplementasikan** oleh kompilator self-hosted `compiler_native/utama.svr`
pada HEAD (`svarac 0.8.0`). Desain yang lebih luas tetap berstatus proposal
di [../rfc/README.md](../rfc/README.md); fitur proposal yang belum masuk daftar
di sini tidak boleh dianggap tersedia.

Tujuan desain:

1. Cukup kecil untuk diimplementasikan ulang di Svara sendiri.
2. Cukup lengkap untuk menulis lexer, parser, type checker terbatas, code
   generator, dan penulis ELF64 kompilator.
3. Tanpa garbage collector dan tanpa dependensi runtime.
4. Deterministik: input sama menghasilkan biner yang sama.

---

## 1. Batas implementasi 0.8.0

Sudah tersedia di kompilator self-hosted:

- Sintaks internasional: `fn`, `struct`, `let`, `let mut`, `const`, `if`,
  `else`, `while`, `for`, `return`, `break`, `continue`, `true`, `false`,
  `void`, `and`, `or`, `not`, `usize`, `isize`.
- Tipe `i64`, `u8`, `bool`, `usize`, `isize`, `*mut T`, `*const T`,
  `[T; N]`, `struct`, dan `void`.
- `let mut` (binding mutable), `let` (binding immutable), dan `const`
  (saat ini alias binding immutable; evaluasi compile-time penuh belum ada).
- Komentar `//` dan `/* ... */` (blok tidak bersarang).
- Operator logika `and`/`or`/`not` serta `&&`/`||`/`!` dengan short-circuit.
- Pointer mentah `*mut T`/`*const T`, `&x`, `*p`, akses bidang `p.x`, indeks
  `p[i]`, dan aritmetika pointer yang diskalakan ukuran elemen.
- Array tetap `[T; N]`, literal array, literal struct, dan perulangan
  C-style `for init; kondisi; langkah`.
- Builtin `cetak`, `baca`, `tulis`, `buka`, `tutup`, `keluar`, `mmap`,
  `syscall`, `ke_penunjuk`, `ke_bilangan`, `jumlah_argumen`, dan
  `argumen_mentah`.

Belum diimplementasikan (tetap proposal/tunda, jangan diklaim tersedia):

- Slice/fat pointer `[]T`, `[]mut T`, dan `str`; literal string saat ini
  bertipe pointer byte (`*mut u8` secara internal) dan dapat dianotasi
  sebagai `*const u8` untuk interop.
- `unsafe {}` / `unsafe fn`, gating dereference pointer, `&mut x`, dan cast
  eksplisit `as`.
- Enum, tagged union, generics, closure, modul/impor, dan `defer`.
- Bounds checking indexing (indeks di luar batas saat ini undefined
  behavior), layout struct dengan padding natural, serta copy-by-value
  aggregate (variabel aggregate disimpan sebagai penunjuk di frame; assignment
  menyalin penunjuk/alias).
- Type checker penuh untuk semua konversi/kompatibilitas tipe. Anotasi tipe
  dipakai untuk codegen dan penegakan mutability; sebagian pemeriksaan tipe
  masih longgar.
- Keyword lama masih diterima sebagai alias transisi oleh lexer/parser
  (`fungsi`, `variabel`, `tetap`, `jika`, `selainnya`, `selama`, `untuk`,
  `kembali`, `hentikan`, `lanjut`, `benar`, `salah`, `kosong`, `dan`, `atau`,
  `tidak`, `var`) dan bentuk array `[N]T`; semuanya bukan sintaks kanonik
  dan tidak dipakai di repo.

---

## 2. Tipe

| Tipe | Representasi | Keterangan |
|------|--------------|------------|
| `i64` | 64-bit two's complement | Bilangan bulat utama |
| `u8` | 8-bit unsigned | Byte, karakter ASCII/UTF-8 |
| `bool` | 1 byte (0/1) | Logika; bukan integer |
| `usize` | 8 byte (alias `i64`) | Panjang/indeks; alias diimplementasikan pada x86-64 |
| `isize` | 8 byte (alias `i64`) | Offset/diff; alias diimplementasikan pada x86-64 |
| `*mut T` | alamat 64-bit | Pointer mentah mutable |
| `*const T` | alamat 64-bit | Pointer mentah; penulisan melalui pointer ditolak |
| `[T; N]` | `N` elemen berurutan | `N` harus literal bilangan bulat positif pada parser saat ini |
| `struct` | field berurutan | Setiap field menempati slot 8 byte (`offset = 8 * indeks`) |
| `void` | tidak ada nilai | Return type fungsi tanpa hasil |

Tidak ada floating-point, `i8/i16/i32/u16/u32/u64`, `char`, enum, atau slice
sebagai tipe bahasa pada 0.8.0. Operasi `/` dan `%` bertanda memakai
pembagian bulat x86-64 (`idiv`, truncating ke arah nol). `bool` dan integer
tidak memiliki konversi implisit.

---

## 3. Deklarasi dan sintaks

```svara
struct Titik {
    x: i64
    y: i64
}

fn jarak_kuadrat(a: *const Titik, b: *const Titik) -> i64 {
    let dx: i64 = a.x - b.x
    let dy: i64 = a.y - b.y
    return dx * dx + dy * dy
}

fn main() -> i64 {
    let mut asal: Titik = Titik { x: 0, y: 0 }
    let mut tujuan: Titik = Titik { x: 3, y: 4 }
    let p: *const Titik = &asal
    let q: *const Titik = &tujuan
    cetak(jarak_kuadrat(p, q))
    return 0
}
```

Aturan yang berlaku:

- Entry point adalah `fn main() -> i64` (nama lama `utama` masih dikenali
  sebagai alias transisi). Fungsi tanpa anotasi `-> T` bertipe `void`.
- Parameter wajib punya anotasi tipe. Nama fungsi unik dalam satu unit
  kompilasi; overloading tidak ada.
- Pernyataan dipisah baris baru atau `;`; header `for` selalu memakai `;`.
- Binding:
  - `let mut x: T = nilai` — binding mutable.
  - `let x: T = nilai` — binding immutable; assignment ke `x`, `x.bidang`,
    `a[i]`, atau `*p` melalui binding immutable ditolak dengan galat 95.
  - `const N: T = nilai` — saat ini juga binding immutable (bukan evaluasi
    compile-time penuh).
- Variabel lokal tanpa anotasi tipe mengikuti tipe ekspresi/inisialisasinya;
  parameter dan tipe return tetap eksplisit.
- Tidak ada shadowing/scope global atau modul; satu berkas = satu unit.

### Literal

```svara
let teks: *const u8 = "halo\n"
let huruf: i64 = 'a'
let alamat: i64 = 0x400000
let biner: i64 = 0b1010
let juta: i64 = 1_000_000
```

- Teks adalah urutan byte di data section dengan terminator `0` setelah
  byte terakhir. Escape yang didukung: `\n`, `\t`, `\r`, `\0`, `\"`, `\\`,
  `\'`, dan `\xHH`. Newline mentah di dalam literal teks ditolak. Saat ini
  literal teks bertipe pointer byte, bukan tipe `str` terpisah.
- Karakter adalah satu karakter ASCII dan bernilai `i64` kode karakternya.
  `'ab'` dan `''` ditolak.
- Angka: desimal, heks `0x`/`0X`, biner `0b`/`0B`, dengan `_` sebagai
  pemisah digit. Bentuk cacat seperti `0b102` atau `123abc` ditolak lekser.

### Array tetap

```svara
let mut a: [i64; 3] = [1, 2, 3]
let mut nol: [u8; 4] = [0, 0, 0, 0]
```

- Literal array hanya diterima bila konteksnya bertipe array (`let` beranotasi,
  parameter, atau nilai return bertipe array); jumlah elemen harus sama persis.
- Deklarasi `let mut a: [T; N]` tanpa inisialisasi mengisi array dengan nol.
- Indeks `a[i]`/`p[i]` diterima untuk baca dan tulis. **Belum ada bounds
  checking**; indeks di luar batas adalah undefined behavior.
- Array lokal disimpan sebagai penunjuk ke data di frame; menyalin variabel
  array menyalin penunjuknya (alias), bukan elemennya.

### Struct

```svara
struct Kotak {
    isi: i64
    kecil: u8
}

let mut k: Kotak = Kotak { isi: 42, kecil: 7 }
k.isi += 1
```

- Semua field wajib hadir tepat satu kali; urutan penulisan bebas. Field
  hilang, ganda, atau tidak dikenal adalah galat kompilasi.
- Layout implementasi saat ini: field ke-`i` berada di offset `8 * i`, total
  ukuran data `8 * jumlah_field`; padding natural belum diterapkan.
- Variabel struct lokal disimpan sebagai penunjuk ke data struct di frame;
  assignment menyalin penunjuk (alias), bukan isi struct.
- Akses field melalui penunjuk (`p.x`) melakukan auto-deref. Alamat field
  dapat diambil dengan `&p.x` / `&s.x`.

---

## 4. Operator

| Kategori | Operator | Tipe |
|----------|----------|------|
| Aritmetika | `+ - * / %` | `i64`/alias integer |
| Bitwise | `& \| ^ << >> ~` | `i64` |
| Perbandingan | `== != < <= > >=` | `i64`, `u8`, `bool`, pointer |
| Logika short-circuit | `and`/`&&`, `or`/`\|\|`, `not`/`!` | `bool` |
| Alamat/deref | `&x`, `*p` | pointer |
| Penugasan | `=`, `+=`, `-=`, `*=`, `/=`, `%=` | sesuai tipe |

Prioritas dari terendah ke tertinggi:

```text
or   ||
and  &&
|
^
&
== != < <= > >=
<< >>
+ -
* / %
unary: - ~ ! not & *
```

- `and`/`&&` dan `or`/`||` wajib short-circuit: operan kanan tidak
  dievaluasi bila hasil sudah ditentukan.
- `&x` mengambil alamat lokasi (`x`, `s.field`, `a[i]`, atau aggregate).
- `*p` membaca/menulis nilai yang ditunjuk. Menulis melalui pointer bertipe
  `*const T` ditolak saat kompilasi (galat 95).
- Penugasan majemuk `+=`, `-=`, `*=`, `/=`, `%=` membaca nilai lama,
  menerapkan operator, lalu menyimpan hasil. Pada pointer, `+=`/`-=`
  diskalakan menurut ukuran elemen.
- Pointer `+`/`-` bilangan dan `p - q` (jarak elemen) didukung; `&` bitwise
  tetap tersedia untuk integer.

---

## 5. Kontrol alur

```svara
if kondisi {
    // ...
} else if kondisi_lain {
    // ...
} else {
    // ...
}

while i < 10 {
    i += 1
}

for let mut j: i64 = 0; j < 3; j += 1 {
    if j == 1 { continue }
    if j == 2 { break }
}
```

- Kondisi harus bernilai `bool`; Svara tidak memakai truthiness implisit.
- `for init; kondisi; langkah { ... }` adalah for gaya-C: `init` satu
  pernyataan (boleh deklarasi `let mut`), `kondisi` opsional, `langkah` satu
  pernyataan opsional. Variabel `init` terkurung dalam perulangan.
- `break`/`continue` hanya valid di dalam perulangan. `continue` pada `for`
  melompat ke langkah; pada `while` kembali ke kondisi.
- `return` menghentikan fungsi; tanpa ekspresi hanya untuk fungsi `void`.
- Tidak ada `defer`, `switch`/`match`, atau `unsafe`.

---

## 6. Memori dan pointer

- Frame lokal berukuran 4096 byte dengan maksimal 512 slot 8 byte. Data
  aggregate lokal ditempatkan di frame; data besar dialokasikan manual lewat
  `mmap`/`petakan` (helper Svara) atau builtin `mmap`.
- `let mut p: *mut i64 = &x` menyimpan alamat variabel `x`. Untuk aggregate,
  `&t` menghasilkan alamat data aggregate.
- Pointer null direpresentasikan dengan `ke_penunjuk(0)` (atau `0` hasil
  konversi). Dereference null dan pointer dangling adalah undefined behavior.
- Tidak ada ownership/borrow checker, GC, atau validasi lifetime. Semua
  tanggung jawab validitas pointer ada pada programmer.
- `*mut T` dapat dipakai menulis; `*const T` tidak dapat ditulis melalui
  pointer tersebut. Cast `*const` ke `*mut` belum tersedia sebagai operasi
  eksplisit; konversi pointer-integer/pointer-pointer bebas belum ada.
- Akses field dan indeks melalui pointer memakai auto-deref (`p.x`, `p[i]`);
  aritmetika pointer diskalakan dengan ukuran elemen (`sizeof(T)`), bukan
  byte mentah.

---

## 7. Builtin dan syscall

Linux x86-64 menjadi satu-satunya target. Syscall Linux dipanggil langsung;
tidak ada libc, interpreter, atau runtime bersama pada biner hasil.

| Builtin | Tanda tangan | Keterangan |
|---------|--------------|------------|
| `syscall` | `(nomor: i64, a1..a6: i64) -> i64` | syscall mentah Linux x86-64 |
| `baca` | `(fd: i64, buf: *u8, panjang: i64) -> i64` | `read` |
| `tulis` | `(fd: i64, buf: *u8, panjang: i64) -> i64` | `write` |
| `buka` | `(jalur: *u8, flags: i64, mode: i64) -> i64` | `open`; `< 0` bila gagal |
| `tutup` | `(fd: i64) -> i64` | `close` |
| `keluar` | `(kode: i64) -> void` | `exit`, tidak kembali |
| `mmap` | `(ukuran: i64) -> *u8` | `mmap` anonim privat `PROT_READ\|PROT_WRITE` |
| `cetak` | `(nilai) -> void` | teks `*u8` ditulis apa adanya; bilangan/bool desimal + `\n` |
| `ke_penunjuk` | `(nilai: i64) -> *u8` | konversi integer ke pointer |
| `ke_bilangan` | `(p: *u8) -> i64` | konversi pointer ke integer |
| `jumlah_argumen` | `() -> i64` | jumlah argumen proses |
| `argumen_mentah` | `(n: i64) -> *u8` | argumen proses ke-`n` (terminasi NUL) |

Pustaka inti tingkat tinggi (arena, string builder, map deterministik) masih
berupa fungsi di dalam `compiler_native/utama.svr` dan `alat/jalankan.svr`,
belum menjadi modul bahasa terpisah.

---

## 8. ABI dan entry point

- ABI internal mengikuti System V AMD64 untuk argumen register (`rdi`, `rsi`,
  `rdx`, `rcx`, `r8`, `r9`) dan return di `rax`; stack 16-byte aligned
  sebelum `call`.
- Entry point biner hasil adalah `_start`, yang memanggil `main()` lalu
  `exit` dengan kode return.
- Aggregate (struct/array) saat ini direpresentasikan sebagai penunjuk;
  passing/return struct/array belum memakai hidden sret/copy-by-value penuh.
- Biner hasil adalah ELF64 statis x86-64 tanpa interpreter dinamis, libc,
  atau `.rs`/Cargo.

---

## 9. Determinisme

Aturan wajib:

1. Tidak ada timestamp di header ELF.
2. Tidak ada path absolut di simbol/debug info.
3. Urutan simbol, relokasi, dan section stabil.
4. Tidak ada alamat acak/ASLR yang ikut tertulis ke biner.
5. Build ID dihapus atau dihitung deterministik.
6. Bootstrap diverifikasi dengan `sha256(gen2) == sha256(gen3)`.

Nilai yang dicapai pada 0.8.0:

```text
sha256(seed/svarac) = e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b
sha256(gen2)        = e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b
sha256(gen3)        = e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b
```

---

## 10. Diagnostik dan status implementasi

| Fitur | Status |
|-------|--------|
| Lexer/parser sintaks baru | Selesai: `fn`, `let`/`let mut`/`const`, `if/else`, `while`, `for`, `*mut/*const`, `[T; N]`, `usize/isize`, komentar `//` & `/* */` |
| Binding immutable | Selesai: assignment ke binding `let`/`const`, field, index, dan tulis via `*const` ditolak (galat 95, keluar 13) |
| Operator logika | Selesai: `and/or/not` dan `&&/||/!` short-circuit |
| Pointer/struct/array | Selesai untuk subset Core: `&`, `*`, field, indeks, pointer arithmetic, literal struct/array |
| Builtin syscall/berkas | Selesai: `syscall`, `baca`, `tulis`, `buka`, `tutup`, `keluar`, `mmap`, `cetak`, argumen |
| Literal | Selesai: teks NUL-terminated, karakter ASCII, angka desimal/hex/biner/underscore |
| `usize`/`isize` | Selesai sebagai alias `i64` 8-byte |
| Layout struct natural | Belum: field 8-byte slot |
| Copy-by-value aggregate | Belum: penunjuk/alias |
| Slice/str, `unsafe`, enum, bounds check, cast `as`, `defer` | Belum (proposal RFC) |
| Type checker penuh | Belum: inferensi/pengecekan terbatas di codegen |
| Bootstrap `seed -> gen2 -> gen3` | Selesai; seed 0.8.0 dirotasi (lihat `bootstrap.md`) |
| Corpus native | Selesai: 21 positif + 4 negatif di `tests/native/` pada gen2 dan gen3 |
| Emitter ELF64 statis | Selesai: internal, deterministik, tanpa assembler/linker eksternal |
