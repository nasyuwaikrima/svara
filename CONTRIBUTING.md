# Berkontribusi ke Svara

Terima kasih sudah tertarik ikut mengembangkan Svara!

## Alur Kerja

1. Fork repositori dan buat branch baru:
   ```bash
   git checkout -b feat/nama-fitur
   ```
2. Tulis perubahan sekecil dan sefokus mungkin.
3. Perubahan kompilator hanya masuk lewat `compiler_native/utama.svr`;
   perubahan perilaku program uji masuk sebagai berkas di `tests/native/`
   (beserta kode keluar harapnya di `scripts/uji-native.sh`).
4. Jalankan pemeriksaan lokal:
   ```bash
   ./scripts/bangun-sendiri.sh
   ./scripts/uji-native.sh
   ```
   Keduanya harus lulus dan `sha256(gen2) == sha256(gen3)` harus tetap
   benar. Tidak ada Rust/Cargo di jalur build.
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

- Kode kompilator ditulis di Svara Core (`compiler_native/utama.svr`);
  jangan menambah berkas implementasi berbahasa lain.
- Pertahankan pesan galat dan dokumentasi dalam bahasa Indonesia.
- Jaga agar setiap commit tetap bisa dibangun dari seed dan lolos
  `scripts/uji-native.sh`.

## Melaporkan Bug

Sertakan:

- hash `gen2`/`gen3` dari `scripts/bangun-sendiri.sh` (atau versi seed di
  `seed/svarac`),
- potongan kode `.svr` yang mereproduksi masalah,
- perilaku yang diharapkan dan yang terjadi,
- keluaran galat lengkap.
