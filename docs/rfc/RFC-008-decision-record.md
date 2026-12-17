# RFC-008 — Decision Record (Prioritas A/B)

| Bidang | Isi |
|---|---|
| RFC | 008 |
| Judul | Decision Record (Prioritas A/B) |
| Status | **Proposal / Draft; sebagian rekomendasi diadopsi di 0.8.0/0.9.0/0.10.0, keputusan lain belum final** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001..007 |
| Mempengaruhi | Finalisasi RFC-003, RFC-004, RFC-005 |

> **Catatan implementasi 0.10.0:** dokumen ini tetap proposal keputusan. Sebagian rekomendasi diadopsi pada 0.8.0 (`let`/`let mut`/`const`, `*mut`/`*const`, short-circuit), 0.9.0 (enum C-like tanpa payload, `&mut`, `unsafe` terbatas untuk cast/panggilan `unsafe fn`, bounds check array, layout natural), dan 0.10.0 (pengetatan tipe, diagnostik berposisi, driver multi-berkas tanpa impor/modul bahasa, sumber kompilator modular); slice/`str`, tagged union, copy-by-value/sret, gating `unsafe` untuk deref/indeks/field pointer, dan `usize` semantik penuh belum diputuskan/diimplementasikan. Lihat [svara-core.md](../../native/svara-core.md) dan [roadmap-1.0.md](../roadmap-1.0.md).

## 1. Tujuan

Dokumen ini merangkum **rekomendasi default** untuk Open Questions Prioritas A/B agar RFC-003/004 bisa diselesaikan. Setiap item berstatus *Proposed* sampai disetujui.

## 2. Ringkasan keputusan (proposed)

| ID | Topik | Rekomendasi default | Status |
|---|---|---|---|
| D-A1 | Enum konkret 0.8 | **Enum C-like tanpa payload masuk 0.8**; tagged union payload tunda | Proposed |
| D-A2 | Mutability slice | `[]T` = read-only view, `[]mut T` = mutable view | Proposed |
| D-A3 | Fat pointer ABI | `str/[]T/[]mut T` = `{ptr,len}` (2 pointer-sized scalar) | Proposed |
| D-A4 | Passing/return aggregate | Scalar+fat pointer via register/stack; struct/array return via hidden sret pointer (0.8 sederhana) | Proposed |
| D-A5 | Literal string | Default `str` (UTF-8). Tidak coerce implisit ke `*const u8`. Coerce ke `[]u8` hanya via API eksplisit (`as_bytes()`), bukan implisit | Proposed |
| D-A6 | Array decay | Tidak ada implicit decay `[T;N] -> []T`; butuh operasi eksplisit (`&arr`/`arr.as_slice()` rancangan API) | Proposed |
| D-B1 | `unsafe` | `unsafe {}` block + `unsafe fn` (call-site unsafe). Body `unsafe fn` bukan otomatis unsafe untuk semua ekspresi kecuali dalam block | Proposed |
| D-B2 | Address-of | `&x` menghasilkan `*const T`; `&mut x` menghasilkan `*mut T` (butuh lokasi mutable) | Proposed |
| D-B3 | Binding mutability | `let` immutable binding, `let mut` mutable binding, `const` compile-time constant | Proposed |
| D-B4 | `defer` | Tunda 0.8 (bisa ditambah 0.9); gunakan cleanup manual eksplisit | Proposed |
| D-C1 | Error konkret | `struct Error { code: i32 }` + result struct konkret per domain; `code==0` sukses | Proposed |
| D-C2 | `usize/isize` | Masuk 0.8 (`usize` untuk len/index/size) | Proposed |
| D-C3 | Float | Tunda 0.8 | Proposed |
| D-C4 | Bounds check | Wajib untuk indexing safe; OOB = panic/abort terdefinisi (abort sederhana 0.8) | Proposed |

## 3. Detail dan alasan

### D-A1 — Enum C-like tanpa payload masuk 0.8

