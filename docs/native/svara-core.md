# Spesifikasi Svara Core 0.10 (Subset yang Diimplementasikan)

Dokumen ini adalah kontrak untuk subset bahasa yang **benar-benar
diimplementasikan** oleh kompilator self-hosted di `compiler_native/`
(`utama.svr` beserta modul di `compiler_native/modul/`) pada HEAD
(`svarac 0.10.0`). Desain yang lebih luas tetap berstatus proposal
di [../rfc/README.md](../rfc/README.md); fitur proposal yang belum masuk daftar
di sini tidak boleh dianggap tersedia. Kriteria menuju 1.0.0 ada di
[../roadmap-1.0.md](../roadmap-1.0.md).

Tujuan desain:

1. Cukup kecil untuk diimplementasikan ulang di Svara sendiri.
2. Cukup lengkap untuk menulis lexer, parser, type checker terbatas, code
   generator, dan penulis ELF64 kompilator.
3. Tanpa garbage collector dan tanpa dependensi runtime.
4. Deterministik: input sama menghasilkan biner yang sama.

---

## 1. Batas implementasi 0.10.0

Sudah tersedia di kompilator self-hosted:

- Sintaks internasional: `fn`, `struct`, `enum`, `let`, `let mut`, `const`,
  `if`, `else`, `while`, `for`, `return`, `break`, `continue`, `true`,
  `false`, `void`, `and`, `or`, `not`, `usize`, `isize`, cast `as`, dan
  `unsafe`.
- Tipe `i64`, `u8`, `bool`, `usize`, `isize`, `*mut T`, `*const T`,
  `[T; N]`, `struct`, enum C-like tanpa payload, dan `void`.
- `const` global compile-time: ekspresi konstan dievaluasi saat kompilasi
  (literal, identitas `const` lain, varian `enum`, aritmetika, dan cast
  skalar) dan nilainya dipakai inline.
- Enum C-like tanpa payload, diakses `Nama.Varian`, bertipe enum `Nama` (melebar implisit ke `i64` dalam konteks numerik).
- Cast eksplisit `expr as Tipe` untuk skalar; cast pointer↔integer dan
  antar-pointer berbeda memerlukan konteks `unsafe`.
- `&x` menghasilkan `*const T`; `&mut x` menghasilkan `*mut T`.
- `unsafe { ... }` dan `unsafe fn`: pemanggilan fungsi `unsafe fn` serta
  cast pointer yang disebutkan di atas wajib berada dalam konteks `unsafe`;
  badan `unsafe fn` adalah konteks unsafe penuh.
- Pemeriksaan tipe saat kompilasi: initializer `let`, penugasan (termasuk
  penugasan majemuk), argumen (fungsi pengguna dan builtin), `return`,
  kondisi (harus `bool`), elemen dan jumlah elemen array literal, literal
  struct, operator aritmetika/bitwise/perbandingan/logika, serta ekspresi
  yang berdiri sebagai pernyataan. Deklarasi duplikat lintas
  fungsi/`const`/struct/enum dan parameter ganda ditolak (galat 118).
- Pengetatan kompatibilitas tipe: pelebaran aman `u8`→`i64` dan enum→`i64`
  diizinkan; penyempitan implisit `i64`→`u8`, `i64`→enum, dan campuran dua
  enum berbeda ditolak (galat 96/113). Penyempitan wajib memakai cast `as`.
  Literal untuk konteks `u8` harus dalam rentang 0..255; literal untuk
  konteks enum harus cocok dengan salah satu nilai varian yang terdaftar.
- Pembagian atau modulo dengan nol konstan (termasuk `/=`, `%=`) ditolak
  saat kompilasi dengan galat 122.
- Diagnostik kaya: `GAGAL: <pesan> (galat N)`, posisi `--> berkas:baris:kolom`
  per berkas masukan, potongan baris sumber dengan caret `^`, baris
  `= diharapkan: ...` dan `= didapat: ...` (tipe) untuk galat tipe dan
  operator, serta `= petunjuk: ...` untuk kode umum. Galat lexer (kode
  keluar 10), parser (11), `main` hilang (12), dan codegen (13) memakai
  format yang sama bila posisi tersedia.
