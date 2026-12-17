# RFC-003 — Type System & Error Representation

| Bidang | Isi |
|---|---|
| RFC | 003 |
| Judul | Type System & Error Representation |
| Status | **Proposal / Draft; subset tipe 0.8.0 diimplementasikan** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001 (Language Charter), RFC-002 (Value and Memory Model) |
| Mempengaruhi | RFC-004 (Syntax & Grammar), RFC-005 (Bootstrap & Migration), RFC-006 (Compiler Evolution), RFC-007 (Core Library) |

> **Catatan implementasi 0.10.0:** dokumen ini tetap proposal desain. Tipe yang sudah diimplementasikan: `i64`, `u8`, `bool`, `usize`/`isize` (alias 64-bit), `*mut T`, `*const T`, `[T; N]`, `struct`, enum C-like, `void`, dengan cast `as`, pelebaran aman/narrowing eksplisit, validasi literal/operator, penolakan div/mod nol, diagnostik berposisi dengan `diharapkan`/`didapat`/`petunjuk`, dan pemeriksaan tipe per-konteks yang diperketat (bukan type checker umum penuh); slice/`str` dan tagged union belum tersedia. Lihat [svara-core.md](../../native/svara-core.md).

## 1. Ringkasan

RFC ini mendefinisikan proposal type system Svara 0.8 yang statis, eksplisit, dan dapat di-bootstrap pada compiler monolitik saat ini. RFC ini juga memilih **model error representation konkret** untuk 0.8 (tanpa generics), dengan batasan layout/ABI deterministik.

Fokus 0.8: tipe primitif fixed-width, pointer, array tetap, struct, slice/str view, `usize/isize`, dan error konkret. Bukan 0.8: generics, trait, ownership types, `Result<T,E>` generik, float (proposal tunda), enum generik penuh.

## 2. Tujuan

- Menetapkan himpunan tipe 0.8 yang cukup untuk systems programming dasar dan self-hosting.
- Menentukan aturan assignability, cast, inferensi lokal terbatas, dan kompatibilitas tipe.
- Menentukan representasi error konkret yang bisa dipetakan dari syscall errno.
- Menjaga layout/ABI deterministik (Linux x86-64 anchor).
- Menjaga implementabilitas pada compiler Svara saat ini (tanpa generics/IR baru).

## 3. Non-goal

- Generics/monomorphization.
- `Option<T>`, `Result<T,E>` generik.
- Trait/interface/dispatch.
- Ownership/borrow types (`&T` aman ala Rust).
- Union C otomatis dengan akses safe tak bertag.
- Reflection/runtime type info.
- Float (`f32/f64`) untuk 0.8 (ditunda; lihat OQ-T1).

## 4. Prinsip type system

1. **Static typing**: setiap ekspresi punya tipe yang diketahui saat kompilasi.
2. **No implicit narrowing/widening surprise**: konversi integer/pointer eksplisit.
3. **Layout transparency**: ukuran/alignment tipe dapat dijelaskan.
4. **Bootstrap-friendly**: fitur tipe baru harus bisa di-typecheck/codegen dengan struktur compiler sekarang.
5. **Safe by default**: type system mencegah operasi memory-unsafe di safe code; unsafe boundary tetap eksplisit (RFC-002).

## 5. Katalog tipe 0.8 (proposal)

### 5.1 Tipe primitif

| Tipe | Ukuran | Alignment (proposal x86-64) | Catatan |
|---|---:|---:|---|
| `i8` | 1 | 1 | signed two's complement |
| `i16` | 2 | 2 | signed |
| `i32` | 4 | 4 | signed |
| `i64` | 8 | 8 | signed |
| `u8` | 1 | 1 | unsigned / byte |
| `u16` | 2 | 2 | unsigned |
| `u32` | 4 | 4 | unsigned |
| `u64` | 8 | 8 | unsigned |
| `bool` | 1 | 1 | nilai `true`/`false`; representasi 0/1 |
| `usize` | 8 (x86-64 anchor) | 8 | ukuran/index/panjang; pointer-sized unsigned |
| `isize` | 8 (x86-64 anchor) | 8 | pointer-sized signed (offset/diff) |

