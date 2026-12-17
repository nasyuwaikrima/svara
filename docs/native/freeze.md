# Feature Freeze 0.4.x — Menuju Kompilator Natif (dicabut)

> **Catatan historis:** dokumen ini adalah arsip pembekuan fitur interpreter 0.4.x. Sintaks dan subset Core yang berlaku kini adalah 0.10.0; lihat [svara-core.md](svara-core.md).

Dokumen ini menetapkan pembekuan fitur interpreter selama fondasi kompilator
natif dibangun. Tujuannya mencegah scope creep: setiap fitur baru di interpreter
menambah beban porting ke Svara Core dan menunda bootstrap.

Mulai berlaku: 2026-12-06
Dicabut: 2026-12-14 setelah backend natif F2 lulus gate (lihat `README.md`).

---

## 1. Yang dibekukan

Selama freeze (2026-12-06 sampai 2026-12-14):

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

| Kemampuan | Interpreter 0.6.0 | Natif F2 | Core v0 | Catatan |
|-----------|-------------------|----------|---------|---------|
| Variabel dan konstanta | Ada | Ada | Rencana | Natif: `i64`/`u8`/`bool`/`teks`, pointer, array, struct |
| `jika` / `selainnya` | Ada | Ada | Rencana | Sama |
| `selama` / perulangan | Ada | Ada | Rencana | Natif juga mendukung `untuk` C-style |
| Fungsi dan rekursi | Ada | Ada | Rencana | Natif: maksimal 6 parameter, tipe dianotasi atau disimpulkan |
| Baca/tulis file | Ada (`svara:berkas`) | Ada | Rencana | Natif: baca/tulis/tambah/ada via syscall, plus `syscall` mentah |
| Alokasi memori | Tidak ada | Ada | Wajib | Bump allocator umum 1 MiB untuk teks, daftar, struct, array, dan `alok` |
| Pointer dan alamat | Tidak ada | Ada | Wajib | `*T`, `&x`, `*p`, `&arr[i]`, `&s.field`, aritmetika pointer |
| Array panjang tetap | Sebagian (daftar dinamis) | Ada | Wajib | `[N]T` dengan indeks baca/tulis dan alamat elemen |
| Struct | Tidak ada | Ada | Wajib | Layout deterministik, literal, akses/ubah bidang, auto-deref |
| Tipe statis | Tidak ada | Sebagian | Wajib | Natif F2: anotasi eksplisit + inferensi tanda tangan/ekspresi inline |
| Syscall | Tidak ada | Ada | Wajib | `syscall`, `baca`, `tulis`, `buka`, `tutup`, `mmap`, `exit` |
| Tanpa GC | Tidak (Rc/RefCell) | Sebagian | Wajib | Arena bertambah, belum ada `bebas` |
| Emitter biner | Tidak ada | Ada | Wajib | ELF64 statis langsung tanpa `as`/`ld` |

**Kesimpulan:** F2 melengkapi blocker F1. Pointer, array tetap, struct, arena
umum, syscall berkas/`mmap`, dan emitter ELF internal sudah tersedia, sehingga
porting F3 dimulai. F3–F5 kini selesai: kompilator utama ditulis di Svara Core
(`compiler_native/utama.svr`), bootstrap terbukti deterministik, dan Rust
diarsipkan di histori Git (biner seed gen1 diawetkan sebagai `seed/svarac`).

---

## 3. Urutan kerja yang dibekukan

```text
1. Spesifikasi Core dan kontrak CLI native   [selesai 0.5.0]
2. Type annotation + typed AST               [selesai F2]
3. IR + codegen integer subset               [codegen selesai F1/F2; IR belum]
4. Pointer/array/struct/arena/syscall        [selesai F2]
5. Porting lexer/parser/typechecker/codegen  [F3, selesai]
6. Bootstrap gen1/gen2/gen3                  [F4, selesai]
7. Arsip Rust                                [F5, selesai]
```

Tidak ada langkah yang boleh dilompati. Khususnya, porting (5) tidak boleh
dimulai sebelum (3) dan (4) lulus; keduanya sudah lulus pada F2. IR terpisah
tidak pernah dibangun: kompilator self-hosted menerjemahkan AST langsung ke
x86-64, dan jalur Rust untuk IR berakhir bersama pengarsipan F5.

---

## 4. Kriteria pencabutan freeze

Freeze dicabut hanya jika:

- [x] `svara native` menghasilkan ELF64 statis untuk subset integer.
- [x] Biner hasil berjalan tanpa interpreter.
- [x] Test end-to-end compile-and-run lulus.
- [x] Dokumentasi status diperbarui.
- [x] Tidak ada regresi pada test interpreter.

Setelah freeze dicabut, fitur interpreter baru tetap harus dinilai: apakah ia
masuk Svara Core atau tetap eksklusif interpreter. Fitur yang tidak bisa
dipetakan ke Core ditunda sampai setelah bootstrap.

---

## 5. Pengecualian

Pengecualian harus dicatat di bagian ini dengan alasan dan dampak porting.

| Tanggal | Perubahan | Alasan | Dampak Core |
|---------|-----------|--------|-------------|
| — | — | — | — |