- Driver multi-berkas: `svarac <masuk.svr>... -o <keluar>` membaca satu
  atau lebih berkas (masing-masing maksimal 1 MiB), menggabungkan isinya
  dengan newline menjadi **satu unit kompilasi**, dan tetap menghasilkan satu
  biner ELF64 statis. Semua berkas berbagi ruang nama deklarasi; deklarasi
  ganda lintas berkas ditolak (galat 118), dan posisi galat dipetakan kembali
  ke berkas serta baris/kolom asal. Ini **bukan** sistem modul/impor bahasa:
  tidak ada `import`, namespace terpisah, atau kompilasi terpisah per berkas.
- Sumber kompilator dipecah menjadi berkas modular di
  `compiler_native/modul/` (inti, lekser, parser, tipe, emitor, kode, ELF,
  diagnostik) dan `compiler_native/utama.svr` (CLI/driver). Pemecahan ini
  adalah organisasi sumber yang dikompilasi bersama oleh driver multi-berkas,
  bukan fitur modul untuk program pengguna.
- Bounds check indeks array tetap `[T; N]` (termasuk indeks negatif):
  indeks di luar rentang menghentikan program dengan kode keluar 134.
- Layout struct natural dengan padding per penyelarasan field (lihat §2).
- `let mut` (binding mutable), `let` (binding immutable); `let` tanpa
  initializer menghasilkan nol untuk skalar dan aggregate yang jelas
  tipenya.
- Komentar `//` dan `/* ... */` (blok tidak bersarang).
- Operator logika `and`/`or`/`not` serta `&&`/`||`/`!` dengan short-circuit.
- Pointer mentah `*mut T`/`*const T`, `*p`, akses bidang `p.x` (auto-deref),
  indeks `p[i]`, dan aritmetika pointer yang diskalakan ukuran elemen.
- Array tetap `[T; N]`, literal array, literal struct, dan perulangan
  C-style `for init; kondisi; langkah`.
- Builtin `cetak`, `baca`, `tulis`, `buka`, `tutup`, `keluar`, `mmap`,
  `syscall`, `ke_penunjuk`, `ke_bilangan`, `jumlah_argumen`,
  `argumen_mentah`, dan stdlib minimal `salin_memori`, `isi_memori`,
  `panjang_teks`, `teks_sama`, `tulis_semua`, `baca_semua` — semuanya
  divalidasi aritas dan tipe argumennya saat kompilasi.

Belum diimplementasikan (tetap proposal/tunda, jangan diklaim tersedia):

- Slice/fat pointer `[]T`, `[]mut T`, dan `str`; literal string saat ini
  bertipe pointer byte (`*const u8` untuk interop).
- Tagged union/enum berpayload, generics, closure, modul/impor, dan `defer`.
- Copy-by-value aggregate penuh/sret: variabel struct/array lokal tetap
  berupa penunjuk ke data di frame; argumen aggregate diteruskan sebagai
  penunjuk itu. Assignment menyalin penunjuk (alias), bukan isi aggregate.
- Gating `unsafe` untuk dereference/indeks/field pointer biasa: pada 0.10.0
  konteks `unsafe` hanya diwajibkan untuk cast pointer dan pemanggilan
  `unsafe fn` (lihat §6). Dereference/indeks/field pointer dan konversi
  implisit `*void` masih belum digating dan tetap menjadi batas keamanan
  yang diketahui.
- Type checker umum penuh (inferensi dan kompatibilitas menyeluruh), optimizer,
  float/floating-point, dan target ARM64.
- Modul/impor bahasa: dukungan multi-berkas driver bukan modul bahasa.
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
| `[T; N]` | `N` elemen berurutan | Panjang dari literal bilangan atau ekspresi konstan positif |
| `struct` | field dengan padding | Offset field mengikuti penyelarasan alami (lihat bawah) |
| `enum` (C-like) | 64-bit | Varian berharga bilangan; tipe nominal, melebar implisit ke `i64`; tanpa payload |
| `void` | tidak ada nilai | Return type fungsi tanpa hasil |

Tidak ada floating-point, `i8/i16/i32/u16/u32/u64`, `char`, atau slice
sebagai tipe bahasa pada 0.10.0. Operasi `/` dan `%` bertanda memakai
pembagian bulat x86-64 (`idiv`, truncating ke arah nol). `bool` dan integer
tidak memiliki konversi implisit; gunakan cast `as` yang eksplisit
(misalnya `300 as u8 == 44`, `0 as bool == false`).

