# Svara Core Contract (Implemented, 0.11.0)

This document summarizes the **implemented** Svara Core contract for compiler version 0.11.0. It is normative for the current compiler behavior; if code/tests and this document disagree, treat it as a bug to resolve.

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
  - `svarac --version` (`svarac 0.11.0`)
- See [../compiler.md](../compiler.md) for exit codes and behavior.

## 3. Implemented language surface

- Keywords (English only): `fn`, `let`, `mut`, `const`, `struct`, `enum`, `if`, `else`, `while`, `for`, `break`, `continue`, `return`, `true`, `false`, `as`, `unsafe`, `and`, `or`, `not`, `void`, `usize`, `isize`.
- Bindings: `let`, `let mut`, `const` (global constant expressions and local immutable bindings).
- Types: `i64`, `u8`, `bool`, `void`, `usize`/`isize` (aliases of i64), pointers `*T`/`*mut T`/`*const T`, fixed arrays `[T; N]`, structs, C-like enums.
- Statements: `if/else if/else`, `while`, C-style `for`, `break`, `continue`, `return`, `unsafe {}`, expression statements, assignments/compound assignments.
- Expressions: integer/char/string/bool literals, identifiers, calls, indexing, field access, unary `!`/`not`/`-`/`*`/`&`/`&mut`, arithmetic/bitwise/comparison/logical operators, casts with `as`.
- Structs with natural alignment/padding; struct literals; by-value basic struct/array parameters/returns/assignment in tested cases.
- Fixed-array indexing bounds checks (exit 134).
- Compile-time constant evaluation for global `const` scalars (including arithmetic, enum variants, and scalar casts).

## 4. Builtins (English only)

`print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`.

`syscall` and `mmap` remain low-level builtins. See [../stdlib.md](../stdlib.md) for signatures.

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

See [../diagnostics.md](../diagnostics.md) for the full code list.

## 6. Safety and limits (current)

Implemented/partial:
- explicit `as` casts; safe widening `u8 -> i64` and enum -> `i64`
- mutability enforcement (immutable bindings, `*const` writes)
- fixed-array bounds checks
- `unsafe {}` and `unsafe fn`; pointer casts and unsafe calls require `unsafe`
- some type checks and compile-time validation

Not implemented / not claimed:
- borrow checker / ownership / lifetimes
- full `unsafe` gating for pointer dereference/index/field access
- `str`/slice language type, tagged unions, generics, traits, closures, `defer`
- `loop`, `match`, inline `asm`, floats, modules/imports, optimizer, non-x86_64 backends
- full exhaustive aggregate ABI specification
- full general type checker

## 7. Bootstrap evidence (0.11.0)

- Seed hash (recorded in `tools/bootstrap.svr`): `5bbfa89a94f033b59d60c98d27cef5f4b7d35df801c0362af69cc0ece79e275a`
- `gen2 == gen3` SHA-256: `5bbfa89a94f033b59d60c98d27cef5f4b7d35df801c0362af69cc0ece79e275a`

## 8. Compatibility

0.11.0 is a breaking cleanup release: legacy keyword/builtin/entry-point aliases, prefix array syntax, and old source paths were removed. See [../stability.md](../stability.md) and [../../CHANGELOG.md](../../CHANGELOG.md).
