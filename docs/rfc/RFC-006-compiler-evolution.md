# RFC-006 — Compiler Evolution

| Bidang | Isi |
|---|---|
| RFC | 006 |
| Judul | Compiler Evolution |
| Status | **Proposal / Draft; codegen langsung dipertahankan di 0.8.0** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001..005 |
| Mempengaruhi | Backend, optimizer, ABI, portabilitas, determinisme |

> **Catatan implementasi 0.10.0:** dokumen ini tetap proposal evolusi. Kompilator 0.10.0 masih memakai codegen langsung AST→x86-64 tanpa IR, sesuai rekomendasi; sumbernya sudah dipecah menjadi `utama.svr` + `modul/*.svr` (organisasi internal, bukan modul bahasa) dan driver mendukung multi-berkas, tetapi optimasi/fitur lain di dokumen ini belum diimplementasikan.

## 1. Ringkasan

RFC ini mendefinisikan arah evolusi compiler Svara. Rekomendasi 0.8: **pertahankan direct codegen AST→x86-64** dengan perbaikan bertahap pada representasi internal, sambil menyiapkan jalur IR opsional bila terbukti perlu.

## 2. Kondisi saat ini (baseline)

- Sumber compiler modular: `compiler_native/utama.svr` + `compiler_native/modul/*.svr` (~5.2k baris total; dipisah sejak 0.10.0).
- Pipeline: lexer -> parser -> AST -> type infer/check ringan -> x86-64 codegen -> ELF writer.
- Kelebihan: kecil, self-hosted, deterministik, cepat, tanpa dependensi.
- Kekurangan: sulit menambah optimasi/target baru; ABI/type/layout logic tersebar.

## 3. Tujuan

- Menjaga self-hosting dan determinisme.
- Menambah kemampuan untuk tipe 0.8 (fat pointer, ABI, bounds check, casts).
- Mengurangi risiko spaghetti saat bahasa berkembang.
- Menunda IR besar sampai manfaatnya nyata.

## 4. Non-goal 0.8

- IR SSA penuh.
- Optimizer agresif.
- Multi-target backend produksi.
- Register allocator global kompleks.
- Linker/object format umum.

## 5. Opsi arsitektur

### Opsi A — Direct codegen (lanjutkan, rekomendasi 0.8)

Tetap AST->x86-64, tetapi modularisasi logis internal (meski masih 1 file sampai module system ada).

Pro: perubahan minimal, bootstrap aman, determinisme mudah.
Kontra: optimasi sulit, portabilitas terbatas.

### Opsi B — IR tipis (pasca-0.8)

Tambahkan IR linear/tiga-alamat sederhana sebelum codegen.

Pro: optimasi lokal/ABI/lowering lebih rapi.
Kontra: menambah ukuran compiler, beban bootstrap.

### Opsi C — SSA penuh / backend framework

Ditolak untuk horizon dekat.

## 6. Rekomendasi 0.8

- Tetap **Opsi A**.
- Rapikan batas internal (konseptual): lexer, parser, type/layout, codegen, elf, driver.
- Standarkan representasi tipe/layout/ABI di satu tempat.
- Tambah internal helper untuk:
  - fat pointer `{ptr,len}`;
  - call ABI Svara internal;
  - bounds-check emission;
  - integer cast/width ops.

## 7. Perubahan teknis yang diantisipasi

| Area | Perubahan 0.8 |
|---|---|
| Type repr | fixed-width ints, `usize/isize`, ptr mutability, slices/str, struct layout |
| Layout engine | fungsi ukuran/align/offset deterministik |
| Call lowering | scalar + fat pointer + struct return strategy |
| Control flow | bounds-check fail path, `unsafe` tidak memengaruhi runtime kecuali gating |
| Data section | string literal NUL-terminated + length metadata (sesuai model) |
| Diagnostics | error posisi tetap; pesan safe/unsafe/cast |

## 8. Determinisme

Harus dipertahankan:
- no timestamps/paths/randomness;
- stable layout decisions;
- stable emission order;
- fixedpoint gen2==gen3 gate.

## 9. Kriteria penerimaan

- Rencana mempertahankan direct codegen disetujui.
- Daftar perubahan codegen untuk tipe 0.8 jelas.
- ABI/layout logic punya titik spesifikasi tunggal.
- Tidak ada ketergantungan IR/optimizer besar.

## 10. Open Questions

- OQ-CE1 Kapan IR tipis layak dievaluasi?
- OQ-CE2 Apakah compiler tetap satu berkas sampai modul Svara matang?
- OQ-CE3 Strategi register allocation tetap sederhana atau ditingkatkan?
- OQ-CE4 Bagaimana bounds-check trap diimplementasikan (call/inline/ud2)?

*Dokumen ini adalah proposal desain; status implementasi irisan 0.8.0 dicatat di [svara-core.md](../../native/svara-core.md).*
