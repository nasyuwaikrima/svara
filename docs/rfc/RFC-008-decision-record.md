# RFC-008 — Decision Record (Priority A/B)

| Field | Value |
|---|---|
| RFC | 008 |
| Title | Decision Record (Priority A/B) |
| Status | **Historical proposal / decision record; partly adopted through 0.13.0** |
| Draft date | 2026-12-16 |
| Depends on | RFC-001..007 |
| Affects | Finalization of RFC-003, RFC-004, RFC-005 |

> **Implementation note (0.13.0):** This remains a proposal/decision record. Adopted through 0.13.0: `let`/`let mut`/`const`, `*mut`/`*const`, short-circuit logic, C-like enums without payload, `&`/`&mut`, `unsafe` gating for pointer casts, pointer dereference/index/field access, pointer arithmetic/comparisons, address-of, low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), raw-pointer I/O/string builtin roles (`print` with pointer, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`), and `unsafe fn` calls; unsigned pointer ordering; fixed-array bounds checks including zero-length arrays; natural struct layout; aggregate copy-by-value bindings/assignment/arguments/returns with an internal hidden-sret convention; integer promotion/u8 wrapping/division traps; exact numeric literal/shift rules; missing-return checks; entry/namespace validation; checked compiler resources/output I/O; positioned English diagnostics; multi-file compilation without language imports/modules; modular compiler source. Still pending/not implemented: slices/`str`, tagged unions with payload, `defer`, safe `str`/slice wrappers, aliasing/lifetime model, C/System V aggregate ABI compatibility, aggregate equality, and exhaustive aggregate-shape conformance. See [../syntax.md](../syntax.md), [../safety.md](../safety.md), and [../roadmap-1.0.md](../roadmap-1.0.md).

## 1. Purpose

Summarize default recommendations for Priority A/B open questions so RFC-003/004 could be finalized. All items were *Proposed* until accepted.

## 2. Decision summary (proposed)

| ID | Topic | Default recommendation | Status |
|---|---|---|---|
| D-A1 | Concrete enum | C-like enum without payload in initial scope; tagged union payload deferred | Proposed |
| D-A2 | Slice mutability | `[]T` read-only view, `[]mut T` mutable view | Proposed |
| D-A3 | Fat pointer ABI | `str`/`[]T`/`[]mut T` = `{ptr, len}` (two pointer-sized scalars) | Proposed |
| D-A4 | Aggregate passing/return | Scalars/fat pointers via registers/stack; struct/array return via hidden sret pointer | Proposed |
| D-A5 | String literal | Default `str` (UTF-8), no implicit coercion to `*const u8` or `[]u8`; explicit API conversion | Proposed |
| D-A6 | Array decay | No implicit decay `[T;N] -> []T`; explicit operation required | Proposed |
| D-B1 | `unsafe` | `unsafe {}` block + `unsafe fn` (call-site unsafe); body of `unsafe fn` not automatically unsafe | Proposed |
| D-B2 | Address-of | `&x` yields `*const T`; `&mut x` yields `*mut T` (mutable location required) | Proposed |
| D-B3 | Binding mutability | `let` immutable, `let mut` mutable, `const` compile-time constant | Proposed |
| D-B4 | `defer` | Deferred from initial scope; manual cleanup | Proposed |
| D-C1 | Concrete error | `struct Error { code: i32 }` + concrete per-domain result structs; `code == 0` success | Proposed |
| D-C2 | `usize/isize` | Include in initial scope (`usize` for len/index/size) | Proposed |
| D-C3 | Float | Deferred | Proposed |
| D-C4 | Bounds check | Required for safe indexing; out-of-bounds abort/trap defined | Proposed |

## 3. Details and rationale

### D-A1 — C-like enum without payload

- Include simple enums only initially; no payload/tagged variants.
- Low compiler cost (integer tags), simple layout, useful for error/domain codes.
- Payload enum (`OptionI32`, etc.) deferred until layout/match/ABI design.

### D-A2 — Slice mutability

- `[]T`: read-only view `{ ptr: *const T, len: usize }`.
- `[]mut T`: mutable view `{ ptr: *mut T, len: usize }`.
- `str`: read-only UTF-8 view `{ ptr: *const u8, len: usize }`.
- Safe weakening `[]mut T -> []T` allowed; reverse not.

### D-A3 — Fat pointer ABI

- `str`/`[]T`/`[]mut T` represented as two pointer-sized scalars: `ptr`, then `len` (`usize`).
- Layout field order `{ptr, len}`, alignment 8 on x86-64.
- Simple, common, easy codegen; matches scalar passing classes.

### D-A4 — Aggregate passing/returning

Conservative initial internal ABI:

| Type | Passing | Return |
|---|---|---|
| scalar (int/bool/pointer) | register/stack scalar | register (`rax`) |
| fat view (`str`/slices) | two scalars | two registers or sret (proposed two registers) |
| small struct/array | by value in stack/memory (simple) | hidden sret pointer |
| large struct/array | by pointer (caller provides address) | hidden sret pointer |

Open question: small/large threshold; initial recommendation: all struct/array return via sret and passing by memory except scalars/fat pointers.

### D-A5 — String literal coercion

- String literal default type `str` if valid UTF-8.
- Stored NUL-terminated in data section; `len` excludes NUL.
- No implicit coercion `str -> *const u8` or `str -> []u8`.
- Explicit conversion via API (`as_bytes()`, `as_ptr()` proposed).
- Rationale: avoid bytes/text/C-string confusion; make interop explicit.
- Note: current 0.13.0 compiler uses a minimal C-string-like model (`*const u8` string literal); `str`/slices are not implemented.

### D-A6 — No array decay

No implicit `[T;N] -> []T`; require explicit `a.as_slice()`/address operation. Keep address and lifetime visible; simpler type checker.

### D-B1 — `unsafe` granularity

- `unsafe { ... }` block marks unsafe operations inside.
- `unsafe fn` declares a function whose contract is not guaranteed safe; calling it requires an `unsafe` context.
- Current implementation treats the whole `unsafe fn` body as an unsafe context; call sites still require an `unsafe` context. The RFC's proposal that unsafe operations inside `unsafe fn` still need blocks remains an open design question.

### D-B2 — Address-of

- `&x` -> `*const T`.
- `&mut x` -> `*mut T`, only if `x`/location is mutable.
- Clear syntax, separates mutation permission.

### D-B3 — Binding mutability

- `let x = ...` immutable binding.
- `let mut x = ...` mutable binding.
- `const NAME: T = ...` compile-time constant value.
- Separates immutable runtime binding vs compile-time constant; replaces `var` idea from earlier draft.

### D-B4 — `defer`

Defer until later; manual cleanup is enough initially.

### D-C1 — Concrete error

- `struct Error { code: i32 }`; `code == 0` means success.
- Domain result structs (e.g., `struct IoResult { value: usize, err: Error }`).
- No generics initially.

### D-C2 — `usize/isize`

Include in initial scope; current implementation aliases both to 64-bit `i64`.

### D-C3 — Float

Deferred.

### D-C4 — Bounds check

Required for safe indexing. Out-of-bounds triggers abort/panic (current implementation exits with code 134). Unchecked access only through explicit unsafe API.

## 4. Impact on other RFCs

- RFC-003: finalize type subset + concrete error/enum.
- RFC-004: finalize `let`/`let mut`/`const`, `*mut`/`*const`, view syntax proposal, `&`/`&mut`, `unsafe`.
- RFC-005: migration mapping for old syntax to `let`/`let mut`/`const`.
- RFC-006: codegen fat pointers, sret structs, bounds checks.
- RFC-007: APIs for bytes/text/errors.

## 5. Points needing human decision (historical)

1. D-A4 aggregate ABI details/thresholds.
2. D-B1 whether `unsafe fn` body is automatically unsafe.
3. D-B3 whether to use `var` instead of `let mut` (recommendation: `let mut`/`let`/`const`; adopted).
4. D-A5 whether to allow implicit string-literal coercion to `*const u8` for C interop (recommendation: no).

## 6. Next steps (historical)

- Approve baseline and align RFC-003/004.
- Detail mechanical migration (RFC-005).
- Prepare RFC-009 design plan.
