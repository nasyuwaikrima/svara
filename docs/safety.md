# Safety Model (Current State)

Svara's long-term direction includes stronger safety guarantees, but the **current compiler implements only a subset** of that vision.

## Implemented today

- Compile-time type checks for many expressions, assignments, function arguments, return values, and conditions.
- Mutability checks: writes through immutable bindings, `*const` pointers, and immutable fields/elements are rejected (error 95).
- Fixed-array indexing bounds checks (out-of-range stops with exit code 134).
- `u8` literal range checks (0..255).
- Compile-time rejection of division/modulo by constant zero (error 122).
- Explicit `unsafe { ... }` blocks and `unsafe fn`.
- `unsafe` required for pointer↔integer casts, pointer casts between different element types, and calling `unsafe fn` (error 99).
- `as` casts required for narrowing conversions.

## Not enforced yet

The compiler does **not** currently provide a full Rust-like safety model:

- No borrow checker / lifetime analysis.
- No ownership tracking.
- Pointer dereference, pointer indexing, and pointer field access are **not** gated by `unsafe` yet.
- `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, and raw memory operations are available in safe code (by design of the current low-level subset, but this is a known safety gap).
- No safe `str`/slice abstraction with bounds checking.

## Practical guidance

- Treat pointer arithmetic, `int_to_ptr`, `ptr_to_int`, `syscall`, and raw memory access as unsafe-by-nature operations.
- Keep pointer operations small and audited, even where the compiler does not require `unsafe`.
- Prefer fixed arrays where bounds checks help.
- Do not assume `unsafe` isolates every dangerous operation in 0.11.0.

## Roadmap direction

Future work (toward 1.0) includes stronger `unsafe` gating, a fuller type checker, and safer memory abstractions. See [roadmap-1.0.md](roadmap-1.0.md).