Kompatibilitas implisit yang diizinkan hanya pelebaran aman `u8`→`i64`,
enum→`i64`, dan `*mut T`→`*const T` untuk `T` yang sama. Penyempitan
`i64`→`u8`, `i64`→enum, enum→enum berbeda, dan pointer ke tipe elemen
berbeda wajib memakai cast eksplisit (cast pointer yang berbahaya juga wajib
`unsafe`).

Penyelarasan dan layout struct:

- Penyelarasan `u8`/`bool` adalah 1; `i64`/`usize`/`isize`/enum/pointer
  adalah 8; struct mewarisi maksimum penyelarasan field-nya; array
  mewarisi penyelarasan elemen.
- Offset field diletakkan pada kelipatan penyelarasan fieldnya (dengan
  padding antarfield bila perlu), dan ukuran struct dibulatkan ke atas ke
  kelipatan penyelarasan struct. Contoh:
  `struct Campur { a: u8 b: i64 c: u8 }` beroffset `a=0, b=8, c=16` dan
  ukuran data 24.
- Ukuran data aggregate minimal 8 byte agar semua slot lokal tetap dapat
  disimpan sebagai nilai 64-bit penunjuk.

---

## 3. Deklarasi dan sintaks

```svara
enum Warna { Merah, Hijau = 5, Biru }
const AWAL: i64 = 40
const TUJUAN: i64 = AWAL + Warna.Biru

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
- `unsafe fn nama(...)` mendeklarasikan fungsi tidak aman; pemanggilannya
  wajib di dalam konteks `unsafe` (blok `unsafe {}` atau badan `unsafe fn`).
- Parameter wajib punya anotasi tipe; nama parameter dalam satu fungsi
  harus unik. Nama fungsi, `const`, struct, dan enum berada dalam satu
  ruang nama deklarasi: duplikat lintas jenis pun ditolak (galat 118).
  Overloading tidak ada.
- Pernyataan dipisah baris baru atau `;`; header `for` selalu memakai `;`.
- Binding:
  - `let mut x: T = nilai` — binding mutable.
  - `let x: T = nilai` — binding immutable; assignment ke `x`, `x.bidang`,
    `a[i]`, atau `*p` melalui binding immutable ditolak dengan galat 95.
  - `let mut x: T` tanpa initializer menghasilkan nol (skalar maupun
    aggregate bertipe). `let x` tanpa initializer dan tanpa anotasi tipe
    ditolak (galat 112).
  - `const N: T = ekspresi-konstan` di level atas: dievaluasi saat
    kompilasi. Ekspresi konstan yang tidak valid ditolak (galat 101),
    pembagian dengan nol konstanta ditolak (galat 102), dan cast konstan ke
    pointer ditolak (galat 103). `const` lokal tetap binding immutable.
- Variabel lokal tanpa anotasi tipe mengikuti tipe ekspresi/inisialisasinya;
  parameter dan tipe return tetap eksplisit.
- Tidak ada shadowing/scope global atau modul/impor bahasa. Satu berkas
  atau beberapa berkas yang diberikan ke driver digabung menjadi satu unit
  kompilasi; semua deklarasi berbagi satu ruang nama.
- Tipe yang dirujuk sebelum deklarasi (referensi maju struct/enum)
  didukung; tipe rekursif tak berhingga dan tipe yang tidak pernah
  dideklarasikan ditolak (galat 108/109).
- Enum: `enum Nama { A, B = 5, C }` — varian tanpa nilai eksplisit
  melanjutkan nilai sebelumnya + 1 (pertama = 0). Varian diakses
  `Nama.Varian` dan bertipe enum `Nama`; enum dapat melebar implisit ke
  `i64`, tetapi dua tipe enum berbeda tidak dapat dicampur tanpa cast.
  Literal bilangan hanya diterima untuk konteks enum bila nilainya sama
  dengan salah satu varian terdaftar.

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
  literal teks bertipe pointer byte (`*const u8` dari `tipe_ekspresi`),
  bukan tipe `str` terpisah.
- Karakter adalah satu karakter ASCII dan bernilai `i64` kode karakternya.
  `'ab'` dan `''` ditolak.
- Angka: desimal, heks `0x`/`0X`, biner `0b`/`0B`, dengan `_` sebagai
  pemisah digit. Bentuk cacat seperti `0b102` atau `123abc` ditolak lekser.
- Literal bilangan pada konteks `u8` diperiksa berada di rentang 0..255;
  nilai seperti `let x: u8 = 300` ditolak (galat 96). Literal pada konteks
  enum harus cocok dengan salah satu nilai varian.

### Array tetap

```svara
let mut a: [i64; 3] = [1, 2, 3]
let mut nol: [u8; 4] = [0, 0, 0, 0]
```

- Literal array hanya diterima bila konteksnya bertipe array (`let` beranotasi,
  parameter, atau nilai return bertipe array); jumlah elemen harus sama persis.
  Semua elemen literal diperiksa kompatibel tipenya (galat 113 bila tercampur).
- Deklarasi `let mut a: [T; N]` tanpa inisialisasi mengisi array dengan nol.
- Indeks `a[i]` pada array tetap **diperiksa saat runtime**: `i` dibandingkan
  (unsigned) dengan `N`; bila di luar rentang — termasuk negatif — program
  berhenti dengan kode keluar 134. Indeks penunjuk `p[i]` tidak diperiksa.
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
- Layout: padding natural per penyelarasan field (§2); ukuran data struct
  dipakai konsisten untuk literal, array-of-struct, dan slot lokal.
- Variabel struct lokal disimpan sebagai penunjuk ke data struct di frame;
  assignment menyalin penunjuk (alias), bukan isi struct.
- Akses field melalui penunjuk (`p.x`) melakukan auto-deref. Alamat field
  dapat diambil dengan `&p.x`, `&s.x`, `&mut p.x`, atau `&mut s.x`.

---

## 4. Operator

| Kategori | Operator | Tipe |
|----------|----------|------|
| Aritmetika | `+ - * / %` | `i64`/alias integer, enum numerik |
| Bitwise | `& \| ^ << >> ~` | `i64` |
| Perbandingan | `== != < <= > >=` | `i64`, `u8`, `bool`, pointer |
| Logika short-circuit | `and`/`&&`, `or`/`\|\|`, `not`/`!` | `bool` |
| Alamat/deref | `&x`, `&mut x`, `*p` | pointer |
| Cast | `expr as Tipe` | lihat §6 |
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
unary: - ~ ! not & &mut *
cast: expr as Tipe
```

