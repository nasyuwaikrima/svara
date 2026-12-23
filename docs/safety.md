# Safety Model (Current State, 0.13.0)

Svara's long-term direction includes stronger safety guarantees, but the **current compiler implements only a subset** of that vision. This document describes what 0.13.0 actually enforces and what remains a known gap.

## Implemented today

- Compile-time type checks for many expressions, assignments, function arguments, return values, and conditions.
- Entry-point shape validation before codegen: `fn main() -> i64` or `fn main(argc: i64, argv: i64) -> i64`; `unsafe fn main` is explicitly allowed. Invalid/missing entries fail with error 12.
- Namespace hardening: keyword and builtin resolution compare full source bytes after a hash prefilter; user declarations may not reuse builtin names (`print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`) or primitive type names `i64`/`u8`/`bool` (error 128).
- Mutability checks: writes through immutable bindings, `*const` pointers, and immutable fields/elements are rejected (error 95).
- Fixed-array indexing bounds checks, including negative indexes and zero-length arrays; out-of-range access stops the program with exit code 134.
- Numeric safety rules: decimal/hex/binary literals must fit the target range (error 125 instead of silent wrapping); `u8` literal range checks (0..255) and explicit narrowing/wrapping casts; integer arithmetic promotes to `i64`; compile-time shift counts must be 0..63 (error 126) and runtime counts are masked to 6 bits (see [types.md](types.md)).
- Compile-time rejection of constant division/modulo problems:
  - zero divisor in a global `const` expression (error 102);
  - statically recognizable zero divisor in `/`, `%`, `/=`, `%=` expressions (error 122);
  - constant `INT64_MIN / -1` or `INT64_MIN % -1` (error 123).
- Deterministic runtime division/modulo traps exiting with code 136 for a zero divisor or signed overflow (`INT64_MIN / -1`, `INT64_MIN % -1`) in `/`, `%`, `/=`, `%=`.
- Non-void functions must return on every path under the compiler's conservative `block_always_returns` analysis (error 124); `void` functions may fall through. `if` requires both branches to return; an unbounded `while true`/`for` loop with no `break` counts as non-fallthrough.
- Explicit `unsafe { ... }` blocks and `unsafe fn`. An `unsafe fn` body is an unsafe context as a whole; calling an `unsafe fn` still requires an unsafe context at the call site.
- `unsafe` is required (error 99) for:
  - pointer dereference (`*p`);
  - pointer indexing (`p[i]`);
  - field access through a pointer (`p.field`);
  - pointer arithmetic: `p + n`, `n + p`, `p - n`, and pointer difference `p - q` involving pointers;
  - all pointer comparisons (`<`, `<=`, `>`, `>=`, `==`, `!=`) where either operand is a pointer;
  - address-of (`&` and `&mut`);
  - pointer↔integer casts and pointer casts between different element types;
  - calling an `unsafe fn`;
  - the six low-level builtins `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`;
  - raw-pointer builtin roles: `print` with a pointer argument, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`.
- Safe builtins remaining outside `unsafe`: scalar `print` (`i64`/`u8`/`bool`/enum), `close(fd)`, `exit(code)`, and `arg_count()`.
- Pointer ordering (`< <= > >=`) compares unsigned 64-bit addresses (`setb/setae/setbe/seta`), not signed values. Equality/inequality also remain gated.
- `as` casts are required for narrowing conversions and dangerous pointer casts.
- Aggregate values copy by value on binding, assignment, arguments, and returns using natural layout (see [types.md](types.md)). This defines value propagation; it is not a memory-safety proof.

## Not enforced yet

The compiler does **not** currently provide a full Rust-like safety model:

- No borrow checker, ownership tracking, or lifetime analysis.
- `unsafe` is a compile-time syntactic gate, not a proof: it does not check nullness, alignment, initialization, aliasing, object lifetime, or in-bounds pointer access.
- Pointer arithmetic and pointer comparisons are now gated, but inside `unsafe` they still allow out-of-range/one-past-the-end pointers and arbitrary address comparisons. Pointer ordering is implementation-defined unsigned address ordering; unlike equality, it should only be used for related pointers (for example within the same array).
- `&`/`&mut` are now gated, but inside `unsafe` returning the address of a local can still create a dangling pointer.
- There is no safe `str`/slice abstraction with bounds checking. String literals and string/IO builtins use raw `*u8`/`*const u8` pointers; using them in raw-pointer roles requires `unsafe` until safe wrappers arrive.
- Aggregate equality/ordering is not implemented (array/struct `==` fails with error 113).
- No complete general type checker and no defined C/System V aggregate ABI guarantee.
- `usize`/`isize` remain aliases of `i64`; there is no distinct unsigned pointer-sized type yet.

## Practical guidance

- Keep `unsafe` operations small and audited; document pointer validity, bounds, alignment, and lifetime assumptions manually.
- Use `unsafe { ... }` around `print("text")`, raw I/O, address-of, pointer arithmetic/comparisons, and pointer dereference/index/field access; or mark the helper `unsafe fn`. Scalar `print`, `close`, `exit`, and `arg_count` do not need `unsafe`.
- Prefer fixed arrays where bounds checks help; remember pointer indexing is unchecked even inside `unsafe`.
- Compare pointers for equality only when they refer to the same object/array; do not use pointer ordering as an object-identity rule across allocations.
- Do not assume aggregate equality exists; compare scalar fields or elements explicitly.
- Do not rely on calling conventions for FFI; the current aggregate ABI is internal to Svara.

## Roadmap direction

0.14 work targets safe `str`/slice views and safe I/O wrappers so safe code does not need raw-pointer builtins; 1.0 direction includes a fuller type checker, stronger safety coverage, and eventual ownership/borrow analysis where feasible. See [roadmap.md](roadmap.md) and [roadmap-1.0.md](roadmap-1.0.md).