Catatan:
- Integer two's complement (proposal normatif).
- `bool` bukan integer; tidak ada implicit `bool <-> int`.
- `char` Unicode scalar **ditunda** (OQ-T2). Untuk 0.8, gunakan `u8` untuk byte dan `str` untuk UTF-8 text view.

**OQ-T1:** Float `f32/f64` tunda 0.8? (rekomendasi: tunda.)
**OQ-T2:** `char` (Unicode scalar) masuk 0.8 atau tunda? (rekomendasi: tunda; hindari kebingungan byte vs rune.)
**OQ-T3:** Apakah `usize/isize` wajib 0.8? (rekomendasi: ya, untuk index/len/ABI interop.)

### 5.2 Pointer

| Tipe | Makna | Ukuran/alignment x86-64 |
|---|---|---:|
| `*mut T` | raw mutable pointer | 8/8 |
| `*const T` | raw const pointer | 8/8 |

Aturan (selaras RFC-002):
- Dereference unsafe.
- `*mut T` dapat di-coerce ke `*const T` secara safe (weakening).
- `*const T` ke `*mut T` butuh unsafe cast.
- Null adalah nilai pointer valid.

### 5.3 Array tetap

- Bentuk: `[T; N]` (sintaks ilustratif; final RFC-004) atau bentuk setara.
- `N` adalah compile-time constant expression bertipe `usize` (atau integer compile-time yang bisa dikonversi secara eksplisit ke `usize` — detail OQ-T4).
- Ukuran: `N * sizeof(T)`; alignment: `alignof(T)`.

**OQ-T4:** Tipe `N` array wajib `usize` atau boleh integer literal compile-time yang compatible?

### 5.4 Struct

- Aggregate bernama dengan field bertipe statis.
- Layout default: sequential, natural alignment, deterministic (RFC-002).
- Dua struct dengan field sama tetap tipe berbeda (nominal typing).

### 5.5 Slice dan `str` (view)

| Tipe | Makna | Layout konseptual |
|---|---|---|
| `[]T` | view elemen `T` | `{ ptr: *const T, len: usize }` |
| `[]mut T` (kandidat) | mutable view elemen `T` | `{ ptr: *mut T, len: usize }` |
| `str` | UTF-8 text view | `{ ptr: *const u8, len: usize }` |

Rekomendasi proposal:
- Gunakan **dua bentuk slice**: `[]T` (read-only view) dan `[]mut T` (mutable view), agar mutability tidak hilang dari tipe.
- `str` adalah view UTF-8 immutable.
- `str` bukan alias nominal dari `[]u8`; konversi butuh operasi eksplisit (validasi/unsafe assertion sesuai RFC-002).

**OQ-T5 (blokir):** Mutability slice final (`[]T`/`[]mut T` vs bentuk lain).
**OQ-T6:** Apakah `str` boleh di-index per byte secara safe? (rekomendasi: tidak ada indexing byte implisit; sediakan API bytes/as_bytes.)

### 5.6 Tipe fungsi

- Tipe fungsi pointer eksplisit untuk callback low-level (mis. `fn(i32) -> i32` sebagai pointer type, sintaks ilustratif).
- Bukan closure, bukan fat pointer closure.
- Callable item normal adalah fungsi bernama.

**OQ-T7:** Apakah function pointer masuk 0.8? (berguna untuk callback/syscall wrappers; biaya codegen rendah-menengah.)

### 5.7 Tipe “never” / “noreturn”

- Kandidat: `!` atau `never` untuk fungsi yang tidak kembali (`exit`, infinite loop terdefinisi).
- Dapat ditunda jika codegen control-flow belum membutuhkannya.

**OQ-T8:** Apakah `never` masuk 0.8? (rekomendasi: tunda; gunakan return convention biasa.)

## 6. Type compatibility dan assignability

### 6.1 Aturan dasar

Suatu nilai tipe `S` dapat di-assign ke lokasi tipe `T` jika:
- `S` dan `T` adalah tipe yang sama; atau
- ada coercion aman yang diizinkan spec secara eksplisit.