**Keputusan proposed:** masuk 0.8 hanya untuk enum tanpa payload.

Contoh:

```text
enum IoErrorKind {
    NotFound,
    PermissionDenied,
    InvalidInput,
    Other,
}
```

**Alasan:**
- Biaya compiler rendah: tag integer tetap, layout sederhana.
- Berguna untuk error domain/kode yang terbaca.
- Tidak memaksa tagged union payload, match kompleks, atau generics.

**Dampak:**
- RFC-003: tambah representasi enum C-like.
- RFC-004: tambah sintaks enum sederhana.
- RFC-006: codegen tag integer.

**Ditunda:** tagged union payload (`enum OptionI32 { Some(i32), None }`) sampai layout/match/ABI didesain.

### D-A2 — Mutability slice

**Keputusan proposed:**
- `[]T` = read-only view `{ ptr: *const T, len: usize }`
- `[]mut T` = mutable view `{ ptr: *mut T, len: usize }`
- `str` = read-only UTF-8 view `{ ptr: *const u8, len: usize }`

**Alasan:**
- Mutability terlihat di tipe API.
- Konsisten dengan `*const T`/`*mut T`.
- Mencegah penulisan melalui slice read-only.

**Dampak:**
- Coercion `[]mut T -> []T` boleh safe (weakening). Sebaliknya tidak.
- API `read(fd, buf: []mut u8)` jelas.

### D-A3 — Fat pointer ABI

**Keputusan proposed:** `str`, `[]T`, `[]mut T` direpresentasikan sebagai 2 scalar pointer-sized:
- field 0: `ptr`
- field 1: `len` (`usize`)

Layout memory/argumen mengikuti urutan field, align 8 di x86-64.

**Alasan:**
- Sederhana, sudah umum, mudah codegen.
- Cocok dengan System V passing scalar.

### D-A4 — Passing/return aggregate (Svara internal ABI 0.8)

**Keputusan proposed (sederhana, bootstrap-friendly):**

| Tipe | Passing | Return |
|---|---|---|
| scalar (`int`, `bool`, pointer) | register/stack scalar | register (`rax`/sesuai kelas) |
| fat view (`str`, `[]T`, `[]mut T`) | dua scalar (ptr,len) | dua register (`rax`,`rdx`) atau sret (pilih satu; rekomendasi: dua register) |
| struct/array kecil | by value di stack/mem (sederhana) | via hidden sret pointer |
| struct/array besar | by pointer (caller menyediakan alamat) | via hidden sret pointer |

**Catatan:** ini area yang sengaja dibuat konservatif untuk 0.8 agar codegen compiler self-hosted sederhana. Optimasi passing register bisa datang setelah 0.8 dengan aturan versi ABI.

**OQ tersisa:** detail ambang “kecil/besar”; rekomendasi awal: semua struct/array by sret/by memory di 0.8 kecuali scalar/fat pointer.

### D-A5 — Literal string coercion

**Keputusan proposed:**
- Literal string default bertipe `str` jika valid UTF-8.
- Literal disimpan NUL-terminated di data section; `len` tidak termasuk NUL.
- **Tidak ada** coercion implisit `str -> *const u8`.
- **Tidak ada** coercion implisit `str -> []u8`.
- Konversi eksplisit melalui method/builtin API:
  - `s.as_bytes() -> []u8`
  - `s.as_ptr() -> *const u8` (NUL-terminated, untuk interop)

**Alasan:**
- Mencegah kebingungan bytes/text/C-string.
- Membuat boundary interop terlihat.

**Dampak:** RFC-007 perlu menyediakan helper; RFC-004 perlu sintaks method/call.

### D-A6 — Array decay

**Keputusan proposed:** tidak ada implicit decay.

```text
var a: [u8; 4] = [1,2,3,4];
var s: []u8 = a;           // ERROR
var s2: []u8 = a.as_slice(); // OK (eksplisit, bentuk API final nanti)
```

