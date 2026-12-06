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

| Kemampuan | Interpreter 0.4.0 | Core v0 | Catatan |
|-----------|-------------------|---------|---------|
| Variabel dan konstanta | Ada | Rencana | Perlu anotasi tipe |
| `jika` / `selainnya` | Ada | Rencana | Sama |
| `selama` / perulangan | Ada | Rencana | Sama |
| Fungsi dan rekursi | Ada | Rencana | Perlu tipe parameter/return |
| Baca/tulis file | Ada (`svara:berkas`) | Rencana | Via syscall, bukan builtin Rust |
| Alokasi memori | Tidak ada | Wajib | Arena/allocator eksplisit |
| Pointer dan alamat | Tidak ada | Wajib | `*T`, `&x`, `*p` |
| Array panjang tetap | Sebagian (daftar dinamis) | Wajib | `[N]T` |
| Struct | Tidak ada | Wajib | Layout deterministik |
| Tipe statis | Tidak ada | Wajib | `i64`, `u8`, `bool`, pointer |
| Syscall | Tidak ada | Wajib | Linux x86-64 |
| Tanpa GC | Tidak (Rc/RefCell) | Wajib | Arena |
| Emitter biner | Tidak ada | Wajib | ELF64 statis |

**Kesimpulan:** Stage 1 pada brief awal belum terpenuhi. Empat baris terakhir
adalah blocker utama dan harus dikerjakan lebih dulu.

---

## 3. Urutan kerja yang dibekukan

```text
1. Spesifikasi Core dan kontrak CLI native   [sedang berjalan]
2. Type annotation + typed AST               [berikutnya]
3. IR + codegen integer subset               [F1]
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
