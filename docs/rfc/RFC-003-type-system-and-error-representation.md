# RFC-003 — Type System and Error Representation

| Field | Value |
|---|---|
| RFC | 003 |
| Title | Type System and Error Representation |
| Status | **Historical proposal / draft; type subset partly adopted through 0.13.0** |
| Draft date | 2026-12-16 |
| Depends on | RFC-001, RFC-002 |
| Affects | RFC-006, RFC-007 |

> **Implementation note (0.13.0):** Implemented types: `i64`, `u8`, `bool`, `void`, `usize`/`isize` (64-bit aliases), `*T`/`*mut T`/`*const T`, fixed arrays `[T; N]` (including zero-length arrays), structs (including empty structs), C-like enums. No slices/`str`, tagged unions, floats, generics, traits, or function types, and no aggregate equality/ordering. Type rules include safe `u8`/enum widening to `i64`, integer arithmetic promotion to `i64`, `u8` narrowing/wrapping on cast/storage/compound assignment, explicit narrowing casts, exact numeric literal bounds (error 125), compile-time shift bounds (error 126) with runtime masking, literal/operator/argument/return/condition checks, constant division diagnostics (102/122/123), runtime division traps (exit 136), missing-return validation (error 124), entry/namespace validation, complete first-phase `unsafe` gating including pointer arithmetic/comparisons, address-of, and raw-pointer I/O/string builtin roles, and positioned English diagnostics with expected/found/hint. It is not a full general type checker yet. See [../types.md](../types.md), [../safety.md](../safety.md), and [../diagnostics.md](../diagnostics.md).

## 1. Summary

RFC-003 proposes the type catalog and error representation for the redesigned language, focusing on simple static types, explicit conversions, and concrete error values rather than generics.

## 2. Goals

- Simple, predictable static typing with explicit layouts.
- C-like enums for domain error codes.
- Explicit casts with narrow rules.
- Safe/unsafe consistency with RFC-002.
- Concrete non-generic error/result representation.
- Implementable in a small self-hosted compiler.

## 3. Non-goals (initial)

- Generics, traits, type classes, dependent types, subtyping.
- Full inference/type reconstruction; local inference only.
- Ownership/borrowing in the type system.
- Full C type system compatibility.
- Rich compiler error recovery (single clear diagnostics initially).

## 4. Type system principles

- Static, nominal for structs/enums, explicit conversions.
- No implicit conversions that can silently lose information.
- Pointers are explicit and can be null unless non-null wrapper later.
- Every type has deterministic size/alignment for the target.
- Types are known at compile time; runtime type tags not used for safe values.

## 5. Type catalog (proposal)

### Primitives

- Fixed-width signed/unsigned integers (candidate set includes `i8..i64`, `u8..u64`), `bool`, `usize`/`isize` (pointer-sized; on x86-64 aliases/width 64).
- `void` for no-return/no-value.
- Char/string proposal: `u8` bytes, `char`/`str` as later additions; final char representation was open.

### Pointers

- `*mut T`, `*const T`; plus `*T` shorthand considered.
- Nullability inherent; dereference in unsafe domain.
- Fat pointers/views (`[]T`, `[]mut T`, `str`) `{ptr, len}` with `len: usize`.

### Arrays

- Fixed `[T; N]` (contiguous aggregate).
- The current implementation accepts only `[T; N]`; prefix-style array syntax is not accepted.

### Structs

- Field names unique, deterministic natural layout, explicit type each field.

### Slices and `str` views

- `[]T` read-only view, `[]mut T` mutable view, `str` UTF-8 view.
- Not owning; bounds-checked safe indexing.

### Function types and never

- Function pointers/first-class functions were discussed but deferred; closures not in initial scope.
- "Never"/noreturn type discussed as future.

## 6. Type compatibility and assignability (proposal)

- Assignment/arguments/returns require exact type or defined safe widening.
- Safe widening proposed: `u8 -> i64` (and other widening integer rules if more widths exist); no implicit narrowing; no `bool`/integer implicit conversion.
- Enum types nominal: different enums incompatible without explicit cast; enum -> integer allowed in defined contexts.
- Arrays/structs nominal or structural for same-shaped arrays? Implementation currently compares array length + element type, structs/enums by identity.
- Views: `[]mut T -> []T` safe weakening; no implicit array decay to slice.

## 7. Casts (proposal)

- Explicit `as` casts for numeric conversions (including narrowing).
- Pointer<->integer and cross-pointer casts are unsafe/require `unsafe`.
- Casts between unrelated aggregate types are invalid.
- No implicit conversion of string literal to raw pointer in the proposal (RFC-008 D-A5), although current implementation treats string literals as `*const u8` C-style pointers as a minimal subset.

## 8. Type inference (proposal)

- Local variables may infer type from initializer.
- Function signatures should be explicit in final language; early compiler inferred signatures, later compiler requires parameter types.
- Constant expressions and array lengths evaluated at compile time.

## 9. Error representation (proposal)

Error strategy considered: integer error codes, concrete error structs, tagged unions, generic `Result<T,E>`.

Recommendation: concrete non-generic result/error structs for the initial subset, e.g.:

```text
struct Error { code: i32 }
struct IoResult { value: usize, err: Error }
```

- `code == 0` means success.
- Domain-specific result structs without generics.
- Tagged unions with payload (e.g., `enum OptionI32 { Some(i32), None }`) deferred until match/layout/ABI are designed.
- Generic `Result<T,E>` deferred until generics exist.
- Current compiler implements C-like enums without payload and integer/error-code style builtins; no standard Result type yet.

## 10. Open questions (historical)

- Exact integer width set (`i8..i64`, `u8..u64`) and overflow semantics.
- `usize/isize` semantics vs aliases (current implementation: 64-bit aliases of `i64`).
- Char/string types and UTF-8 validation model.
- Whether `[]T` view syntax and fat-pointer layout are adopted.
- Trait/generic plans (deferred).
- Error struct vs tagged union vs generic Result finalization.
- Function pointer/first-class function support timing.