- `and`/`&&` dan `or`/`||` wajib short-circuit: operan kanan tidak
  dievaluasi bila hasil sudah ditentukan; kedua operan dan `not`/`!` wajib
  bertipe `bool` (galat 113 bila bukan).
- `-`/`~` unary hanya untuk bilangan; hasilnya `i64` kecuali input sudah
  `i64`. `+`, `-`, `*`, `/`, `%`, bitwise, dan perbandingan memeriksa
  kecocokan tipe operan (galat 113). Perbandingan pointer hanya boleh antara
  pointer dengan tipe elemen sama (kecuali wildcard `*void`).
- Pembagian dan modulo dengan nol konstan ditolak saat kompilasi (galat
  122); ini berlaku untuk `/`, `%`, `/=`, dan `%=`.
- `&x` mengambil alamat lokasi (`x`, `s.field`, `a[i]`, atau aggregate) dan
  menghasilkan `*const T`; `&mut x` menghasilkan `*mut T`.
- `*p` membaca/menulis nilai yang ditunjuk. Menulis melalui pointer bertipe
  `*const T` ditolak saat kompilasi (galat 95).
- Penugasan majemuk `+=`, `-=`, `*=`, `/=`, `%=` membaca nilai lama,
  menerapkan operator, lalu menyimpan hasil; nilai kanan tetap harus
  kompatibel dengan tipe target (misalnya `x: u8` dengan `x += y` dimana
  `y: i64` ditolak, sedangkan `x += 2` dengan literal 2 dalam rentang
  diterima). Pada pointer, `+=`/`-=` diskalakan menurut ukuran elemen.
- Pointer `+`/`-` bilangan dan `p - q` (jarak elemen) didukung; `&` bitwise
  tetap tersedia untuk integer.
- Cast `as` berlaku pada operand di sebelah kirinya: `300 as u8`,
  `p as i64` (dalam `unsafe`), `(&mut c.b) as *const u8` (dalam `unsafe`).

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

- Kondisi `if`/`while`/`for` harus bertipe `bool`; kondisi non-bool ditolak
  (galat 98). Svara tidak memakai truthiness implisit.
- `for init; kondisi; langkah { ... }` adalah for gaya-C: `init` satu
  pernyataan (boleh deklarasi `let mut`), `kondisi` opsional, `langkah` satu
  pernyataan opsional. Variabel `init` terkurung dalam perulangan.
