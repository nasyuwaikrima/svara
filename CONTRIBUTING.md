# Berkontribusi ke Svara

Terima kasih sudah tertarik ikut mengembangkan Svara!

## Alur Kerja

1. Fork repositori dan buat branch baru:
   ```bash
   git checkout -b feat/nama-fitur
   ```
2. Tulis perubahan sekecil dan sefokus mungkin.
3. Tambahkan atau perbarui tes di `tests/bahasa.rs`.
4. Jalankan pemeriksaan lokal:
   ```bash
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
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

Contoh scope: `lexer`, `parser`, `evaluator`, `nilai`, `stdlib`, `cli`,
`koleksi`, `alur`, `galat`.

## Gaya Kode

- Ikuti hasil `cargo fmt`.
- Hindari dependensi baru kecuali benar-benar perlu.
- Pertahankan pesan galat dan dokumentasi dalam bahasa Indonesia.
- Jaga agar setiap commit tetap bisa di-build dan lolos tes.

## Melaporkan Bug

Sertakan:

- versi Svara (`svara --version`),
- potongan kode `.svr` yang mereproduksi masalah,
- perilaku yang diharapkan dan yang terjadi,
- keluaran galat lengkap.