### 6.2 Coercion aman yang diusulkan (terbatas)

| Dari | Ke | Safe? | Catatan |
|---|---|---:|---|
| `*mut T` | `*const T` | Ya | weakening |
| `&mut location` | `*mut T` | Ya | address-of mutable |
| `&location` | `*const T` | Ya | address-of |
| literal string | `str` | Ya | jika UTF-8 valid |
| literal string | `[]u8` | Mungkin (OQ) | dapat membingungkan text/bytes; rekomendasi: tidak implisit, pakai `.as_bytes()`/coercion eksplisit |
| literal string | `*const u8` | Mungkin (OQ) | berguna untuk C interop, tapi melemahkan batas slice/pointer; rekomendasi: eksplisit |
| integer literal | tipe integer target | Ya, jika dalam range dan konteks compile-time | contoh: `0` ke `u8` |
| array `[T;N]` | `[]T` | Mungkin (OQ) | decay/borrow view; perlu aturan address-of |

**OQ-T9:** Apakah literal string boleh implicitly coerce ke `*const u8`? (rekomendasi: **tidak**; butuh `.as_ptr()`/`.cstr()` eksplisit.)
**OQ-T10:** Apakah array boleh implicitly decay ke slice? (rekomendasi: tunda/eksplisit agar tidak menyembunyikan address-of.)

### 6.3 Tidak ada implicit conversion berikut

- Antar integer berbeda width/signedness.
- `bool` <-> integer.
- Pointer <-> integer.
- `[]u8` <-> `str`.
- `*const T` -> `*mut T`.
- Antar struct nominal berbeda.

## 7. Casts

### 7.1 Cast numerik eksplisit

Proposal: `as`-like cast eksplisit (sintaks RFC-004), dengan aturan:

| Cast | Aturan proposal |
|---|---|
| integer kecil -> besar signed/unsigned | sign/zero extension sesuai signedness sumber |
| integer besar -> kecil | truncation |
| signed <-> unsigned same width | bit reinterpretation |
| `usize/isize` <-> integer fixed-width | mengikuti ukuran pointer target |
| integer <-> pointer | hanya unsafe (atau unsafe context) |

**OQ-T11:** Apakah truncation integer implicit dilarang tetapi explicit `as` diizinkan di safe code? (rekomendasi: ya, explicit `as` safe tetapi lossy; lint tool bisa warning.)

### 7.2 Cast pointer (unsafe)

Unsafe casts (RFC-002): pointer<->integer, `*const T`->`*mut T`, pointer type punning.

## 8. Inferensi tipe

Proposal 0.8:
- Inferensi lokal terbatas untuk binding dengan initializer yang tipenya jelas.
- Parameter fungsi wajib anotasi tipe.
- Return type fungsi wajib eksplisit (rekomendasi awal).
- Literal integer tanpa suffix: infer ke konteks yang diharapkan; default `i64` jika tak ada konteks (OQ-T12).
- Tidak ada inferensi generic (karena tidak ada generics).

**OQ-T12:** Default integer literal (`i64` vs `i32` vs context-only). Rekomendasi: context-first, fallback `i64` pada 0.8 untuk kompatibilitas mental aritmetika.

## 9. Error Representation (keputusan proposal RFC-003)

### 9.1 Batasan (dari RFC-002)

- 0.8 MUST NOT bergantung pada `Result<T,E>` generik.
- Error representation harus konkret, representable tanpa generics.
- Layout/ABI error value deterministik.
- Harus mudah dipetakan dari syscall errno.

### 9.2 Kandidat yang dibandingkan

| Kandidat | Bentuk | Pro | Kontra | Bootstrap/cost |
|---|---|---|---|---|
| **A. Integer error code** | `u16`/`i32`/`isize` | Paling sederhana; ABI trivial; mapping errno langsung; no layout baru | Minim konteks; mudah tercampur nilai lain | Sangat rendah |
| **B. Struct error konkret** | `struct Error { code: i32 }` | Ada ruang metadata terbatas; nominal | Sedikit lebih berat; metadata sering butuh string/alloc | Rendah |
| **C. Tagged union konkret** | enum/tagged union `Error { Io(i32), Parse(ParseError), ... }` | Ekspresif; domain jelas | Butuh tagged union/enum layout + match codegen | Menengah-tinggi |
| **D. `Result<T,E>` generik** | generik | Ergonomis | Butuh generics + layout + ABI kompleks | Tinggi (ditolak 0.8) |

