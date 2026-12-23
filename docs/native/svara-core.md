# Svara Core Contract (Implemented, 0.13.0)

This document summarizes the **implemented** Svara Core contract for compiler version 0.13.0. It is normative for the current compiler behavior; if code/tests and this document disagree, treat it as a bug to resolve.

## 1. Scope

- Target: Linux x86-64, static ELF.
- Compiler: self-hosted (`compiler/main.svr` + `compiler/modules/*`), bootstrapped from `seed/svarac` with the digest in `seed/SHA256`.
- Multi-file compilation: multiple `.svr` files (up to 256 files, 1 MiB each, 2 MiB total) are accepted and concatenated into one compilation unit.
- Not a 1.0 stability guarantee.

## 2. Entry point and CLI

- Entry function: `main` only, resolved by exact source bytes and validated before codegen.
  - `fn main() -> i64`
  - or `fn main(argc: i64, argv: i64) -> i64`
  - `unsafe fn main` is explicitly allowed for raw-pointer tools; the two-parameter `i64` shape is still required.
- Missing `main`, wrong arity, non-`i64` parameters, `void main`, or non-`i64` result fail with error 12 and exit code 12.
- CLI:
  - `svarac <input.svr>... -o <output>`
  - `svarac <input.svr>... --check` (flag may appear before, between, or after inputs; at most once; cannot combine with `-o`)
  - `svarac --help` / `svarac -h`
  - `svarac --version` (`svarac 0.13.0`)
- Exit codes: 2 usage, 3 input open, 4 input contract (empty/oversize/total/too many files), 5 resource limit (error 129), 6 output I/O, 10 lexer, 11 parser, 12 invalid/missing entry, 13 type/codegen.
- `--check` runs the same validation pipeline without writing an ELF and emits the same diagnostics/exit codes as compile mode.
- See [../compiler.md](../compiler.md) for limits and behavior.

## 3. Implemented language surface

- Keywords (English only): `fn`, `let`, `mut`, `const`, `struct`, `enum`, `if`, `else`, `while`, `for`, `break`, `continue`, `return`, `true`, `false`, `as`, `unsafe`, `and`, `or`, `not`, `void`, `usize`, `isize`.
- Builtin, primitive (`i64`, `u8`, `bool`), and keyword names are reserved for user declarations (error 128). Keyword/builtin lookup compares exact source bytes after a hash prefilter.
- Bindings: `let`, `let mut`, `const` (global constant expressions and local immutable bindings).
- Types: `i64`, `u8`, `bool`, `void`, `usize`/`isize` (aliases of i64), pointers `*T`/`*mut T`/`*const T`, fixed arrays `[T; N]` (including `N = 0`), structs (including empty structs), C-like enums.
- Statements: `if/else if/else`, `while`, C-style `for`, `break`, `continue`, `return`, `unsafe {}`, expression statements, assignments/compound assignments.
- Expressions: integer/char/string/bool literals, identifiers, calls, indexing, field access, unary `!`/`not`/`-`/`*`/`&`/`&mut`, arithmetic/bitwise/comparison/logical operators, casts with `as`.
- Natural aggregate layout; struct literals; aggregate copy-by-value on binding, assignment, arguments, and returns; hidden sret pointer for aggregate returns in the internal calling convention.
- Fixed-array indexing bounds checks (exit 134), including zero-length arrays.
- Compile-time constant evaluation for global `const` scalars (including arithmetic, enum variants, scalar casts, and shift range checks), limited to 512 global constants (error 129).

### Numeric and type rules

- Integer binary, bitwise, and unary arithmetic promotes operands (`i64`, `u8`, enum) to `i64` and produces `i64`.
- `u8` narrowing/wrapping happens on explicit `as u8` cast, declaration/parameter storage, and compound assignment; compound assignment normalizes the result to the target type before storing.
- Decimal/hex/binary literals are parsed exactly and must fit the target integer range. Positive literals fit `0..INT64_MAX`; `INT64_MIN` is written with unary minus plus the magnitude literal (`-9223372036854775808`). Out-of-range literals and enum value/increment overflow fail with error 125 instead of wrapping; malformed literals/digits fail with errors 54/55.
- Compile-time-foldable shift counts must be `0..63` (error 126) in parser/constant evaluation, type checking, and code generation. Runtime shift counts are masked to 6 bits (`count & 63`); `>>` is arithmetic and `<<` wraps modulo 64 bits.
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

