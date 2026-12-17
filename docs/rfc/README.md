# RFC Svara — Proposal Desain

Folder ini berisi RFC desain Svara. Sebagian besar isinya masih
**proposal/draft**; hanya irisan yang secara eksplisit tercatat di
[docs/native/svara-core.md](../native/svara-core.md) yang sudah
diimplementasikan pada `svarac 0.10.0`.

## Status implementasi 0.10.0 (ringkas)

Sudah diimplementasikan:

- Sintaks internasional: `fn`, `struct`, `enum`, `let`, `let mut`, `const`,
  `if`/`else`, `while`, `for`, `return`, `break`, `continue`,
  `true`/`false`, `void`, `*mut T`, `*const T`, `[T; N]`,
  `and`/`or`/`not`, komentar `//` dan `/* */`, cast `as`, `&mut`,
  `unsafe {}`/`unsafe fn` terbatas.
- Tipe `i64`, `u8`, `bool`, `usize`/`isize` (alias 64-bit), pointer mentah,
  array tetap, struct, enum C-like tanpa payload, dan `void`.
- Penegakan binding immutable (`let`/`const`) dan penolakan tulis melalui
  `*const T` dengan galat 95; pemeriksaan tipe `let`/penugasan (termasuk
  majemuk)/argumen/`return`/kondisi/operator/elemen dan jumlah elemen array
  literal/builtin, penolakan deklarasi ganda, serta pengetatan kompatibilitas
  (pelebaran aman `u8`/enum→`i64`, narrowing wajib cast `as`, validasi
  literal `u8` 0..255 dan varian enum, penolakan pembagian/modulo nol kode
  122).
- Operator logika short-circuit `and`/`&&`, `or`/`||`, `not`/`!`.
- `const` global compile-time, bounds check indeks array (keluar 134),
  layout struct natural, builtin stdlib minimal (`salin_memori`,
  `isi_memori`, `panjang_teks`, `teks_sama`, `tulis_semua`, `baca_semua`).
- Diagnostik berposisi per berkas dengan potongan baris + caret,
  `diharapkan`/`didapat`, dan `petunjuk`.
- Driver multi-berkas (`svarac a.svr b.svr ... -o out`): berkas digabung
  sebagai satu unit kompilasi, maks 1 MiB per berkas, posisi galat dipetakan
  ke berkas asal, duplikat lintas berkas ditolak (galat 118). Belum ada
  `import`/modul bahasa.
- Sumber kompilator modular: `compiler_native/utama.svr` + delapan modul di
  `compiler_native/modul/` (inti, lekser, urai, tipe, emitor, kode, elf,
  diagnostik) yang dikompilasi bersama; seed 0.10.0 dengan bukti
  `sha256(seed) == sha256(gen2) == sha256(gen3)`.
- Tooling instalasi `install.sh` (versi 0.10.0), `svara-fmt`
  (`alat/format.svr`), dan `docs/install.md`.

Belum diimplementasikan (tetap proposal/tunda; lihat
[../roadmap-1.0.md](../roadmap-1.0.md)):

- Slice/fat pointer `[]T`, `[]mut T`, tipe `str`; literal teks masih berupa
  pointer byte NUL-terminated.
- Tagged union/enum berpayload, generics, closure, modul/impor bahasa,
  `defer`, float.
- Copy-by-value aggregate, hidden sret ABI penuh.
- Gating `unsafe` untuk dereference/indeks/field pointer dan konversi
  implisit `*void` (saat ini `unsafe` hanya untuk cast pointer berbahaya dan
  pemanggilan `unsafe fn`).
- Type checker lengkap/umum.

## Indeks

