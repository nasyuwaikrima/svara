# compiler_native — Kompilator Svara di Svara

Direktori ini berisi **kompilator self-hosted** yang ditulis sepenuhnya di
Svara Core. Kompilator ini membaca satu berkas sumber `.svr`, lalu menulis
biner ELF64 x86-64 statis secara langsung lewat syscall. Tidak ada libc,
interpreter, runtime bersama, assembler eksternal, Rust, atau Cargo yang
terlibat.

Status: **selesai dan dapat dibangun sendiri (F3–F5).** Biner seed di
`../seed/svarac` mengompilasi `utama.svr` menjadi `gen2`, lalu `gen2`
mengompilasi `utama.svr` lagi menjadi `gen3` dengan hash identik:

```text
sha256(gen2) == sha256(gen3)
e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b
```

Sejak pematangan 0.7.0 kompilator juga mendukung literal teks, karakter, dan
angka (hex/biner), literal array tetap, perulangan `for` gaya-C, penugasan
majemuk yang benar, dan builtin `cetak`, `baca`, `tulis`, `buka`, `tutup`,
`keluar`, serta `mmap`.

Redesain 0.8.0 memigrasikan sumber ke sintaks internasional (`fn`, `struct`,
`let`/`let mut`/`const`, `if`/`else`, `while`, `for`, `return`,
`break`/`continue`, `true`/`false`, `void`, `*mut`/`*const`, `[T; N]`,
`and`/`or`/`not`, komentar `//` dan `/* */`), menegakkan binding immutable
dan tulis melalui `*const` (galat 95), serta mempertahankan semantik
short-circuit. Seed dirotasi ke hash
`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`.
Fitur proposal yang belum diimplementasikan (slice/`str`, `unsafe`, enum,
bounds check, copy-by-value aggregate, `defer`, cast `as`) tidak boleh
diklaim tersedia; daftar lengkap ada di
[../docs/native/svara-core.md](../docs/native/svara-core.md).

Lihat:

- [../docs/native/README.md](../docs/native/README.md)
- [../docs/native/svara-core.md](../docs/native/svara-core.md)
- [../docs/native/bootstrap.md](../docs/native/bootstrap.md)

---

## Isi direktori

```text
compiler_native/
  utama.svr          Seluruh kompilator: lexer, parser, inferensi tipe,
                     code generator x86-64, dan penulis ELF64
  README.md          Dokumen ini
```

Kompilator masih berupa satu berkas monolit karena driver saat ini hanya
membaca satu unit kompilasi. Memecahnya menjadi beberapa modul menanti
dukungan multi-berkas pada driver; sampai saat itu, `utama.svr` adalah
sumber kebenaran tunggal dan diuji lewat prosedur bootstrap.

Bangun dan ujinya:

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun   # seed -> gen2 -> gen3, verifikasi hash
./jalankan uji      # corpus tests/native/ pada gen2 dan gen3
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
   di `tests/native/` harus tetap lulus pada gen2 dan gen3.

Pelanggaran aturan ini membuat bootstrap gagal, meskipun program berjalan di
interpreter lama.

---

## Antarmuka driver

```text
svarac <input.svr> -o <output>
svarac --help
svarac --version
```

Kode keluar: `0` sukses/help/version, `2` argumen salah, `3` berkas masuk
tidak bisa dibuka, `4` berkas masuk kosong/terlalu besar, `10` galat
lekser, `11` galat parser, `12` tidak ada `fn main`, `13` galat
tipe/codegen atau mutability. Galat lekser/parser/codegen ditulis ke stderr;
galat lekser/parser menyertakan baris dan kolom.

Satu unit kompilasi sudah cukup untuk bootstrap. Dukungan banyak file dan
modul ditambahkan setelah pemisahan modul pasca-bootstrap.

---

## Definisi selesai

Direktori ini dinyatakan selesai ketika:

1. `seed/svarac` dapat mengompilasi `utama.svr` menjadi `gen2`.
2. `gen2` dapat mengompilasi `utama.svr` menjadi `gen3`.
3. `sha256(gen2) == sha256(gen3)`.
4. Corpus di `tests/native/` lulus pada gen2 dan gen3 dengan keluaran
   identik.

Keempatnya sudah terpenuhi dan dijaga oleh mode `bangun` dan `uji`
pada `alat/jalankan.svr`.