**Alasan:** address-of dan lifetime view harus terlihat; sederhana untuk type checker.

### D-B1 — Granularitas `unsafe`

**Keputusan proposed:**
- `unsafe { ... }` block: menandai operasi unsafe di dalam block.
- `unsafe fn f(...) { ... }`: fungsi yang kontraknya tidak bisa dijamin safe; call-site harus berada dalam `unsafe {}`.
- Body `unsafe fn` **tidak otomatis** membuat semua operasi unsafe; operasi unsafe tetap butuh `unsafe {}` di dalamnya (rekomendasi disiplin). 

**Catatan:** ini lebih ketat/verbose; bisa diperdebatkan. Alternatif: body unsafe fn dianggap unsafe. (Open untuk review.)

### D-B2 — Address-of

**Keputusan proposed:**
- `&x` -> `*const T`
- `&mut x` -> `*mut T` (hanya jika `x` mutable binding/lokasi mutable)

**Alasan:** jelas, familiar, memisahkan izin mutasi.

### D-B3 — Binding mutability

**Keputusan proposed:**
- `let x = ...` immutable binding.
- `let mut x = ...` mutable binding.
- `const NAME: T = ...` compile-time constant (nilai wajib compile-time).

**Alasan:** memisahkan immutable binding vs compile-time constant secara eksplisit (sesuai RFC-002).

**Dampak:** ini mengganti `var` dari contoh awal blueprint; tetapi lebih konsisten dengan model semantik yang disepakati.

### D-B4 — `defer`

**Keputusan proposed:** tunda 0.8.

**Alasan:** syntax/semantik control-flow tambahan; cleanup manual masih cukup untuk 0.8.

### D-C1 — Error konkret

**Keputusan proposed:**
- `struct Error { code: i32 }`
- `code == 0` = sukses.
- Domain result struct konkret:

```text
struct IoResult {
    value: usize,
    err: Error,
}
```

Tanpa generics.

### D-C2 — `usize/isize`

**Keputusan proposed:** masuk 0.8.

### D-C3 — Float

**Keputusan proposed:** tunda 0.8.

### D-C4 — Bounds check

**Keputusan proposed:** wajib untuk indexing safe. OOB memicu abort/panic non-recoverable (mekanisme sederhana 0.8). Unchecked access hanya lewat unsafe API eksplisit.

## 4. Dampak ke RFC lain

- **RFC-003**: dapat difinalkan untuk tipe 0.8 + error model + enum C-like.
- **RFC-004**: dapat difinalkan untuk sintaks `let/let mut/const`, `*mut/*const`, `[]T/[]mut T`, `&/&mut`, `unsafe`.
- **RFC-005**: mapping migrasi perlu mencakup `variabel->let mut` / `tetap->let/const` (perlu aturan).
- **RFC-006**: codegen fat pointer 2-register, sret struct, bounds check.
- **RFC-007**: API `as_bytes/as_ptr`, result structs.

## 5. Poin yang masih perlu keputusan manusia

1. D-A4 detail struct passing: semua struct via sret/stack di 0.8 (paling sederhana) vs optimasi small-struct.
2. D-B1: body `unsafe fn` auto-unsafe atau tetap butuh block unsafe.
3. D-B3: apakah `var` dipakai alih-alih `let mut`? (saya rekomendasikan `let mut/let/const`).
4. D-A5: apakah perlu coercion literal string ke `*const u8` untuk ergonomi C interop (saya rekomendasikan tidak).

## 6. Langkah berikutnya

- Jika keputusan ini disetujui sebagai baseline, update RFC-003/004 agar konsisten.
- Lanjut RFC-005 detail migrasi mekanis (mapping token/AST).
- Siapkan template RFC-009 "Implementation Plan" (tetap desain) hanya setelah RFC-005 disetujui.

*Dokumen ini adalah proposal; status implementasi 0.10.0 dicatat di [svara-core.md](../../native/svara-core.md).*