- `break`/`continue` hanya valid di dalam perulangan. `continue` pada `for`
  melompat ke langkah; pada `while` kembali ke kondisi.
- `return expr` diperiksa terhadap tipe hasil fungsi (galat 111 bila tidak
  cocok); `return` tanpa ekspresi hanya untuk fungsi `void`.
- Tidak ada `defer` atau `switch`/`match`. Blok `unsafe { ... }` adalah
  blok pernyataan biasa yang menandai konteks unsafe untuk isinya.

---

## 6. Memori, pointer, cast, dan `unsafe`

- Frame lokal berukuran 4096 byte dengan maksimal 512 slot 8 byte. Data
  aggregate lokal ditempatkan di frame; data besar dialokasikan manual lewat
  `mmap`/helper Svara atau builtin `mmap`.
- `let mut p: *mut i64 = &mut x` menyimpan alamat variabel `x`;
  `let p: *const i64 = &x` juga menyimpan alamat yang sama tetapi bertipe
  const. Untuk aggregate, `&t` menghasilkan alamat data aggregate.
- Cast `as`:
  - Antara tipe skalar (`i64`, `u8`, `bool`, enum) selalu boleh; ia
    men-truncation/normalisasi sesuai tujuan (`300 as u8 == 44`,
    `0 as bool == false`, `true as i64 == 1`). Cast dari/ke aggregate,
    `void`, atau array ditolak (galat 97).
  - Cast pointer→pointer dengan tipe sama, atau hanya perbedaan
    mutabilitas `*mut`→`*const`, boleh tanpa `unsafe`. Cast pointer↔integer
    dan antar-pointer berbeda wajib di dalam `unsafe`.
  - Di konteks konstan, cast ke/dari pointer ditolak (galat 103).
- `unsafe` pada 0.10.0 membatasi tepat: (a) cast pointer↔integer dan
  antar-pointer berbeda, (b) pemanggilan `unsafe fn`. Dereference pointer,
  indeks pointer, akses field melalui pointer, dan konversi implisit `*void`
  **tidak** digating `unsafe` pada versi ini — celah keamanan yang diketahui
  dan disengaja untuk sementara agar sumber kompilator tetap kompilabel;
  jangan mengandalkan `unsafe` sebagai batas keamanan penuh sebelum butir
  roadmap 1.0 terkait selesai.
- Pointer null direpresentasikan dengan `ke_penunjuk(0)` (atau `0` hasil
  konversi). Dereference null dan pointer dangling adalah undefined behavior.
- Tidak ada ownership/borrow checker, GC, atau validasi lifetime. Semua
  tanggung jawab validitas pointer ada pada programmer.
- Akses field dan indeks melalui pointer memakai auto-deref (`p.x`, `p[i]`);
  aritmetika pointer diskalakan dengan ukuran elemen (`sizeof(T)`), bukan
  byte mentah.

---

## 7. Builtin dan syscall

Linux x86-64 menjadi satu-satunya target. Syscall Linux dipanggil langsung;
tidak ada libc, interpreter, atau runtime bersama pada biner hasil.
Semua builtin divalidasi aritas dan tipe argumennya saat kompilasi di
`tipe_ekspresi` maupun codegen; galat argumen menyertakan posisi argumen yang
salah serta tipe `diharapkan`/`didapat` (kode 96/77/81–88/110).

