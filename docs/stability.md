# Stability and Versioning

Svara is **pre-1.0**. Breaking changes may occur in minor releases while the language and compiler are still stabilizing.

## Versioning policy (pre-1.0)

- `0.x.y` releases may include breaking language/compiler changes.
- Breaking changes must be documented in `CHANGELOG.md` with migration notes.
- Docs must describe implemented behavior only.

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

`svarac 0.11.0`.
