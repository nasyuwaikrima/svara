# Stability and Versioning

Svara is **pre-1.0**. Breaking changes may occur in minor releases while the language and compiler are still stabilizing.

## Versioning policy (pre-1.0)

- `0.x.y` releases may include breaking language/compiler changes.
- Breaking changes must be documented in `CHANGELOG.md` with migration notes.
- Docs must describe implemented behavior only.

## 0.12.0 safety and ABI changes

- Pointer dereference (`*p`), pointer indexing (`p[i]`), and pointer field access (`p.field`) now require `unsafe` (error 99).
- Low-level builtins `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, and `memset` now require `unsafe` (error 99).
- Non-void functions that can fall through are rejected (error 124); `void` functions may fall through.
- Integer arithmetic/bitwise/unary operators promote operands to `i64`; `u8` narrowing/wrapping occurs on explicit cast, storage, and compound assignment.
- Division diagnostics: error 102 for zero in global `const` expressions, error 122 for statically recognizable zero divisors, error 123 for constant `INT64_MIN / -1` or `% -1`; runtime division traps exit with code 136.
- Aggregate layout uses actual natural byte sizes with tail padding and no minimum size; aggregates copy by value on binding, assignment, arguments, and returns using an internal hidden-sret convention.
- Zero-length arrays and empty structs are supported; negative array lengths are rejected (error 20); aggregate equality remains unsupported (error 113).

## 0.11.0 breaking changes

- Legacy keyword aliases removed. Use English keywords (`fn`, `let`, `mut`, `const`, `struct`, `enum`, `if`, `else`, `while`, `for`, `break`, `continue`, `return`, `true`, `false`, `as`, `unsafe`, `and`, `or`, `not`, `void`, `usize`, `isize`).
- Legacy builtin aliases removed. Use English builtins (`print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`).
- Legacy entry-point name removed. Use `main`.
- Legacy prefix array type syntax removed. Use `[T; N]`.
- Compiler source moved to `compiler/main.svr` + `compiler/modules/*`.
- Bootstrap tool renamed/moved to `tools/bootstrap.svr` (binary name `bootstrap`, English modes: `build|test|examples|install|uninstall`).
- Formatter tool at `tools/format.svr` (`svara-fmt`).

## Compatibility promise (current)

- No 1.0 stability guarantee yet.
- The bootstrap chain and test corpus are the primary regression gate.
- The seed hash is part of release evidence and must match the committed seed.

## Current version

`svarac 0.12.0`.