### 9.3 Rekomendasi proposal

**Pilih A sebagai dasar 0.8, dengan jalur evolusi ke C/B.**

Konkret:
- Definisikan alias tipe/konvensi `ErrorCode` (nominal alias atau `struct Error { code: i32 }` tanpa payload dinamis).
- Bentuk minimal:

```text
// Ilustratif (sintaks final RFC-004)
struct Error {
    code: i32
}
```

- `code == 0` berarti OK (konvensi), atau gunakan out-of-band convention; pilih satu secara eksplisit di RFC-003 final.
- Syscall wrapper mengembalikan `Error`/`i32` langsung dari errno negatif yang dinormalisasi.
- Fungsi yang bisa gagal mengembalikan struct konkret:

```text
// Ilustratif: pola out parameter / return pair konkret (bukan generic Result)
struct IoResultUsize {
    ok: bool
    value: usize
    err: Error
}
```

Atau (alternatif setara yang lebih murah):

```text
struct SysResult {
    value: isize   // >=0 success, <0 -errno
    err: i32
}
```

**Namun** bentuk return ganda/struct result harus dipilih satu agar tidak ad-hoc. 

### 9.4 Rekomendasi konkret yang lebih tegas

Untuk 0.8, rekomendasi:

1. **ErrorCode = `i32`** (konvensi errno Linux; kompatibel Syscall ABI).
2. **Struct `Error` nominal** dengan field `code: i32` (memberi identitas tipe, tetap ABI-trivial).
3. **Tipe result konkret per domain** (manual, no generic), contoh:
   - `struct ReadResult { value: usize, err: Error }`
   - `struct OpenResult { value: i32, err: Error }`
4. Konvensi: `err.code == 0` = sukses. `value` hanya bermakna bila sukses (kontrak API; type system 0.8 belum bisa enforce).
5. Helper safe API SHOULD mengemas pola ini konsisten.

Ini tidak elegan seperti `Result<T,E>`, tapi:
- bisa diimplementasikan sekarang;
- ABI jelas (struct sequential);
- mudah di-bootstrap;
- mudah dimigrasikan ke tagged union/Result generik nanti (RFC pasca-0.8).

**OQ-E2:** Pilih pola error konkret final: integer code saja vs `struct Error` vs pair struct per fungsi.
**OQ-E3:** Konvensi sukses: `err.code == 0` atau `ok: bool`?
**OQ-E4:** Apakah 0.8 memperkenalkan tagged union konkret terbatas untuk error? (terkait O1.8; jika ya, bisa jadi `union` bertag manual + tag enum sederhana.)

## 10. Enum/tagged union (keputusan prioritas A)

### 10.1 Masalah

Enum berguna untuk error/ADT, tapi codegen + layout + match + bootstrap cost nyata.

### 10.2 Proposal

- **Enum sederhana tanpa payload** (C-like, tag integer tetap): **kandidat masuk 0.8** (biaya rendah).
- **Tagged union dengan payload**: **tunda 0.8** kecuali dibutuhkan oleh error model; evaluasi di RFC-003 final.

Rekomendasi:
- Masukkan enum C-like tanpa payload (mis. `enum Color { Red, Green }`) jika waktu desain memungkinkan.
- Jangan masukkan tagged union payload generik/kompleks.
- Error model 0.8 tetap pakai `struct Error { code: i32 }` + result struct konkret.

**OQ-E5 (Prioritas A / O1.8):** Enum tanpa payload masuk 0.8? Tagged union payload masuk 0.8?

## 11. Layout & ABI (ringkas, melengkapi RFC-002)

### 11.1 sizeof/alignof (proposal x86-64)

