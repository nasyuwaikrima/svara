# compiler_native — Kompilator Svara di Svara

Direktori ini disediakan untuk **kompilator self-hosted** yang ditulis
sepenuhnya di Svara Core. Backend natif F2 sudah ada dan menyediakan subset
Core yang dibutuhkan: anotasi tipe, pointer, struct, array tetap, arena umum,
syscall berkas/`mmap`, dan emitter ELF internal. Isinya belum dapat dibangun
hari ini karena porting kompilator (F3) belum dimulai.

Status: **kerangka kontrak, belum buildable.**

Lihat:

- [../docs/native/README.md](../docs/native/README.md)
- [../docs/native/svara-core.md](../docs/native/svara-core.md)
- [../docs/native/bootstrap.md](../docs/native/bootstrap.md)

---

## Aturan direktori ini

1. Hanya memakai fitur yang tercantum di `svara-core.md`.
2. Tidak boleh mengimpor modul Rust atau `svara:*` yang bergantung pada runtime
   Rust.
3. Semua struktur data (vektor, map, string builder) dibangun di `std/`.
4. Tidak ada closures, `kamus` dinamis, atau exception.
5. Output harus deterministik.
6. Setiap modul harus punya test yang bisa dijalankan oleh `svarac` hasil
   bootstrap.

Pelanggaran aturan ini membuat bootstrap gagal, meskipun program berjalan di
interpreter.

---

## Rencana tata letak

```text
compiler_native/
  utama.svr          Titik masuk: baca argumen, panggil driver
  lexer.svr          Sumber -> token
  token.svr          Definisi tag token
  ast.svr            Node AST berbasis arena
  parser.svr         Token -> AST
  tipe.svr           Representasi tipe
  typecheck.svr      Pemeriksaan tipe
  ir.svr             Instruksi IR
  codegen.svr        IR -> assembly/x86-64
  elf.svr            Emitter ELF64
  driver.svr         Orkestrasi file input/output
  std/
    memori.svr       Arena, alignment, copy
    teks.svr         String dan builder
    vektor.svr       Vektor dinamis
    map.svr          Map deterministik
    berkas.svr       I/O file
    format.svr       Integer/hex ke teks
    proses.svr       exit, argumen, error
```

File-file tersebut sengaja belum dibuat agar tidak ada kode setengah jadi yang
memberi kesan fitur sudah tersedia. File pertama akan dibuat pada F3 setelah
backend Rust F1/F2 lulus gate.

---

## Target antarmuka driver

```text
svarac <input.svr> -o <output>
```

Untuk bootstrap, satu unit kompilasi sudah cukup. Dukungan banyak file dan
modul ditambahkan setelah gen2 == gen3.

---

## Definisi selesai

Direktori ini dinyatakan selesai ketika:

1. `svarac-rust` dapat mengompilasi `utama.svr` menjadi `gen1`.
2. `gen1` dapat mengompilasi direktori ini menjadi `gen2`.
3. `gen2` dapat mengompilasi direktori ini menjadi `gen3`.
4. `sha256(gen2) == sha256(gen3)`.
5. Corpus uji lulus pada gen2 dan gen3.

Selama salah satu belum benar, kompilator utama tetap berada di Rust.
