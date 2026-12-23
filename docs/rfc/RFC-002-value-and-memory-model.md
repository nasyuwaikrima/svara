# RFC-002 — Value and Memory Model

| Field | Value |
|---|---|
| RFC | 002 |
| Title | Value and Memory Model |
| Status | **Historical proposal / draft; partially adopted in 0.8.0–0.13.0** |
| Draft date | 2026-12-16 |
| Depends on | RFC-001 |
| Affects | RFC-003, RFC-004, RFC-005, RFC-006, RFC-007 |

> **Implementation note (0.13.0):** Implemented today: raw pointers (`*mut`/`*const`), `let`/`let mut`/`const`, `*const` write rejection, `&`/`&mut`, `unsafe` gating for pointer casts, pointer dereference/index/field access, pointer arithmetic/comparisons, address-of, low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), raw-pointer I/O/string builtin roles (`print` with pointer, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`), and `unsafe fn` calls; unsigned pointer ordering; fixed-array bounds checks; natural aggregate layout; copy-by-value aggregate bindings, assignment, arguments, and returns with an internal hidden-sret convention; zero-length arrays and empty structs; exact numeric literal/shift rules; deterministic integer/division rules; missing-return checking; positioned diagnostics; multi-file driver (concatenated unit, no language imports/modules); checked compiler resources/output I/O; modular compiler source; and seed rotation evidence (`seed/SHA256`). Not implemented: `str`/slice, ownership/borrow checking, lifetime/aliasing safety, safe raw-pointer I/O/string wrappers, aggregate equality, or a C/System V ABI. See [../syntax.md](../syntax.md), [../safety.md](../safety.md), and [../roadmap-1.0.md](../roadmap-1.0.md).

## 1. Summary

RFC-002 proposes a manual, statically typed, explicit value and memory model:

- Values have explainable type and layout.
- Raw pointers are a systems primitive; dereference is meant to be `unsafe`.
- Safe-by-default means memory-unsafe operations need an explicit `unsafe` boundary; it does not mean the compiler proves absence of dangling/lifetime bugs.
- Bytes, UTF-8 text, and C-string interop are distinct concepts.
- ABI is split into Svara internal ABI, C ABI, and syscall ABI.
- No GC, RC, or ownership/borrow checker in the initial scope.

## 2. Goals and non-goals

Goals: define values, objects, locations, addresses, lifetime, validity; define auditable safe/unsafe rules; provide a data model for structs, arrays, slices, bytes, strings, pointers; stay implementable in a small self-hosted direct-codegen compiler.

Non-goals (initial): ownership/borrow checker, automatic GC/RC, fully automatic memory safety, generics/traits/closures/async/modules, multi-target ABI, complete UB catalog.

## 3. Working normative terms

- **Value**: typed contents that can be stored, copied, passed, or returned.
- **Location**: typed storage (local/global/field/element/allocation).
- **Object**: memory region holding a typed value for its lifetime.
- **Valid**: pointer/location refers to a live, aligned, initialized object within type bounds.
- **Safe operation**: operation requiring no manual unsafe contract for memory validity.
- **Unsafe operation**: allowed only in an `unsafe` context; programmer is responsible for its contract.
- **Contract violation**: unsafe contract violation; program behavior is incorrect by spec (runtime trap may diagnose it but is not a safety guarantee).

## 4. Value model (proposal)

| Category | Examples | Proposed semantics |
|---|---|---|
| Scalar | fixed-width int, `bool`, raw pointer | Copy-by-value (bitwise) |
| Aggregate | `[T; N]`, `struct` | Copy-by-value by fields/elements (logically); implementation may memcpy/registers |
| View/fat pointer | `[]u8`, `[]T`, `str` | Small `{ptr, len}` viewing other memory; does not own it |

- No GC-managed, RC-managed, or implicitly borrowed values.
- Assignment/passing/return default: copy-by-value.
- No destructors/drop/ownership move; no double-drop issue.
- Compiler may elide physical copies when observable behavior is unchanged.
- Open question: whether large aggregates remain copy-by-value in the language with tooling warnings (initial recommendation: yes).

### Equality/ordering (early proposal)

- Scalar equality defined for same type.
- Pointer equality compares addresses.
- Pointer ordering may be defined only within the same object/array; cross-object ordering unspecified.
- Aggregate equality not automatic unless decided by RFC-003.

## 5. Binding, mutability, and `const`

Separate concepts:

- **Immutable binding**: cannot be reassigned after initialization (runtime value allowed).
- **Mutable binding**: can be reassigned with compatible type/value.
- **Compile-time constant**: value known at compile time (needed for array lengths etc.).

Proposed keywords (later confirmed by RFC-008): `let` immutable, `let mut` mutable, `const` compile-time constant. Open questions included final keyword choice and minimum constant-expression subset.

## 6. Pointer model (proposal)

- `*mut T`: raw pointer allowing mutation through it.
- `*const T`: raw pointer with read-only access through it.
- Pointers are scalars: copy-by-value, nullable, comparable.
- No safe/borrowed reference types in initial scope.
- Address-of/lifetime: taking `&local` and returning it may create a dangling pointer; safe code may create such values, but dereferencing them dangerously belongs in `unsafe`. This is **not** a full memory-safety guarantee.
- Null is a valid pointer value; null check is safe; dereferencing null is a contract violation.
- Initial pointer mutability conversions: `*mut T` -> `*const T` safe; reverse or cross-type casts unsafe.

## 7. Safe / unsafe boundary (proposal)

Safe by default: memory-unsafe operations must not be possible in safe code without an explicit `unsafe` boundary. `unsafe` is an audit boundary, not "disable all checks"; basic type rules may still be checked inside `unsafe`.

Proposed safe operations: arithmetic/logic/comparison on valid typed values; assignment to valid mutable bindings; field/element access on valid values with safe bounds-checked indexing; calling safe functions; address-of a location; copying/passing/returning values; defined numeric casts; `*mut T` to `*const T`.

Proposed unsafe operations (minimum): dereferencing raw pointers; pointer arithmetic; unproven pointer/pointer casts; pointer/integer casts; creating slices/`str` from raw pointer + len without validation; calling `unsafe fn`/syscall/FFI; reading raw bytes as a typed value; raw memory-mapped I/O; inline asm (if ever added).

Programmer unsafe obligations: non-null on dereference; points to live object; proper alignment; initialized values; in-bounds access; mutability/aliasing contract; correct syscall/ABI contract.

Open questions: unsafe granularity (`unsafe {}`/`unsafe fn`), whether `unsafe fn` body is automatically unsafe or still needs blocks, and aliasing model.

## 8. Array, slice, bytes, `str`, string literals (proposal)

- Fixed array `[T; N]`: contiguous elements, compile-time `N`, element alignment, valid indexes `0 <= i < N`.
- Slice/view: fat pointer `{ptr, len}` (`len: usize`), does not own memory. Read-only vs mutable view syntax to be decided.
- Three distinct data concepts: `[]u8` bytes (not implicitly UTF-8 text), `str` (UTF-8-valid text), and C strings/pointers for interop.
- String literal stored as bytes in read-only data with trailing NUL for interop; literal length excludes NUL.
- Bounds checking: indexing on arrays/slices/str must be bounds-checked in safe code; out-of-bounds must trap/abort in a defined way; unchecked indexing only through explicit unsafe API.

## 9. Structs and layout (proposal)

- Structs are named aggregate types with statically typed fields.
- Default layout: sequential field order with natural alignment/padding; deterministic for a given target and compiler version.
- Packed/custom layout deferred.
- Open questions: whether default layout is fully normative or compiler-defined except explicit `repr(C)`; FFI layout support.

## 10. Initialization and validity

- Values must be initialized before read.
- Compiler should reject clearly uninitialized locals via simple conservative analysis (implemented version uses zero-initialization for typed uninitialized locals).
- Raw allocated memory is uninitialized; reading it or exploiting padding/type-punning is an unsafe contract violation.
- Open questions: exact definite-assignment analysis and field-by-field initialization.

## 11. Allocation and lifetime

- Static/global/literal: program lifetime.
- Stack/local: lexical runtime scope; compiler does not prove escape safety.
- Heap/arena: manual allocator-defined lifetime.
- Initial proposal considers a bump/arena allocator (`mmap`-based in current compiler builtins) for simplicity; general `alloc/free` and `defer` were open questions.

## 12. ABI (proposal)

Separate Svara internal ABI, C ABI (only for explicit extern C if adopted), and syscall ABI (Linux x86-64 syscall convention).

Internal ABI proposal (Linux x86-64):

- Scalar values passed in integer registers/stack per simple documented classes; scalar returns via `rax` (additional registers if wider types defined).
- `str`/slice views are fat values `{ptr, len}` (two pointer-sized scalars).
- Struct/array passing/return ABI needed normative rules (registers/stack/hidden pointer); initial conservative proposal: aggregate return via hidden sret pointer and aggregate passing by memory/pointer.
- 16-byte stack alignment before calls.

C ABI: only explicit extern C functions; parameters/returns must be C-compatible; views/slices require raw pointer + size; `extern "C"` support itself was open.

Syscall ABI follows Linux x86-64 syscall instruction conventions.

## 13. Open questions (historical)

- Value/aggregate copying semantics and performance.
- Pointer ordering cross-object.
- Binding keyword names (`var`/`let`/`const`); later resolved as `let`/`let mut`/`const`.
- Minimum compile-time constant expression set.
- `null` representation/syntax.
- Pointer arithmetic scope and aliasing model.
- `unsafe` granularity and `unsafe fn` body rule.
- Slice syntax/mutability and dimensionality.
- String literal type/coercions and bytes literal syntax.
- Bounds failure mechanism.
- Struct layout normativity, packed/C layout support.
- Definite initialization rules.
- Allocator API shape and global mutable policy.
- Aggregate passing/return ABI details (`sret` threshold, small aggregate optimization).
- `extern "C"` support.
