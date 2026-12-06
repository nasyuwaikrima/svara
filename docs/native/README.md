# Svara Native — Audit dan Peta Jalan Self-Hosting

Dokumen ini adalah **titik masuk** untuk proyek perubahan besar: dari
interpreter dinamis berbasis Rust menjadi kompilator natif yang suatu hari
mengompilasi dirinya sendiri.

Status saat dokumen ini dibuat: **belum ada backend natif**. Repository masih
berisi interpreter tree-walking Rust. Karena itu, tahapan pada brief awal tidak
bisa dijalankan persis berurutan. Dokumen ini menjelaskan koreksinya dan
menetapkan gerbang yang harus dilewati sebelum self-hosting diklaim berhasil.

---

## 1. Audit kondisi nyata

| Area | Kondisi saat ini | Dibutuhkan untuk self-hosting |
|------|------------------|-------------------------------|
| Model eksekusi | Interpreter AST `runtime/evaluator.rs` | Code generator + objek/ELF natif |
| Tipe nilai | Dinamis `Nilai` (`angka`, `teks`, `daftar`, `kamus`, `fungsi`) | Tipe statis dasar: `i64`, `u8`, `bool`, pointer, array, struct |
| Memori | `Rc<RefCell<...>>` + `HashMap` | Model memori eksplisit/arena tanpa GC |
| String | `Rc<str>` dinamis | Buffer byte + panjang, alokasi eksplisit |
| Koleksi | `Vec`/`HashMap` Rust | Vektor/arena yang ditulis di Svara Core |
| I/O | Builtin Rust | Syscall atau runtime minimal |
| Backend | Tidak ada | x86-64 (target awal) + emitter objek/ELF |
| ABI | Tidak relevan | System V AMD64, stack alignment 16 byte |
| Bootstrap | Tidak ada | gen1 → gen2 → gen3, hash gen2 == gen3 |
| Determinisme | Tidak dijamin | Build reproducible, tanpa timestamp/path absolut |

**Kesimpulan audit:** tahap awal yang benar bukan "porting kompilator", tetapi
**membuat backend natif di Rust untuk subset bahasa yang terdefinisi**. Tanpa
itu, tidak ada `svarac` yang bisa dipakai untuk bootstrap.

---

## 2. Koreksi urutan tahapan

Urutan pada brief awal:

```text
Rust interpreter → porting compiler ke Svara → bootstrap → hapus Rust
```

Urutan yang realistis:

```text
F0  Audit + feature freeze + spec Svara Core
F1  Type checker + IR + backend natif M1 (subset integer) di Rust
F2  Perluas backend: pointer, struct, array, syscall, emitter ELF
F3  Tulis kompilator Svara Core di Svara Core (lexer/parser/typechecker/codegen)
F4  Bootstrap gen1 → gen2 → gen3 dan verifikasi hash
F5  Arsipkan Rust; pemeliharaan 100% di Svara Core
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

- `i64`, `u8`, `bool`, pointer `*T`, array `[N]T`, dan `struct`
- fungsi dengan parameter dan return type eksplisit
- `variabel`, `tetap`, `jika`, `selama`, `kembali`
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
- [ ] Daftar fitur interpreter dibekukan untuk rilis 0.4.x

**Gate:** tidak ada fitur bahasa baru yang menambah beban backend sampai M1
selesai.

### F1 — Backend M1

Target: `svara native program.svr -o program` menghasilkan executable Linux
x86-64 untuk subset integer.

- [ ] Command `svara native`
- [ ] IR sederhana (three-address atau stack machine)
- [ ] Type checker untuk `i64`/`bool`
- [ ] Codegen `cetak(i64)`, aritmetika, perbandingan
- [ ] `variabel`, `tetap`, `jika`, `selama`
- [ ] Fungsi dan rekursi (System V AMD64)
- [ ] Test end-to-end: compile lalu jalankan biner hasil

**Gate:** biner hasil berjalan tanpa interpreter dan tanpa runtime Svara.

### F2 — Backend sistem

- [ ] Pointer, array, struct
- [ ] Arena allocator
- [ ] Syscall `read`, `write`, `open`, `close`, `mmap`, `exit`
- [ ] Emitter ELF64 langsung (tanpa `as`/`ld` untuk rilis)
- [ ] Runtime minimal: integer printing, memory copy, string length

**Gate:** kompilator dapat membaca file, menulis file, dan mengalokasikan
memori tanpa `std` Rust.

### F3 — Porting kompilator

- [ ] Lexer Svara Core
- [ ] Parser Svara Core
- [ ] Type checker Svara Core
- [ ] Code generator Svara Core
- [ ] Emitter ELF Svara Core
- [ ] Test parity: output gen1 dan kompilator Rust identik untuk corpus uji

**Gate:** `compiler_native/` dapat dikompilasi oleh `svarac` Rust.

### F4 — Bootstrap

- [ ] gen1 = Rust seed mengompilasi sumber Core
- [ ] gen2 = gen1 mengompilasi sumber Core
- [ ] gen3 = gen2 mengompilasi sumber Core
- [ ] `sha256(gen2) == sha256(gen3)`
- [ ] Corpus uji lulus pada biner gen2 dan gen3

**Gate:** reproduksibilitas terbukti, bukan sekadar "berhasil compile".

### F5 — Arsip Rust

- [ ] Rilis `svarac` seed disimpan di GitHub Release
- [ ] Build utama tidak lagi memanggil Cargo
- [ ] Dokumentasi kontribusi diarahkan ke Svara Core
- [ ] Rust hanya disimpan sebagai arsip sejarah, bukan jalur build

**Gate:** CI utama tidak memiliki dependensi Rust.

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

Mulai F1 dengan milestone terkecil yang bisa diverifikasi:

```text
program.svr:
  cetak(1 + 2 * 3)

$ svara native program.svr -o program
$ ./program
7
```

Setelah itu, perluas bertahap ke variabel, `jika`, `selama`, fungsi, rekursi,
pointer, dan syscall. Setiap langkah harus memiliki test end-to-end yang
menjalankan biner hasil kompilasi.

Dokumen pendukung:

- [svara-core.md](svara-core.md) — spesifikasi subset
- [bootstrap.md](bootstrap.md) — prosedur gen1/gen2/gen3
- [../../compiler_native/README.md](../../compiler_native/README.md) — kontrak
  direktori kompilator self-hosted