| Builtin | Tanda tangan | Keterangan |
|---------|--------------|------------|
| `syscall` | `(nomor: i64, a1..a6: i64) -> i64` | syscall mentah Linux x86-64 (7 argumen persis) |
| `baca` | `(fd: i64, buf: *u8, panjang: i64) -> i64` | `read` satu kali |
| `tulis` | `(fd: i64, buf: *u8, panjang: i64) -> i64` | `write` satu kali |
| `buka` | `(jalur: *u8, flags: i64, mode: i64) -> i64` | `open`; `< 0` bila gagal |
| `tutup` | `(fd: i64) -> i64` | `close` |
| `keluar` | `(kode: i64) -> void` | `exit`, tidak kembali |
| `mmap` | `(ukuran: i64) -> *u8` | `mmap` anonim privat `PROT_READ\|PROT_WRITE` |
| `cetak` | `(nilai) -> void` | teks `*u8` ditulis apa adanya; bilangan/bool desimal + `\n` |
| `ke_penunjuk` | `(nilai: i64) -> *u8` | konversi integer ke pointer |
| `ke_bilangan` | `(p: *u8) -> i64` | konversi pointer ke integer |
| `jumlah_argumen` | `() -> i64` | jumlah argumen proses |
| `argumen_mentah` | `(n: i64) -> *u8` | argumen proses ke-`n` (terminasi NUL) |
| `salin_memori` | `(dst: *u8, src: *u8, n: i64) -> void` | salin `n` byte (maju) |
| `isi_memori` | `(dst: *u8, byte: i64, n: i64) -> void` | isi `n` byte dengan nilai byte |
| `panjang_teks` | `(teks: *u8) -> i64` | panjang sampai NUL pertama |
| `teks_sama` | `(a: *u8, b: *u8) -> bool` | kesamaan teks NUL-terminated |
| `tulis_semua` | `(fd: i64, buf: *u8, n: i64) -> i64` | `write` berulang sampai habis; `-1` bila gagal, selainnya `n` |
| `baca_semua` | `(fd: i64, buf: *u8, n: i64) -> i64` | `read` berulang sampai `n` byte/EOF; `-1` bila gagal, selainnya byte terbaca |

Argumen `*u8` pada builtin di atas menerima `*const u8` maupun `*mut u8`
(termasuk elemen `u8`); argumen bilangan menerima `i64`/`u8`/enum.
Pustaka inti tingkat tinggi lain (arena, string builder, map deterministik)
masih berupa fungsi di dalam modul kompilator (`compiler_native/modul/`) dan
`alat/jalankan.svr`, bukan modul bahasa terpisah — modul/impor bahasa belum
ada.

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

Nilai yang dicapai pada 0.10.0:

```text
sha256(seed/svarac) = 9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815  (seed 0.10.0, hasil rotasi dari gen2)
sha256(gen2)        = 9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815  (svarac 0.10.0)
sha256(gen3)        = 9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815  (svarac 0.10.0)
```

Seed 0.10.0 adalah hasil rotasi eksplisit `gen2` setelah fixpoint dan corpus
terverifikasi; seed 0.9.0 sebelumnya
(`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`) dan
0.8.0 sebelumnya (`e2936647…deb3b`) tetap ada di histori Git. Sumber
kompilator dipecah menjadi beberapa berkas dan dikompilasi bersama oleh
driver multi-berkas; beberapa helper memakai literal teks dan cast `as`
eksplisit, sehingga bootstrap HEAD membutuhkan seed 0.10.0 (bukan seed 0.9.0).
Lihat `bootstrap.md` untuk urutan berkas dan prosedur rotasi.

---

## 10. Diagnostik dan status implementasi

Format diagnostik (stabil mulai 0.10.0, dapat berubah pada rilis pra-1.0):

```text
GAGAL: <pesan> (galat N)
  --> <berkas>:<baris>:<kolom>
  <baris> | <potongan baris sumber>
          | <spasi...>^
  = diharapkan: `<tipe>`        (bila relevan)
  = didapat: `<tipe>`           (bila relevan)
  = petunjuk: <saran>           (untuk kode umum)
```

Kode keluar: 0 sukses, 2 penggunaan CLI salah, 3 berkas tidak bisa dibuka,
4 berkas kosong/terlalu besar (>1 MiB), 10 galat lexer, 11 galat parser,
12 `main` tidak ditemukan, 13 galat codegen/pemeriksaan tipe, dan 134
pelanggaran bounds check array saat runtime. Kode galat codegen (kode keluar
13) yang relevan pada 0.10.0:

