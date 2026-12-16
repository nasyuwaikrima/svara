# Spesifikasi Svara Core v0 (Draf)

Svara Core adalah subset statis dari Svara yang ditargetkan untuk backend
natif dan bootstrap kompilator. Dokumen ini adalah **kontrak**, bukan deskripsi
implementasi saat ini. Fitur yang belum diimplementasikan ditandai jelas.

Tujuan desain:

1. Cukup kecil untuk diimplementasikan ulang di Svara sendiri.
2. Cukup lengkap untuk menulis lexer, parser, type checker, dan code generator.
3. Tanpa garbage collector dan tanpa dependensi runtime.
4. Deterministik: input yang sama menghasilkan biner yang sama.

---

## 1. Bukan bagian dari Core v0

Fitur berikut tetap berada di interpreter dan tidak boleh dipakai oleh
`compiler_native/` sampai backend mendukungnya:

- `kamus` dinamis dan `Nilai` bertag
- closure dan fungsi sebagai nilai
- `coba`/`tangkap` berbasis exception
- `pilih`/`kasus` dan ternary `? :`
- `impor` modul dinamis
- `format` dengan refleksi
- koleksi `Rc<RefCell<...>>`

Kompilator self-hosted harus membangun struktur datanya sendiri di atas
pointer dan arena.

---

## 2. Tipe

| Tipe | Representasi | Keterangan |
|------|--------------|------------|
| `i64` | 64-bit two's complement | Bilangan bulat utama |
| `u8` | 8-bit unsigned | Byte, karakter ASCII/UTF-8 |
| `bool` | 1 byte (0/1) | Logika |
| `*T` | alamat 64-bit | Pointer mentah |
| `[N]T` | N elemen berurutan | Array dengan panjang tetap |
| `struct` | layout field berurutan | Tanpa padding implisit pada v0 |
| `kosong` | tidak ada nilai | Return type fungsi tanpa hasil |

Tidak ada angka floating-point di Core v0. Operasi pembagian `i64 / i64`
memakai pembagian bulat dan `%` memakai sisa bagi.

---

## 3. Deklarasi dan sintaks

Sintaks memakai kata kunci Svara yang sudah ada, ditambah anotasi tipe.

```svara
struct Titik {
    x: i64
    y: i64
}

fungsi jarak_kuadrat(a: *Titik, b: *Titik) -> i64 {
    variabel dx: i64 = a.x - b.x
    variabel dy: i64 = a.y - b.y
    kembali dx * dx + dy * dy
}

fungsi utama() -> i64 {
    variabel asal: Titik = Titik { x: 0, y: 0 }
    variabel tujuan: Titik = Titik { x: 3, y: 4 }
    kembali jarak_kuadrat(&asal, &tujuan)
}
```

Aturan v0:

- Setiap deklarasi `variabel`/`tetap` wajib memiliki tipe atau inisialisasi
  yang tipenya dapat disimpulkan.
- Parameter dan return type wajib eksplisit.
- Tidak ada overloading.
- Tidak ada implicit conversion. `i64` dan `u8` harus dikonversi eksplisit.
- Nama fungsi unik dalam satu unit kompilasi.

### Literal

```svara
variabel teks: *u8 = "halo\n"
variabel huruf: i64 = 'a'
variabel alamat: i64 = 0x400000
variabel dua: i64 = 0b10
variabel juta: i64 = 1_000_000
```

- Teks adalah `*u8` terminasi `0` di kolam data biner hasil. Escape yang
  didukung: `\n`, `\t`, `\r`, `\0`, `\"`, `\\`, `\'`, dan `\xHH`. Teks
  tidak boleh memuat newline mentah dan tidak ada penggabungan teks
  dengan `+`; bangun buffer sendiri di arena/`mmap`.
- Karakter adalah satu karakter ASCII (escape sama seperti teks) dan
  bertipe `i64` berisi kodenya. `'ab'` dan `''` ditolak.
- Angka: desimal, heks `0x`/`0X`, biner `0b`/`0B`, dengan `_` sebagai
  pemisah digit yang diabaikan. Bentuk cacat seperti `0b102` atau
  `123abc` ditolak lekser.

### Perulangan `untuk`

```svara
untuk variabel i: i64 = 0; i < 10; i += 1 {
    jika i == 3 { lanjut }
}
```

- `init` adalah satu pernyataan yang diakhiri `;` — boleh `variabel`,
  penugasan, ekspresi, atau kosong. Variabel dari `init` terkurung dalam
  perulangan.
- `kondisi` adalah ekspresi `bool` opsional (kosong = selalu benar);
  `langkah` adalah satu pernyataan opsional sesudah badan, termasuk
  yang dilewati lewat `lanjut`.
- `selama` tetap tersedia untuk perulangan berkondisi tanpa langkah.

