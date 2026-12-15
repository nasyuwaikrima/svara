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
14faf877deb2a4573369cf2a61753688d1d7bc14e1d56a11b098483d125545dc
```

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
```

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