`unsafe` is required (error 99) for:

- the six low-level builtins `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`;
- raw-pointer builtin roles: `print` with a pointer argument, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`.

Scalar `print` (`i64`/`u8`/`bool`/enum), `close`, `exit`, and `arg_count` remain safe outside `unsafe`. See [../stdlib.md](../stdlib.md) for signatures.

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

Compiler exit codes: 2 usage, 3 input open, 4 input contract, 5 resource (error 129), 6 output I/O, lexer 10, parser 11, invalid/missing entry 12, semantic/codegen 13; runtime bounds trap 134; runtime division trap 136. See [../diagnostics.md](../diagnostics.md) for the full code list (92 message entries, 21 help entries).

Negative tests assert exit code, error token, and full golden stderr (`tests/native/<name>.err`) for both compile mode and `--check`.

## 6. Safety and limits (current)

Implemented/partial:
- explicit `as` casts; safe widening `u8 -> i64` and enum -> `i64`; integer arithmetic promotes to `i64`; exact numeric literals and shift rules
- mutability enforcement (immutable bindings, `*const` writes)
- fixed-array bounds checks (including zero-length arrays)
- entry shape validation and reserved builtin/primitive names
- `unsafe {}` and `unsafe fn`; `unsafe` required for pointer casts, pointer dereference/index/field access, pointer arithmetic (`+`/`-`), pointer comparisons (`< <= > >= == !=`), address-of (`&`/`&mut`), low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), raw-pointer I/O/string builtin roles, and unsafe calls
- pointer ordering uses unsigned address comparison (`setb/setae/setbe/seta`)
- conservative missing-return checking for non-void functions
- deterministic division/modulo traps for zero divisor and signed overflow
- aggregate copy-by-value behavior and natural layout
- checked compiler resources (error 129, exit 5) and output I/O (exit 6) with partial-write retry/cleanup
- some type checks and compile-time validation

Limits centralized in `compiler/modules/core.svr`: 256 input files, 1 MiB per file, 2 MiB total source, 512 frame slots, 256 parameters, 256 fields, 512 global constants, 1024 symbols, 512 loop depth, 128 pointer cache entries, diagnostic size scale 16.

Not implemented / not claimed:
- borrow checker / ownership / lifetimes; `unsafe` is a syntactic gate, not a validity proof
- safe `str`/slice language type and safe raw-pointer I/O wrappers (planned for 0.14)
- aggregate equality and C/System V ABI compatibility
- tagged unions, generics, traits, closures, `defer`
- `loop`, `match`, inline `asm`, floats, modules/imports, optimizer, non-x86_64 backends
- full general type checker or full memory-safety guarantee
- `usize`/`isize` distinct semantics (currently aliases of `i64`)

## 7. Bootstrap evidence (0.13.0)

- Seed digest source: `seed/SHA256`
- `sha256(seed/svarac)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`
- `sha256(gen2)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`
- `sha256(gen3)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`
- `seed == gen2 == gen3`, bootstrap tool binaries built by gen2/gen3 are identical, manifest tests (`116` native cases: 45 positive, 71 negative) and examples pass.
- Pre-rotation evidence: the 0.12.0 seed (`b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`) built a `gen2` with the old codegen and the new compiler reached its own fixpoint at `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`; the seed was rotated deliberately after `gen3 == gen4` was confirmed.

## 8. Compatibility

0.13.0 is a breaking contract/failure-safety release:

- Validate/fix `main` to the supported exact shapes (or `unsafe fn main`); invalid entries now fail with error 12.
- Rename user declarations that reuse builtin or primitive names (error 128).
- Wrap pointer arithmetic/comparisons, address-of (`&`/`&mut`), and raw-pointer I/O/string builtin roles in `unsafe { ... }` or `unsafe fn`; scalar `print`, `close`, `exit`, and `arg_count` stay safe.
- Replace out-of-range numeric literals (error 125) and keep compile-time shift counts in 0..63 (error 126); runtime shifts mask to 6 bits. Pointer comparisons order unsigned addresses.
- Handle new compiler exit codes 5 (resource) and 6 (output I/O) in scripts/tooling; use `--check` for validation without output.

See [../stability.md](../stability.md) and [../../CHANGELOG.md](../../CHANGELOG.md) for migration notes and full details.