| RFC | Judul | Status |
|---|---|---|
| [RFC-001](RFC-001-language-charter.md) | Language Charter | Proposal / Draft; sebagian prinsip diadopsi pada irisan 0.8.0/0.9.0/0.10.0 |
| [RFC-002](RFC-002-value-and-memory-model.md) | Value and Memory Model | Proposal / Draft; sebagian kecil diadopsi pada irisan 0.8.0/0.9.0/0.10.0 |
| [RFC-003](RFC-003-type-system-and-error-representation.md) | Type System & Error Representation | Proposal / Draft; subset tipe dan diagnostik 0.10.0 diimplementasikan |
| [RFC-004](RFC-004-syntax-and-grammar.md) | Syntax & Grammar | Proposal / Draft; subset sintaks 0.8.0–0.10.0 diimplementasikan |
| [RFC-005](RFC-005-bootstrap-and-migration.md) | Bootstrap & Migration | Sebagian diimplementasikan: migrasi 0.8.0, rotasi 0.9.0/0.10.0, dan sumber modular selesai; detail proposal tetap draft |
| [RFC-006](RFC-006-compiler-evolution.md) | Compiler Evolution | Proposal / Draft; codegen langsung dan sumber modular dipertahankan di 0.10.0 |
| [RFC-007](RFC-007-core-library.md) | Core Library | Proposal / Draft; builtin compiler + stdlib minimal tersedia, pustaka modul/impor belum |
| [RFC-008](RFC-008-decision-record.md) | Decision Record (Prioritas A/B) | Proposal / Draft; sebagian rekomendasi diadopsi di 0.8.0/0.9.0/0.10.0, keputusan lain belum final |
| [RFC-009](RFC-009-implementation-plan.md) | Implementation Plan | Proposal / Draft; sebagian fase dijalankan untuk irisan 0.8.0–0.10.0, sisanya belum |
| [RFC-010](RFC-010-installation-and-distribution.md) | Installation & Distribution | Tooling instalasi diimplementasikan; roadmap distribusi masih proposal |

## Urutan baca

1. RFC-001 (batas & prinsip)
2. RFC-002 (memori/nilai/unsafe/ABI)
3. RFC-003 (tipe & error konkret)
4. RFC-004 (sintaks)
5. RFC-005 (bootstrap/migrasi/seed)
6. RFC-006 (evolusi compiler)
7. RFC-007 (core library)
8. RFC-008 (rekomendasi keputusan A/B)
9. RFC-009 (rencana eksekusi)
10. RFC-010 (instalasi & distribusi)

## Open Questions prioritas

**Blokir RFC-003/RFC-004 (Prioritas A):**
- O1.8/OQ-E5: enum konkret masuk 0.8?
- OQ-A1: passing/return aggregate & fat pointer ABI internal.
- OQ-SL1/OQ-T5: mutability slice.
- OQ-SL3/OQ-T9/OQ-T10: coercion literal string / array decay.

**Blokir RFC-004 (Prioritas B):**
- OQ-U1: granularitas `unsafe` (termasuk gating deref/indeks/field pointer).
- OQ-PTR4: sintaks address-of.
- OQ-B2/OQ-SY3: model mutability binding (sebagian sudah dipakai:
  `let`/`let mut`/`const`).
- OQ-M2: `defer`.

**Bootstrap (Prioritas A implementasi desain):**
- O1.7/OQ-MIG1: bentuk artefak transisi (migrasi sintaks 0.8.0 sudah
  dijalankan dan seed sudah dirotasi 0.8.0, 0.9.0, dan 0.10.0).

## Status gate

- [x] RFC-001..007 draf
- [x] RFC-008 decision record draf
- [x] RFC-009 implementation plan draf
- [x] RFC-010 tooling instalasi
- [x] Irisan sintaks/semantik 0.8.0 diimplementasikan dan diuji bootstrap
- [x] Seed 0.8.0 dirotasi dan fixpoint terverifikasi
- [x] Pematangan 0.9.0 (enum C-like, `const` compile-time, cast/`unsafe`
      terbatas, bounds check, layout natural, stdlib minimal, seed 0.9.0)
- [x] Pematangan 0.10.0 (pengetatan tipe, diagnostik berposisi, driver
      multi-berkas tahap awal, sumber modular, seed 0.10.0)
- [ ] Seluruh keputusan Prioritas A/B disetujui
- [ ] RFC-003/004 difinalkan untuk sisa fitur (slice/`str`, tagged union,
      copy-by-value/sret, dll.)
- [ ] RFC-005 jalur bootstrap final untuk sisa proposal
- [ ] Implementasi fitur proposal yang belum tersedia
