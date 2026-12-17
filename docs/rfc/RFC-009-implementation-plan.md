# RFC-009 — Implementation Plan (Design-Only)

| Bidang | Isi |
|---|---|
| RFC | 009 |
| Judul | Implementation Plan (Design-Only) |
| Status | **Proposal / Draft; sebagian fase dijalankan untuk irisan 0.8.0, sisanya belum** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001..008 |
| Mempengaruhi | Eksekusi migrasi 0.8 (hanya setelah approval) |

> **Catatan implementasi 0.10.0:** dokumen ini tetap rencana desain. Sebagian fase sudah dijalankan untuk irisan 0.8.0 (migrasi sintaks source/tool/corpus, bootstrap fixpoint, rotasi seed, pembersihan dokumen), 0.9.0 (`unsafe` terbatas, bounds check, layout natural, stdlib minimal), dan 0.10.0 (pengetatan tipe, diagnostik berposisi, driver multi-berkas, sumber kompilator modular, rotasi seed); fase slice/`str`, ABI aggregate penuh, gating `unsafe` pointer, dan sisa roadmap 1.0 belum dijalankan (lihat [roadmap-1.0.md](../roadmap-1.0.md)).

## 1. Tujuan

Menerjemahkan RFC-001..008 menjadi urutan kerja yang aman untuk bootstrap, dengan gate verifikasi di setiap tahap.

## 2. Pra-syarat sebelum implementasi kode

Implementasi kode baru hanya boleh dimulai jika:

- [ ] RFC-001..005 disetujui sebagai baseline.
- [ ] RFC-008 (Prioritas A/B) diputuskan (terima/ubah).
- [ ] Strategi bootstrap RFC-005 dipilih (default A1).
- [ ] Peta migrasi sintaks/semantik disetujui.
- [ ] Rencana rollback/rotasi seed disetujui.

## 3. Fase kerja (usulan)

### Fase D (Desain, sekarang)
- Selesaikan RFC-001..007. (draft tersedia)
- Kunci keputusan Prioritas A/B (RFC-008).
- Buat RFC-003/004 final-draft konsisten.
- Siapkan migration map mekanis.

**Output:** dokumen disetujui; belum ada kode.

### Fase 0 — Baseline uji (tanpa ubah perilaku bahasa)
- Inventaris semua test `tests/native/*.svr` dan maknanya.
- Tambah metadata/catatan expected exit/output (desain).
- Pastikan baseline 0.7.0 hijau.

**Gate:** `./jalankan uji` hijau, fixpoint gen2/gen3.

### Fase 1 — Translator mekanis (sintaks lama)
- Implement translator dalam sintaks Core lama (agar bisa dibangun seed lama).
- Golden tests: potongan sintaks lama->baru.
- Translator harus deterministik.

**Gate:** translator dibangun oleh `seed/svarac`; output deterministik.

### Fase 2 — Spesifikasi grammar/lexer baru
- Implement lexer/token baru di compiler transisi.
- Tidak aktifkan semantik baru penuh dulu.
- Uji tokenization.

**Gate:** corpus transisi dapat diparse/tokenize.

### Fase 3 — Parser + AST baru
- Parser sintaks baru.
- AST node baru sesuai RFC-003/004.
- Error posisi dipertahankan.

**Gate:** parse tests positif/negatif.

### Fase 4 — Type checker semantik 0.8
- Tipe fixed-width, pointer mutability, slice/str, struct layout, unsafe gating, cast rules.
- Diagnostik jelas.

**Gate:** type tests positif/negatif.

### Fase 5 — Codegen/ABI/layout
- Fat pointer `{ptr,len}`.
- Sret/return strategy.
- Bounds checks.
- String literal NUL+len.

**Gate:** codegen tests + determinism.

### Fase 6 — Migrasi source repo
- Port `compiler_native/utama.svr` ke sintaks 0.8.
- Port `alat/jalankan.svr`.
- Port tests/examples/docs.

**Gate:** bootstrap silang (RFC-005).

### Fase 7 — Bootstrap silang dan rotasi seed
- seed lama build translator/bridge.
- gen1->gen2->gen3.
- verifikasi hash/fixpoint/corpus.
- rotasi seed terkontrol.

**Gate:** `sha256(gen2)==sha256(gen3)`, CI hijau.

### Fase 8 — Pembersihan
- Arsipkan tool transisi bila tidak dibutuhkan.
- Update README/CHANGELOG/migration guide.
- Tandai release 0.8.

## 4. Matriks migrasi sintaks (awal)

| Lama | Baru (proposed) | Catatan |
|---|---|---|
| `fungsi f(x: i64) -> i64 {}` | `fn f(x: i64) -> i64 {}` | `;` rules |
| `variabel x: i64 = 1` | `let mut x: i64 = 1;` | mutable |
| `tetap x: i64 = 1` | `let x: i64 = 1;` / `const ...` | perlu bedakan runtime vs compile-time |
| `kembali x` | `return x;` | |
| `jika` / `selainnya` | `if` / `else` | |
| `selama` | `while` | |
| `benar/salah` | `true/false` | |
| `kosong` | `null`/`void` context | perlu keputusan |
| `*u8` string literal | `*const u8`/`str`/`[]u8` | kontekstual, sulit mekanis penuh |
| `cetak(...)` | `print(...)`/API core | tergantung RFC-007 |

## 5. Risiko utama

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Pemetaan `*u8` string ambigu | salah tipe/ABI | aturan kontekstual + review manual terbatas |
| `tetap` ambigu (binding vs const) | salah semantik | peta konservatif, tandai kasus ambigu |
| Perubahan ABI fat pointer | bootstrap rusak | uji codegen bertahap |
| Compiler monolitik membengkak | sulit maintain | cut-list 0.8 ketat |
| Seed rotasi salah | trust chain rusak | gate fixpoint + hash tercatat |

## 6. Checklist approval implementasi

- [ ] D-A1..D-C4 disetujui/diubah.
- [ ] Peta migrasi `*u8` string diputuskan.
- [ ] Peta migrasi `tetap` diputuskan.
- [ ] Bentuk result error konkret diputuskan.
- [ ] Strategi A1 bootstrap disetujui.
- [ ] Rencana CI/gate disetujui.

## 7. Non-aksi saat ini

Dokumen ini tetap rencana; implementasi irisan 0.8.0 yang sudah berjalan dicatat di [svara-core.md](../../native/svara-core.md).

*End.*
