# Berkontribusi ke Svara

Terima kasih sudah tertarik ikut mengembangkan Svara!

## Alur Kerja

1. Fork repositori dan buat branch baru:
   ```bash
   git checkout -b feat/nama-fitur
   ```
2. Tulis perubahan sekecil dan sefokus mungkin.
3. Perubahan kompilator masuk lewat berkas modul yang relevan di
   `compiler_native/modul/*.svr` atau driver/CLI di
   `compiler_native/utama.svr`; perubahan perilaku program uji masuk sebagai
   berkas di `tests/native/` (beserta kode keluar harapnya di dalam
   `alat/jalankan.svr`), atau pasangan berkas di `tests/multiberkas/` untuk
   driver multi-berkas.
4. Jalankan pemeriksaan lokal:
   ```bash
   ./seed/svarac alat/jalankan.svr -o jalankan
   ./jalankan bangun
   ./jalankan uji
   ./jalankan contoh
   ```
   Semuanya harus lulus dan `sha256(seed) == sha256(gen2) == sha256(gen3)`
   harus tetap benar. Sumber `.svr` juga harus lolos
   `./build/native/svarac-gen2 alat/format.svr -o svara-fmt`
   lalu `svara-fmt --check` pada berkas yang diubah. Tidak ada Rust/Cargo
   di jalur build.
5. Commit dengan pesan yang jelas, lalu buka pull request.

## Gaya Commit

Gunakan format Conventional Commits:

```text
feat(scope): tambah fitur baru
fix(scope): perbaiki bug
docs: perbarui dokumentasi
perf(scope): optimasi tanpa mengubah perilaku
refactor(scope): rapikan kode
test: tambah atau ubah tes
chore: pekerjaan rutin
```

Contoh scope: `compiler`, `native`, `bootstrap`, `build`, `docs`.

## Gaya Kode

- Kode kompilator ditulis di Svara Core (`compiler_native/utama.svr` dan
  `compiler_native/modul/*.svr`); jangan menambah berkas implementasi
  berbahasa lain.
- Pertahankan pesan galat dan dokumentasi dalam bahasa Indonesia.
- Jaga agar setiap commit tetap bisa dibangun dari seed dan lolos
  mode `uji` pada `alat/jalankan.svr`.

## Melaporkan Bug

Sertakan:

- hash `gen2`/`gen3` dari mode `bangun` alat (atau versi seed di
  `seed/svarac`),
- potongan kode `.svr` yang mereproduksi masalah,
- perilaku yang diharapkan dan yang terjadi,
- keluaran galat lengkap.
