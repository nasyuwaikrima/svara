# Svara Core Contract (Implemented, 0.12.0)

This document summarizes the **implemented** Svara Core contract for compiler version 0.12.0. It is normative for the current compiler behavior; if code/tests and this document disagree, treat it as a bug to resolve.

## 1. Scope

- Target: Linux x86-64, static ELF.
- Compiler: self-hosted (`compiler/main.svr` + `compiler/modules/*`), bootstrapped from `seed/svarac`.
- Multi-file compilation: multiple `.svr` files are accepted and concatenated into one compilation unit.
- Not a 1.0 stability guarantee.

## 2. Entry point and CLI

- Entry function: `main` only.
  - `fn main() -> i64`
  - or `fn main(argc: i64, argv: i64) -> i64`
- CLI:
  - `svarac <input.svr>... -o <output>`
  - `svarac --help` / `svarac -h`
  - `svarac --version` (`svarac 0.12.0`)
- See [../compiler.md](../compiler.md) for exit codes and behavior.

## 3. Implemented language surface

- Keywords (English only): `fn`, `let`, `mut`, `const`, `struct`, `enum`, `if`, `else`, `while`, `for`, `break`, `continue`, `return`, `true`, `false`, `as`, `unsafe`, `and`, `or`, `not`, `void`, `usize`, `isize`.
- Bindings: `let`, `let mut`, `const` (global constant expressions and local immutable bindings).
- Types: `i64`, `u8`, `bool`, `void`, `usize`/`isize` (aliases of i64), pointers `*T`/`*mut T`/`*const T`, fixed arrays `[T; N]` (including `N = 0`), structs (including empty structs), C-like enums.
- Statements: `if/else if/else`, `while`, C-style `for`, `break`, `continue`, `return`, `unsafe {}`, expression statements, assignments/compound assignments.
- Expressions: integer/char/string/bool literals, identifiers, calls, indexing, field access, unary `!`/`not`/`-`/`*`/`&`/`&mut`, arithmetic/bitwise/comparison/logical operators, casts with `as`.
- Natural aggregate layout; struct literals; aggregate copy-by-value on binding, assignment, arguments, and returns; hidden sret pointer for aggregate returns in the internal calling convention.
- Fixed-array indexing bounds checks (exit 134), including zero-length arrays.
- Compile-time constant evaluation for global `const` scalars (including arithmetic, enum variants, and scalar casts).

### Numeric and type rules

- Integer binary, bitwise, and unary arithmetic promotes operands (`i64`, `u8`, enum) to `i64` and produces `i64`.
- `u8` narrowing/wrapping happens on explicit `as u8` cast, declaration/parameter storage, and compound assignment; compound assignment normalizes the result to the target type before storing.
- Division/modulo by a statically recognizable zero (`/`, `%`, `/=`, `%=`) is rejected with error 122. Zero in a global `const` expression is error 102. Constant `INT64_MIN / -1` or `INT64_MIN % -1` is error 123.
- Runtime `/`, `%`, `/=`, `%=` check for a zero divisor and signed overflow and trap deterministically with exit code 136.
- Non-void scalar and aggregate functions must return on every path under conservative analysis (error 124); `void` functions may fall through. Unbounded `while true`/`for` loops without `break` count as non-fallthrough; `if` requires both branches to return.
- Negative array lengths are rejected with error 20.
- Aggregate equality/ordering is not implemented (`==`/`!=` on arrays/structs fail with error 113).

### Layout and aggregate ABI

- `size_data` is the actual byte size: arrays are `N * sizeof(T)`; structs lay fields out in declaration order with natural alignment/padding and include tail padding to alignment. There is no minimum size of 8.
- Frame allocation rounds aggregate storage up to 8-byte slots with a 1-slot fallback for zero-sized aggregates.
- Struct literals zero-fill their frame storage before field initialization. Array literals initialize every element; declared uninitialized arrays/structs are zero-filled.
- Aggregate expressions yield their data address. Locals/params store a pointer to inline data; assignments copy `size_data` bytes. Aggregate arguments are copied into a caller-frame temporary and passed by pointer. Aggregate returns use a hidden sret pointer at `16 + 8 * param_count`, copy the data, and return the destination pointer in `rax`; calls with aggregate returns push the sret pointer before arguments and pop `param_count + 1` stack words.
- Pointer arithmetic with a zero-sized pointee is guarded: adding an offset preserves the pointer and pointer difference is 0. Any index into a zero-length array traps with exit code 134.
- This is an internal compiler ABI, not a C/System V ABI, and is not a stability guarantee for 1.0.

## 4. Builtins (English only)

`print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`.

`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, and `memset` require an `unsafe` context (error 99). See [../stdlib.md](../stdlib.md) for signatures and the remaining safety gaps.

## 5. Diagnostics

Diagnostics are English and include a code and source location, with context where available:

```text
error: type mismatch (error 96)
  --> file.svr:7:16
  7 |     let b: B = a
    |                ^
  = expected: `B`
  = found: `A`
  = help: check the type; use `as Type` for an explicit conversion
```

Compiler exit codes: lexer 10, parser 11, missing `main` 12, semantic/codegen 13; runtime bounds trap 134; runtime division trap 136. See [../diagnostics.md](../diagnostics.md) for the full code list.

## 6. Safety and limits (current)

Implemented/partial:
- explicit `as` casts; safe widening `u8 -> i64` and enum -> `i64`; integer arithmetic promotes to `i64`
- mutability enforcement (immutable bindings, `*const` writes)
- fixed-array bounds checks (including zero-length arrays)
- `unsafe {}` and `unsafe fn`; pointer casts, pointer dereference/index/field access, low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), and unsafe calls require `unsafe`
- conservative missing-return checking for non-void functions
- deterministic division/modulo traps for zero divisor and signed overflow
- aggregate copy-by-value behavior and natural layout
- some type checks and compile-time validation

Not implemented / not claimed:
- borrow checker / ownership / lifetimes
- full `unsafe` gating for every low-level operation (pointer arithmetic/comparisons, `&`/`&mut`, and several I/O/string builtins remain available in safe code)
- safe `str`/slice language type, tagged unions, generics, traits, closures, `defer`
- `loop`, `match`, inline `asm`, floats, modules/imports, optimizer, non-x86_64 backends
- aggregate equality and C/System V ABI compatibility
- full general type checker or full memory-safety guarantee

## 7. Bootstrap evidence (0.12.0)

- Seed hash (recorded in `tools/bootstrap.svr`): `b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`
- `gen2 == gen3` SHA-256: `b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`

## 8. Compatibility

0.12.0 tightens safety and ABI behavior. Code that previously dereferenced/indexed/accessed-pointer fields or called low-level memory/syscall builtins in safe code must add `unsafe` or `unsafe fn`. Non-void functions that can fall through are now rejected (error 124). Integer arithmetic now promotes to `i64` with explicit narrowing on storage/casts/compound assignment, and aggregate layout/copy/ABI behavior follows natural sizes. See [../stability.md](../stability.md) and [../../CHANGELOG.md](../../CHANGELOG.md).