| Tipe | sizeof | alignof |
|---|---:|---:|
| `i8/u8/bool` | 1 | 1 |
| `i16/u16` | 2 | 2 |
| `i32/u32` | 4 | 4 |
| `i64/u64/isize/usize/*T` | 8 | 8 |
| `[T;N]` | `N*sizeof(T)` | `alignof(T)` |
| `[]T`/`str` | 16 | 8 | dua field pointer-sized |
| `struct` | jumlah field + padding | max alignof(field) |

### 11.2 Passing Svara internal ABI (proposal awal)

- Scalar: register kelas integer (System V) lalu stack.
- Fat pointer (`[]T`, `str`): dua scalar (ptr,len), dipassing sebagai dua argumen register/stack sesuai urutan.
- Struct <= 16 byte: **OQ-A1** (rekomendasi: bisa lewat 2 register jika layout cocok, tapi default aman = by hidden pointer / memory untuk simplifikasi compiler 0.8).
- Struct > 16 byte: by pointer/hidden copy (proposal).
- Return struct: hidden out pointer (sret) untuk simplifikasi awal.

**OQ-A1 (blokir):** Struct passing/return final untuk 0.8.

## 12. Dampak ke compiler 0.7.0

| Area | Dampak |
|---|---|
| Type table | Tambah integer widths, `usize/isize`, slice fat type, function pointer, enum tag (jika ada) |
| Parser/AST | Sintaks tipe baru, cast, struct literal tetap, kemungkinan enum |
| Type checker | Assignability/coercion matrix, integer literal context, cast rules, error struct conventions |
| Codegen | Integer width ops, sign/zero extension, fat pointer layout, aggregate passing, call ABI |
| Tests | Migrasi tipe `i64/u8/bool/*T` lama ke model baru; tambah negatif untuk implicit cast |

## 13. Kriteria penerimaan RFC-003

- Katalog tipe 0.8 final (masuk/tunda) disetujui.
- Aturan coercion/cast disetujui.
- Model error konkret disetujui (A/B/C + konvensi).
- Keputusan enum konkret (none/C-like/tagged) disetujui.
- ABI passing aggregate/fat pointer disetujui.
- Rencana migrasi compiler/tes/stdlib terdokumentasi.

## 14. Open Questions

- OQ-T1 Float tunda 0.8?
- OQ-T2 `char` tunda 0.8?
- OQ-T3 `usize/isize` wajib 0.8?
- OQ-T4 Tipe panjang array.
- OQ-T5 Mutability slice final.
- OQ-T6 Indexing `str` per byte.
- OQ-T7 Function pointer masuk 0.8?
- OQ-T8 `never` masuk 0.8?
- OQ-T9 Literal string coerce ke `*const u8`?
- OQ-T10 Array decay ke slice?
- OQ-T11 `as` lossy di safe code?
- OQ-T12 Default integer literal.
- OQ-E2 Bentuk error konkret final.
- OQ-E3 Konvensi sukses error.
- OQ-E4 Tagged union konkret untuk error?
- OQ-E5/O1.8 Enum masuk 0.8?
- OQ-A1 Struct passing/return ABI.

## 15. Ringkasan rekomendasi

| Topik | Rekomendasi |
|---|---|
| Integer | `i8..i64`, `u8..u64` masuk 0.8 |
| `usize/isize` | Masuk 0.8 |
| Float | Tunda |
| `char` | Tunda |
| Pointer | `*mut T` / `*const T` |
| Slice | `[]T` read-only + `[]mut T` mutable, fat pointer |
| `str` | View UTF-8 immutable, terpisah dari `[]u8` |
| Error | `struct Error { code: i32 }` + result struct konkret per domain (tanpa generic) |
| Enum | C-like tanpa payload: kandidat kecil; tagged union payload: tunda |
| Cast | Eksplisit; no implicit narrowing |
| ABI aggregate | Mulai sederhana (hidden pointer/sret) jika perlu, normatifkan |

*Dokumen ini adalah proposal desain; status implementasi irisan 0.8.0 dicatat di [svara-core.md](../../native/svara-core.md).*