### Array tetap

- Literal `[1, 2, 3]` hanya diterima bila konteksnya bertipe array:
  deklarasi beranotasi `[3]i64`, deklarasi tanpa anotasi (panjang dan
  tipe elemen disimpulkan dari literal), atau argumen berparameter
  array. Jumlah elemen harus sama persis.
- Deklarasi `variabel a: [N]T` tanpa inisialisasi memberi array nol.
- Nilai array adalah penunjuk ke wilayah frame/arena yang memuat
  elemennya; penugasan array menyalin penunjuknya (alias), bukan
  elemennya. Mengembalikan literal array langsung dari `kembali` belum
  didukung — kembalikan variabel array.

### Literal struct

```svara
variabel t: Titik = Titik { x: 3, y: 4 }
kembali Titik { x: t.x + 1, y: t.y }
```

- Semua bidang wajib hadir tepat satu kali; urutan penulisannya bebas.
  Bidang/nama yang hilang, ganda, atau tidak dikenal ditolak.
- Nilainya adalah penunjuk ke wilayah frame berisi nilai bidangnya,
  sejajar variabel array lokal; tipe bidang dan layout mengikuti
  deklarasi `struct` (`8 * indeks` byte per bidang).
- Sintaks ini hanya aktif bila nama adalah `struct` terdaftar, sehingga
  blok sesudah variabel bool pada `jika x { ... }` tidak terpengaruh.

---

## 4. Operator

| Kategori | Operator | Tipe |
|----------|----------|------|
| Aritmetika | `+ - * / %` | `i64` |
| Bitwise | `& \| ^ << >> ~` | `i64` |
| Perbandingan | `== != < <= > >=` | `i64`, `u8`, `bool`, pointer |
| Logika | `dan`, `atau`, `tidak` | `bool` |
| Alamat | `&x`, `*p` | pointer |
| Penugasan | `=`, `+=`, `-=`, `*=`, `/=`, `%=` | sesuai tipe |

Prioritas mengikuti C: bitwise lebih rendah daripada perbandingan? Untuk Core
v0 ditetapkan eksplisit agar tidak ambigu:

```text
terendah  atau
          dan
          |
          ^
          &
          == != < <= > >=
          << >>
          + -
          * / %
tertinggi unary - ~ & *
```

Penugasan majemuk `+=`, `-=`, `*=`, `/=`, `%=` membaca nilai lama
tujuan (variabel, `*p`, bidang struct, atau elemen array/penunjuk),
menerapkan operator, lalu menyimpan hasilnya. Pada penunjuk `*T`,
`+=`/`-=` terhadap bilangan diskalakan menurut ukuran elemen seperti
aritmetika penunjuk biasa. Pembagian memakai divisi bertanda truncating
(mengikuti `idiv`), konsisten dengan `/` dan `%` biner.

---

## 5. Memori

Core v0 memakai **arena allocator**. Tidak ada `free` per objek.

```svara
fungsi alok(ukuran: i64) -> *u8
fungsi arena_baru(ukuran: i64) -> *Arena
fungsi arena_alok(arena: *Arena, ukuran: i64) -> *u8
fungsi arena_reset(arena: *Arena) -> kosong
```

Aturan:

- Semua pointer hasil `alok` valid sampai program selesai.
- Tidak ada bounds checking pada array di build rilis.
- Pointer null direpresentasikan sebagai `0`.
- Dereference pointer null adalah undefined behavior.

---

## 6. Syscall

Core v0 hanya menargetkan Linux x86-64. Syscall diekspos sebagai fungsi
builtin, bukan instruksi `asm` bebas.

```svara
fungsi syscall(nomor: i64, a1: i64, a2: i64, a3: i64,
               a4: i64, a5: i64, a6: i64) -> i64
```

Nomor syscall mengikuti Linux x86-64:

| Nama | Nomor | Argumen |
|------|-------|---------|
| `read` | 0 | fd, buf, count |
| `write` | 1 | fd, buf, count |
| `open` | 2 | path, flags, mode |
| `close` | 3 | fd |
| `mmap` | 9 | addr, len, prot, flags, fd, offset |
| `exit` | 60 | status |

Pustaka inti boleh membungkus syscall menjadi API yang lebih aman, misalnya
`tulis(fd: i64, buf: *u8, panjang: i64) -> i64`.

Builtin berikut tersedia di semua program hasil `svarac` (tanpa perlu
dideklarasikan):

