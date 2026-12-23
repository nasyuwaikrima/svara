# Stability and Versioning

Svara is **pre-1.0**. Breaking changes may occur in minor releases while the language and compiler are still stabilizing.

## Versioning policy (pre-1.0)

- `0.x.y` releases may include breaking language/compiler changes.
- Breaking changes must be documented in `CHANGELOG.md` with migration notes.
- Docs must describe implemented behavior only.

## 0.13.0 contract and failure-safety changes

Breaking changes and migration notes:

- **Entry-point shape is enforced.** `main` must be exactly `fn main() -> i64` or `fn main(argc: i64, argv: i64) -> i64`; `unsafe fn main` is explicitly allowed for raw-pointer tools. Missing `main`, other parameter counts/types, and non-`i64` results fail with error 12 (exit 12) before codegen. *Migration:* change helpers or entry points with other shapes to the two supported forms.
- **Builtin, primitive, and keyword names are reserved.** User functions, structs, enums, fields, variants, constants, parameters, and locals may not redeclare builtin names (`print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`), `i64`/`u8`/`bool`, or keywords; conflicting declarations fail with error 128. *Migration:* rename user declarations that reused these names.
- **Expanded `unsafe` boundary (error 99).** In addition to the 0.12.0 gates (pointer dereference/index/field access, pointer casts, six low-level builtins, unsafe calls), `unsafe` is now required for:
  - pointer arithmetic (`+`/`-` involving pointers);
  - pointer comparisons (`< <= > >= == !=` on pointers);
  - address-of (`&` and `&mut`);
  - raw-pointer builtin roles: `print` with a pointer argument, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`.
  Scalar `print` (integer/bool/enum), `close`, `exit`, and `arg_count` remain safe. *Migration:* wrap raw-pointer expressions/statements in `unsafe { ... }` or mark helpers `unsafe fn`. Example programs and `svara init` templates were updated accordingly; safe slices/`str` wrappers are planned for 0.14.
- **Pointer ordering is unsigned.** Pointer `< <= > >=` compare addresses as unsigned 64-bit values (condition codes `setb/setae/setbe/seta`), fixing misordering when addresses have the sign bit set. *Migration:* pointer ordering is only meaningful for related pointers (for example within one array); do not use ordering as an object-identity rule across allocations.
- **Numeric literal and shift rules.** Decimal/hex/binary literals must fit the target integer range; out-of-range literals fail with error 125 instead of wrapping. `INT64_MIN` is written as unary minus plus the magnitude `9223372036854775808` (decimal, hex, or binary). Malformed literals remain errors 54/55. Compile-time shift counts must be 0..63 (error 126) in parser, type checking, constant evaluation, and codegen; runtime shift counts are masked to 6 bits (`count & 63`). *Migration:* replace out-of-range literals with in-range spellings or explicit casts; keep constant shift counts in 0..63 and use runtime values where masking is intended.
- **New compiler failure exit codes.** Resource/capacity failure reports error 129 and exits 5 (`EXIT_RESOURCE`); output I/O failure exits 6 (`EXIT_OUTPUT`) without leaving a partial output file. Existing exit codes are retained (CLI 2, input open 3, input contract 4, lexer 10, parser 11, entry 12, type/codegen 13). Scripts should handle 5 and 6 explicitly.
- **`usize`/`isize` remain aliases of `i64`.** Defining distinct unsigned/signed pointer-sized types is deferred (target 0.15 decision).
- **Centralized metadata.** Compiler version/limits/exit codes live in `compiler/modules/core.svr`; the expected seed digest lives in `seed/SHA256` and is checked by `bootstrap build`. Tests use `tests/native.manifest` and golden stderr files `tests/native/<name>.err`; `--check` performs validation without writing an ELF.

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
- The seed hash is part of release evidence and must match `seed/SHA256` and the committed seed.

## Current version

`svarac 0.13.0`.
