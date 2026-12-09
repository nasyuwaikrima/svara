# Feature Freeze 0.4.x — Menuju Kompilator Natif

Dokumen ini menetapkan pembekuan fitur interpreter selama fondasi kompilator
natif dibangun. Tujuannya mencegah scope creep: setiap fitur baru di interpreter
menambah beban porting ke Svara Core dan menunda bootstrap.

Mulai berlaku: 2026-12-06
Berlaku sampai: backend natif M1 lulus gate (lihat `README.md`).

---

## 1. Yang dibekukan

Selama freeze:

- Tidak ada kata kunci bahasa baru di interpreter.
- Tidak ada tipe runtime baru.
- Tidak ada builtin baru yang membutuhkan representasi dinamis kompleks.
- Tidak ada perubahan semantik yang membuat porting ke Core lebih sulit.

Yang masih diperbolehkan:

- Perbaikan bug.
- Perbaikan diagnostik dan pesan galat.
- Perbaikan performa yang tidak mengubah semantik.
- Dokumentasi, test, dan refactor internal.
- Perubahan yang secara langsung dibutuhkan backend natif (disetujui terpisah).

---

## 2. Checklist kemampuan seed compiler

Kompilator yang ditulis di Svara Core harus mampu mengekspresikan dirinya
sendiri. Kemampuan minimum yang harus tersedia **di Core**, bukan di
interpreter:

| Kemampuan | Interpreter 0.6.0 | Natif M1 | Core v0 | Catatan |
|-----------|-------------------|----------|---------|---------|
| Variabel dan konstanta | Ada | Ada | Rencana | Natif: `bilangan`/`logika`/`teks` |
| `jika` / `selainnya` | Ada | Ada | Rencana | Sama |
| `selama` / perulangan | Ada | Ada | Rencana | Natif juga mendukung `untuk` C-style |
| Fungsi dan rekursi | Ada | Ada | Rencana | Natif: maksimal 6 parameter, tipe disimpulkan |
| Baca/tulis file | Ada (`svara:berkas`) | Sebagian | Rencana | Natif: baca/tulis/tambah/ada via syscall |
| Alokasi memori | Tidak ada | Sebagian | Wajib | Bump allocator 1 MiB untuk teks dan daftar |
| Pointer dan alamat | Tidak ada | Tidak ada | Wajib | `*T`, `&x`, `*p` |
| Array panjang tetap | Sebagian (daftar dinamis) | Belum | Wajib | `[N]T` |
| Struct | Tidak ada | Tidak ada | Wajib | Layout deterministik |
| Tipe statis | Tidak ada | Sebagian | Wajib | Natif M1 memeriksa secara inline |
| Syscall | Tidak ada | Sebagian | Wajib | Natif M1: `write`, `exit`, berkas (`open`/`read`/`write`/`close`) |
| Tanpa GC | Tidak (Rc/RefCell) | Sebagian | Wajib | Arena bertambah, belum ada `bebas` |
| Emitter biner | Tidak ada | Via `as`/`ld` | Wajib | ELF64 statis langsung |

**Kesimpulan:** M1 membuktikan pipeline natif end-to-end, tetapi belum cukup
untuk menulis kompilator. Pointer, array, struct, arena, syscall lengkap, dan
emitter ELF langsung tetap menjadi blocker F2 sebelum porting F3.

---

## 3. Urutan kerja yang dibekukan

```text
1. Spesifikasi Core dan kontrak CLI native   [selesai 0.5.0]
2. Type annotation + typed AST               [berikutnya]
3. IR + codegen integer subset               [codegen M1 selesai; IR belum]
4. Pointer/array/struct/arena/syscall        [F2]
5. Porting lexer/parser/typechecker/codegen  [F3]
6. Bootstrap gen1/gen2/gen3                  [F4]
7. Arsip Rust                                [F5]
```

Tidak ada langkah yang boleh dilompati. Khususnya, porting (5) tidak boleh
dimulai sebelum (3) dan (4) lulus.

---

## 4. Kriteria pencabutan freeze

Freeze dicabut hanya jika:

- [ ] `svara native` menghasilkan ELF64 statis untuk subset integer.
- [ ] Biner hasil berjalan tanpa interpreter.
- [ ] Test end-to-end compile-and-run lulus.
- [ ] Dokumentasi status diperbarui.
- [ ] Tidak ada regresi pada test interpreter.

Setelah freeze dicabut, fitur interpreter baru tetap harus dinilai: apakah ia
masuk Svara Core atau tetap eksklusif interpreter. Fitur yang tidak bisa
dipetakan ke Core ditunda sampai setelah bootstrap.

---

## 5. Pengecualian

Pengecualian harus dicatat di bagian ini dengan alasan dan dampak porting.

| Tanggal | Perubahan | Alasan | Dampak Core |
|---------|-----------|--------|-------------|
| — | — | — | — |