| Builtin | Tanda tangan | Keterangan |
|---------|--------------|------------|
| `baca` | `(fd: i64, buf: *u8, panjang: i64) -> i64` | `read` |
| `tulis` | `(fd: i64, buf: *u8, panjang: i64) -> i64` | `write` |
| `buka` | `(jalur: *u8, flags: i64, mode: i64) -> i64` | `open`; `<0` bila gagal |
| `tutup` | `(fd: i64) -> i64` | `close` |
| `keluar` | `(kode: i64) -> kosong` | `exit`; tidak pernah kembali |
| `mmap` | `(ukuran: i64) -> *u8` | `mmap` privat-anonim `PROT_READ|PROT_WRITE`; `<0` (sebagai alamat) bila gagal |
| `cetak` | `(nilai) -> kosong` | `*u8`: teks ditulis apa adanya. `i64`/`u8`/`bool`: desimal + `\n` |

Argumen program dan konversi penunjuk tetap lewat `jumlah_argumen()`,
`argumen_mentah(n)`, `ke_penunjuk(x)`, dan `ke_bilangan(p)`.

---

## 7. Pustaka inti wajib

Kompilator self-hosted membutuhkan minimal kemampuan berikut. Semuanya sudah
diwujudkan langsung di dalam `compiler_native/utama.svr` (monolit di atas
arena `mmap` dan syscall); tabel di bawah adalah rencana pemisahannya menjadi
modul `std/` setelah driver mendukung banyak berkas.

| Modul | Isi |
|-------|-----|
| `std/memori.svr` | arena, alignment, copy, zero |
| `std/teks.svr` | panjang string, bandingkan, salin, builder |
| `std/vektor.svr` | vektor dinamis berbasis arena |
| `std/map.svr` | map deterministik (urut kunci) |
| `std/berkas.svr` | buka, baca, tulis, tutup |
| `std/format.svr` | integer ke desimal, hex |
| `std/proses.svr` | exit, argumen, error |

---

## 8. ABI dan entry point

- ABI: System V AMD64.
- Enam argumen pertama di `rdi`, `rsi`, `rdx`, `rcx`, `r8`, `r9`.
- Return di `rax`.
- Stack harus 16-byte aligned sebelum `call`.
- Entry point biner hasil: `_start`, bukan `main`.
- `_start` memanggil `utama()` lalu `exit`.

Biner hasil adalah ELF64 statis, tanpa interpreter dinamis, tanpa libc.

---

## 9. Determinisme

Aturan wajib untuk build yang dapat direproduksi:

1. Tidak ada timestamp di header ELF.
2. Tidak ada path absolut di simbol/debug info.
3. Urutan simbol, relokasi, dan section stabil.
4. Map/Set di kompilator diurutkan berdasarkan kunci.
5. Tidak ada alamat acak (ASLR) yang ikut tertulis ke biner.
6. Build ID dihapus atau dihitung deterministik.
7. Hash dinormalisasi: `sha256(gen2) == sha256(gen3)`.

---

## 10. Status implementasi

| Fitur | Status |
|-------|--------|
| Parser anotasi tipe | Selesai (native): `: T`, `*T`, `[N]T` |
| Struct | Selesai (native): deklarasi, literal, akses/ubah bidang, auto-deref `*T` |
| Pointer dan alamat | Selesai (native): `&`, `*`, `*p = v`, `&arr[i]`, `&s.field`, aritmetika pointer, indeks penunjuk `p[i]` |
| Literal teks/karakter/angka | Selesai (0.7.0): teks `*u8` + escape `\xHH`, karakter ASCII, hex/biner/underscore |
| Array literal + nol | Selesai (0.7.0): di deklarasi dan argumen bertipe array; jumlah elemen wajib cocok |
| Perulangan | `selama`, `untuk init; kondisi; langkah`, `hentikan`, `lanjut` |
| Type checker terpisah | Sebagian: inferensi tanda tangan + tipe ekspresi inline; galat menggagalkan kompilasi (keluar 13) |
| IR | Belum (codegen langsung ke x86-64) |
| Codegen x86-64 | Subset Core untuk kompilator + corpus: struct (+literal)/pointer/array, `u8`, bitwise, `cetak`/berkas/`mmap`, immediate i32, pintasan operand sederhana; IR belum |
| Emitter ELF | Selesai: ELF64 statis internal, tanpa `as`/`ld`, deterministik |
| Syscall | `syscall` mentah + `baca`, `tulis`, `buka`, `tutup`, `mmap`, `keluar` |
| Memori lokal | Frame fungsi 4096 byte (maks. 512 slot); array lokal di frame; memori besar via `mmap` manual |
| Diagnostik | Lekser/parser: kode + baris/kolom (keluar 10/11). Tipe/codegen: kode galat (keluar 13), tanpa biner |
| Kompilator di Svara Core | Selesai (F3–F5), deterministik `sha256(gen2) == sha256(gen3)` |

Dokumen ini menjadi acuan implementasi. Setiap fitur yang selesai harus
memperbarui tabel ini dan menambah test end-to-end.