| Kode | Makna |
|------|-------|
| 73/74 | Bukan lvalue / bukan operand yang valid untuk operasi itu |
| 76 | Simbol/fungsi tidak dikenal |
| 81–88 | Aritas builtin salah (per builtin) |
| 95 | Penugasan ke binding immutable / bukan lvalue / tulis via `*const` |
| 96 | Tipe tidak cocok (let, penugasan, argumen, builtin, literal `u8`/enum di luar rentang) |
| 97 | Cast tidak sah (dari/ke aggregate, `void`, array) |
| 98 | Kondisi bukan `bool` |
| 99 | Butuh konteks `unsafe` (cast pointer / panggilan `unsafe fn`; deref/indeks/field pointer belum digating) |
| 100–103 | Sintaks/kesalahan `const` global, ekspresi konstan tidak valid, pembagian nol konstan, cast konstan terlarang |
| 105–107 | Kesalahan deklarasi enum/`const` |
| 108 | Tipe belum selesai/tidak berhingga saat layout |
| 109 | Tipe belum dideklarasikan |
| 110 | Jumlah argumen fungsi salah |
| 111 | Tipe `return` tidak cocok dengan hasil fungsi |
| 112 | `let` tanpa tipe dan tanpa initializer yang valid |
| 113 | Operator/tipe operan tidak cocok (termasuk elemen array literal tercampur) |
| 115 | Akses bidang pada nilai enum |
| 118 | Deklarasi atau nama ganda (lintas fungsi/`const`/struct/enum, parameter, lintas berkas) |
| 119–121 | Kesalahan sintaks `enum`/`unsafe` |
| 122 | Pembagian atau modulo dengan nol konstan (termasuk `/=`, `%=`) |

Galat lexer memakai kode keluar 10 dan parser 11; posisi menunjuk ke berkas
asal, baris, dan kolom. Galat tipe/operator/argumen/cast/return menyertakan
`diharapkan` dan `didapat`; kode umum menyertakan `petunjuk`.

| Fitur | Status |
|-------|--------|
| Lexer/parser sintaks inti | Selesai: `fn`, `let`/`let mut`/`const`, `if/else`, `while`, `for`, `*mut/*const`, `[T; N]`, `usize/isize`, `enum`, `as`, `unsafe`, komentar `//` & `/* */` |
| Binding immutable | Selesai: assignment ke binding `let`/`const`, field, index, dan tulis via `*const` ditolak (galat 95) |
| Operator logika | Selesai: `and/or/not` dan `&&/||/!` short-circuit |
| Pointer/struct/array | Selesai untuk subset Core: `&`/`&mut`, `*`, field, indeks, pointer arithmetic, literal struct/array (model penunjuk) |
| Builtin syscall/berkas/stdlib | Selesai: `syscall`, `baca`, `tulis`, `buka`, `tutup`, `keluar`, `mmap`, `cetak`, argumen, `salin_memori`, `isi_memori`, `panjang_teks`, `teks_sama`, `tulis_semua`, `baca_semua`; semua divalidasi |
| Literal | Selesai: teks NUL-terminated, karakter ASCII, angka desimal/hex/biner/underscore |
| `usize`/`isize` | Selesai sebagai alias `i64` 8-byte |
| Enum C-like & `const` compile-time | Selesai (tanpa payload) |
| Cast `as` & `unsafe` terbatas | Selesai: cast skalar bebas; cast pointer/`unsafe fn` digating (deref pointer belum digating) |
| Layout struct natural | Selesai: padding per penyelarasan field |
| Bounds check array | Selesai: indeks array tetap di luar rentang berhenti dengan 134; indeks pointer unchecked |
| Copy-by-value aggregate | Belum: penunjuk/alias (lihat roadmap 1.0) |
| Slice/str, tagged union, generics, closure, modul, `defer`, float | Belum (proposal RFC) |
| Pengetatan tipe & diagnostik | Selesai untuk konteks di §1: pelebaran/narrowing eksplisit, literal `u8`/enum, operator, div/mod nol 122, diagnostik berposisi dengan `diharapkan`/`didapat`/`petunjuk` |
| Driver multi-berkas | Selesai tahap awal: `svarac a.svr b.svr ... -o out` menggabungkan berkas sebagai satu unit; belum ada `import`/modul bahasa |
| Sumber kompilator modular | Selesai: `compiler_native/utama.svr` + 8 modul di `compiler_native/modul/`; semua dikompilasi bersama lewat driver multi-berkas |
| Type checker penuh | Belum: pemeriksaan per-konteks yang diperketat di §1, bukan checker umum penuh |
| Bootstrap `seed -> gen2 -> gen3` | Selesai deterministik; seed 0.10.0 dirotasi dari gen2, semua generasi identik (lihat §9) |
| Corpus native | Selesai: 49 berkas (27 positif + 22 negatif) di `tests/native/` pada gen2 dan gen3, ditambah uji multi-berkas (`tests/multiberkas/`: 2 berkas sukses + 2 berkas duplikat lintas berkas); `examples/` 4 berkas via mode `contoh` |
| Emitter ELF64 statis | Selesai: internal, deterministik, tanpa assembler/linker eksternal |
