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
| Pointer dan alamat | Selesai (native): `&`, `*`, `*p = v`, `&arr[i]`, `&s.field`, aritmetika pointer |
| Type checker terpisah | Sebagian: inferensi tanda tangan + anotasi eksplisit; ekspresi diperiksa inline |
| IR | Belum |
| Codegen x86-64 | Sebagian: subset Core dengan struct/pointer/array tetap, `u8`, bitwise; IR belum |
| Emitter ELF | Selesai: ELF64 statis internal, tanpa `as`/`ld`, deterministik |
| Syscall | `syscall`, `baca`, `tulis`, `buka`, `tutup`, `mmap`, `exit` |
| Arena | Selesai: bump allocator statis 1 MiB dipakai `alok`, teks, daftar, struct, array |
| Kompilator di Svara Core | Belum |

Dokumen ini menjadi acuan implementasi. Setiap fitur yang selesai harus
memperbarui tabel ini dan menambah test end-to-end.
