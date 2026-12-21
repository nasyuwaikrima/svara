# Safety Model (Current State, 0.12.0)

Svara's long-term direction includes stronger safety guarantees, but the **current compiler implements only a subset** of that vision. This document describes what 0.12.0 actually enforces and what remains a known gap.

## Implemented today

- Compile-time type checks for many expressions, assignments, function arguments, return values, and conditions.
- Mutability checks: writes through immutable bindings, `*const` pointers, and immutable fields/elements are rejected (error 95).
- Fixed-array indexing bounds checks, including negative indexes and zero-length arrays; out-of-range access stops the program with exit code 134.
- `u8` literal range checks (0..255) and explicit narrowing/wrapping casts; integer arithmetic promotes to `i64` (see [types.md](types.md)).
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
  - pointer↔integer casts and pointer casts between different element types;
  - calling an `unsafe fn`;
  - low-level builtins: `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`.
- `as` casts are required for narrowing conversions and dangerous pointer casts.
- Aggregate values copy by value on binding, assignment, arguments, and returns using natural layout (see [types.md](types.md)). This defines value propagation; it is not a memory-safety proof.

## Not enforced yet

The compiler does **not** currently provide a full Rust-like safety model:

- No borrow checker, ownership tracking, or lifetime analysis.
- `unsafe` is a compile-time syntactic gate, not a proof: it does not check nullness, alignment, initialization, aliasing, object lifetime, or in-bounds pointer access.
- Pointer arithmetic (`p + n`, `p - q`) and pointer comparisons are **not** gated by `unsafe`. They can create out-of-range or one-past-the-end pointers; dereferencing or indexing them still requires `unsafe`.
- `&` and `&mut` are allowed in safe code, and returning the address of a local can create a dangling pointer. Using such a pointer for dereference/index/field access still enters `unsafe`.
- Several builtins that accept raw pointers remain callable in safe code: `print`, `read`, `write`, `open`, `close`, `exit`, `arg_count`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`.
- No safe `str`/slice abstraction with bounds checking; string literals are `*const u8` C-style byte pointers.
- Aggregate equality/ordering is not implemented (array/struct `==` fails with error 113).
- No complete general type checker and no defined C/System V aggregate ABI guarantee.

## Practical guidance

- Keep `unsafe` operations small and audited; document pointer validity, bounds, alignment, and lifetime assumptions manually.
- Prefer fixed arrays where bounds checks help; remember pointer indexing is unchecked even inside `unsafe`.
- Do not assume `unsafe` isolates every dangerous operation in 0.12.0; check the list of remaining ungated operations above.
- Do not assume aggregate equality exists; compare scalar fields or elements explicitly.
- Do not rely on calling conventions for FFI; the current aggregate ABI is internal to Svara.

## Roadmap direction

Future work (toward 1.0) includes a fuller type checker, stronger `unsafe` coverage, safer string/slice abstractions, and eventual ownership/borrow analysis where feasible. See [roadmap-1.0.md](roadmap-1.0.md).
