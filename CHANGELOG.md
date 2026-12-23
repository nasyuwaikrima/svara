# Changelog

All notable changes to Svara are documented in this file.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.13.0] - 2026-12-23

Contract and failure-safety hardening release. Still pre-1.0; this is not a 1.0 stability or full memory-safety claim.

### Breaking (migration notes)

- **Entry-point contract:** `main` must be exactly `fn main() -> i64` or `fn main(argc: i64, argv: i64) -> i64`; `unsafe fn main` is explicitly allowed. Missing or invalid shapes fail with error 12 (exit 12) before codegen. *Migration:* use one of the supported shapes for entry points and test helpers.
- **Reserved names:** user declarations (functions, structs, enums, fields, variants, constants, parameters, locals) may not redeclare builtin names or primitive type names `i64`/`u8`/`bool`; conflicts fail with error 128. *Migration:* rename conflicting user declarations.
- **Complete first-phase `unsafe` gates (error 99):** pointer arithmetic (`+`/`-`), all pointer comparisons (`< <= > >= == !=`), and address-of (`&`/`&mut`) now require `unsafe`; raw-pointer builtin roles (`print` with pointer, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`) also require `unsafe`. Scalar `print` (`i64`/`u8`/`bool`/enum), `close`, `exit`, and `arg_count` stay safe. *Migration:* wrap raw-pointer code in `unsafe { ... }` or mark helpers `unsafe fn`; examples and the `svara init` template now wrap string `print` in `unsafe`.
- **Numeric literal and shift rules:** decimal/hex/binary literals must fit the target integer range instead of wrapping (error 125); `INT64_MIN` is written as unary minus plus the magnitude literal. Compile-time-foldable shift counts must be 0..63 (error 126) in parser, constant evaluation, type checking, and codegen; runtime shift counts are masked to 6 bits. *Migration:* replace out-of-range literals with in-range spellings or explicit casts; keep constant shift counts in 0..63.
- **New compiler exit codes:** resource/capacity exhaustion reports error 129 and exits 5; output I/O failure exits 6 without leaving a partial output file. Existing exit codes 2/3/4/10/11/12/13 are retained. *Migration:* handle exit codes 5 and 6 in tooling/scripts.

### Added

- Exact entry-point validation in the driver (`compiler/main.svr`) plus positive/negative tests for arity, parameter types, result type, `void main`, missing `main`, and `unsafe fn main`; runtime startup now passes argc/argv correctly to two-parameter `main` and saves them for `arg_count`/`raw_arg`.
- Reserved-name diagnostics (error 128) and exact-byte matching for keywords (`kind_word`) and builtins (`builtin_id`) after 32-bit hash prefilters; centralized builtin IDs and reserved-name checks in `core.svr`.
- Centralized compiler metadata/limits/exit codes in `compiler/modules/core.svr` (`VERSION_*`, `MAX_*`, `EXIT_*`): 256 input files, 1 MiB per file, 2 MiB total, 512 frame slots, 256 parameters/fields, 512 constants, 1024 symbols, 512 loop depth, 128 pointer-cache entries, diagnostic scale 16.
- `--check` CLI mode (before/between/after inputs, rejects `-o` and duplicate flag) that performs lex/parse/entry/type/codegen validation without writing an ELF; wrapper `svara check` uses it.
- Checked compiler resources and I/O: `mmap`/allocation failure checks; checked buffer-size arithmetic; token/node/function/struct/constant/code/reloc/data/symbol/text/break/continue/loop/arena capacity checks; error 129 mapped to exit 5; checked ELF size arithmetic and partial-write retrying with `EINTR`; open/write/close/chmod failure mapped to exit 6; partial output removed on failure.
- Numeric diagnostics 125 (`numeric literal out of range`) and 126 (`shift count must be between 0 and 63`); exact-base literal parsing with `INT64_MIN` unary-minus support; enum value/auto-increment overflow checks; compile-time shift validation in constant evaluation/type checking/codegen; runtime shift masking (`and rcx, 63`).
- Safe `print` scalar path / unsafe gating for raw-pointer builtin roles in type checking and codegen; `unsafe` gates for pointer arithmetic/comparisons and address-of; pointer ordering uses unsigned condition codes (`setb/seta/setbe/setae`).
- `seed/SHA256` as the single source of truth for the expected seed digest; `bootstrap build` verifies it instead of hardcoded `fill_hash_seed`; `bootstrap test` verifies compiler version/`--version`, installer version, `docs/README.md` version, and seed digest metadata.
- Manifest-driven native test registry `tests/native.manifest` (`positive <name> <exit>` / `negative <name> <exit> <error>`), physical-corpus coverage check, golden stderr snapshots `tests/native/<name>.err`, full stderr equality on gen2/gen3 and `--check`, and no-partial-output assertions for negatives.
- Tests: 39 new native files (6 positive: `entry_args`, `entry_unsafe_main`, `pointer_compare`, `numeric_boundaries`, `shift_runtime`, `safe_builtins`; 33 negative covering entry validation, reserved names, unsafe gates, literal/enum overflow, shifts); corpus now 116 files (45 positive, 71 negative) with 71 golden diagnostics.
- Bootstrap tests for empty/missing/oversized/total-limit inputs, too-many-inputs limit logic, resource overflow (513 constants -> exit 5/error 129), output failure (directory path -> exit 6), and `--check` argument handling.
- Diagnostics 12 (updated message/help), 125, 126, 128, and 129 with hints; table now has 92 message entries and 21 help entries.

### Changed

- Compiler version raised to `svarac 0.13.0`; installer version, wrapper note, README/docs versions, and RFC implementation notes aligned; docs updated for entry/namespace contracts, limits, exit codes, safety gates/migration, numeric/shift rules, `--check`, golden/manifest tests, and `seed/SHA256`.
- `install.sh` wrapper `check` now calls native `svarac --check`; `init` template wraps raw-pointer `print` in `unsafe`; smoke tests cover the new flow.
- CI diagnostics-table counts updated to 92/21; added metadata/version, seed-digest, and manifest/golden consistency guards.
- Compiler/tool paths that failed earlier now report deterministic diagnostics instead of crashing/truncating: `Context` setup, arena fallback, lexer/parser node/token limits, emitter code/patch/reloc capacity, codegen frame/loop/break/continue/string tables, and diagnostics formatting bounded buffers.
- Seed deliberately rotated to the verified 0.13.0 fixpoint compiler: `sha256(seed/svarac) == sha256(gen2) == sha256(gen3) == 0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`, recorded in `seed/SHA256`. Previous 0.12.0 seed hash `b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199` remains in Git history.

### Fixed

- Numeric literals no longer wrap silently at `INT64_MAX`/`u64` boundaries; invalid base digits and out-of-range literals produce errors 125/54/55.
- Pointer ordering above the sign bit is correct via unsigned comparisons.
- Hash collisions no longer misresolve keywords/builtins or entry `main`; declarations cannot shadow builtins/primitives.
- Runtime division/modulo and shift rules are consistent between constant evaluation and codegen; runtime shifts mask counts consistently.
- ELF output truncation/partial write and output I/O errors are detected and cleaned up instead of silently succeeding/crashing.
- Invalid entry programs and unsupported entry shapes fail deterministically with error 12/exit 12.
- Seed hash checking no longer depends on duplicated hardcoded digest in bootstrap source.

## [0.12.0] - 2026-12-21

Safety & ABI hardening release. Still pre-1.0; this is not a 1.0 stability or full memory-safety claim.

### Added

- `unsafe` gating (error 99) for pointer dereference (`*p`), pointer indexing (`p[i]`), field access through a pointer (`p.field`), and the low-level builtins `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, and `memset`, in both type checking and code generation.
- Aggregate copy-by-value semantics for bindings, assignment, arguments, and returns, using natural layout and an internal ABI: aggregate expressions yield data addresses, assignments copy `size_data` bytes, aggregate arguments are copied into caller-frame temporaries and passed by pointer, aggregate returns use a hidden sret pointer at `16 + 8 * param_count`, and calls with aggregate returns push the sret pointer before arguments and pop `param_count + 1` stack words.
- Zero-length arrays (`[T; 0]`) and empty structs (`struct Empty { }`), including empty array literals (`[]`), 1-slot frame fallback for zero-sized aggregate storage, zero-length array bounds traps (exit 134), and guarded zero-size pointer arithmetic/difference.
- Integer semantics: binary/bitwise/unary arithmetic promotes integer operands (`i64`, `u8`, enum) to `i64`; `u8` narrows/wraps on explicit `as u8` cast, declaration/parameter storage, and compound assignment (`+= -= *= /= %=`), which normalizes to the target type before storing.
- Division/modulo handling: error 102 for zero in a global `const` expression, error 122 for statically recognizable zero divisors in `/`, `%`, `/=`, `%=`, error 123 for constant `INT64_MIN / -1` or `% -1`, and deterministic runtime checks (`check_division`) exiting with code 136 for zero divisors and signed overflow.
- Conservative missing-return checking for non-void scalar/aggregate functions (error 124); `void` functions may fall through. Unbounded `while true`/`for` loops without `break` count as non-fallthrough; `if` requires both branches.
- Diagnostics 123 (`division overflow in constant expression`) and 124 (`missing return in non-void function`) with hints; diagnostics table now has 88 message entries and 16 help entries, with matching docs and CI freshness checks.
- Permanent native tests: positive `unsafe_context.svr`, `integer_semantics.svr`, `zero_size_aggregates.svr`, `aggregate_abi.svr`, `return_control.svr`; runtime trap tests for `/`, `%`, `/=`, `%=` division/modulo zero and overflow (exit 136) plus zero-length and negative array bounds (exit 134); negative tests for pointer dereference/index/field gating, each gated builtin, negative array length (error 20), constant division zero/overflow (102/123), missing returns (124), and unsupported aggregate equality (113).
- Bootstrap `test` mode now captures compiler stderr for gen2 and gen3 and asserts each negative test's exact compiler exit code and diagnostic error token.

### Changed

- Aggregate layout now uses actual natural byte sizes: arrays are `N * sizeof(T)`, structs include tail padding to alignment, and there is no minimum size of 8. Struct literals zero-fill frame storage before initialization; array literals initialize every element; declared uninitialized aggregates are zero-filled.
- Compiler and tool top-level functions are marked `unsafe fn` because they access `*mut Context` memory and low-level builtins directly; this is an implementation detail of the self-hosted tools.
- Aggregate equality remains unsupported and is documented as error 113.
- Compiler version raised to `svarac 0.12.0`; installer version and wrapper note updated to 0.12.0.
- Documentation updated for implemented 0.12.0 behavior: safety model, types/layout/aggregate ABI, syntax, builtins, diagnostics, roadmap, stability, bootstrap notes, and RFC implementation notes. Docs continue to distinguish implemented versus planned work and do not claim 1.0.
- Seed rotated to the verified 0.12.0 compiler (`gen2 == gen3` SHA-256 `b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`); `fill_hash_seed` in `tools/bootstrap.svr` updated.

### Fixed

- Argument parsing now permits empty `[]` array literals by stopping at `]` as well as `)`.
- Negative array lengths and constant division overflow are rejected instead of producing malformed layout/codegen output.
- Runtime division/modulo no longer relies on hardware faults for zero-divisor or `INT64_MIN / -1` cases.
- Pointer dereference/index/field gating is enforced consistently across type checking and code generation paths.

## [0.11.0] - 2026-12-18

### Breaking (internationalization / cleanup)

- **English-only language surface**: legacy keyword aliases removed. Canonical keywords are `fn`, `let`, `mut`, `const`, `struct`, `enum`, `if`, `else`, `while`, `for`, `break`, `continue`, `return`, `true`, `false`, `as`, `unsafe`, `and`, `or`, `not`, `void`, `usize`, `isize`. Built-in type names `i64`, `u8`, `bool`, and `void` are recognized by the type parser.
- **English-only builtins**: legacy builtin aliases removed. Use `print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`.
- **Entry point**: legacy entry-point alias removed; compiler entry point is `main` only.
- **Array syntax**: legacy prefix-style array type syntax removed; only `[T; N]` is accepted.
- **Source layout**: compiler source is at `compiler/main.svr` with modules in `compiler/modules/` (core, lexer, parser, types, emitter, codegen, elf, diagnostics).
- **Tooling**: bootstrap tool is at `tools/bootstrap.svr` (binary `bootstrap`, modes `build|test|examples|install|uninstall`); formatter is at `tools/format.svr` (`svara-fmt`).
- **Tests/examples naming**: tests and examples renamed to English; negative tests use `*_fail.svr`; multifile tests live in `tests/multifile/`.

### Compiler / diagnostics

- Diagnostics and CLI output are English (including `--help` and `--version`: `svarac 0.11.0`).
- Internal names, comments, and messages cleaned to English.
- Parser cleanup removes dead legacy token branches and the legacy prefix-array type branch.

### Tooling / docs

- `install.sh` rewritten in English for the current layout and 0.11.0 flow (installs `svarac`, `svara`, and `svara-fmt`; init template uses `main.svr` and `print`).
- CI workflow updated for current paths/commands and English checks; added formatter idempotence, wrapper CLI smoke coverage, legacy-name/path guard, and diagnostics table freshness checks.
- Documentation rewritten in English and aligned with implemented 0.11.0 behavior; added `docs/diagnostics.md`; RFC archive translated to English.

### Evidence / bootstrap

- Bootstrap chain verified on Linux x86-64: `seed -> gen2 -> gen3` with identical `gen2`/`gen3` SHA-256: `5bbfa89a94f033b59d60c98d27cef5f4b7d35df801c0362af69cc0ece79e275a`.
- Seed rotated to the final 0.11.0 compiler after parser cleanup; hash recorded in `tools/bootstrap.svr` (`fill_hash_seed`).
- Native test corpus and examples pass on the 0.11.0 compiler.

## [0.10.0] - 2026-12-17

Hardening toward 1.0.0: tightened type system, richer per-file positioned diagnostics, multi-file driver, and compiler source split into logical modules. Not yet 1.0.0: slices/`str`, tagged unions, generics, closures, language modules/imports, `defer`, floats, full copy-by-value aggregate/sret, and `unsafe` gating for pointer dereference/index/field remain unavailable (see [docs/roadmap-1.0.md](docs/roadmap-1.0.md)).

### Added

- Rich diagnostics on stderr: message with numeric code, source position `--> file:line:col` mapped to the originating file, source line snippet with caret `^`, expected/found lines for type/operator/argument/cast/`return` errors, and hints for common codes. Covers lexer (10), parser (11), missing `main` (12), and type/codegen (13) errors, including builtin argument validation pointing at the offending argument.
- Multi-file driver: `svarac <input.svr>... -o <output>` reads one or more files (up to 1 MiB per file), concatenates them with newlines into one compilation unit, and produces one static ELF64 binary. Cross-file declarations share one namespace; duplicate declarations across files are rejected (error 118). No language `import`/module system yet.
- Modular compiler source split into core, lexer, parser, types, emitter, codegen, elf, and diagnostics modules plus a CLI/driver entry; the bootstrap tool compiles files in order.
- Type tightening: safe widening `u8` -> `i64` and enum -> `i64`; implicit narrowing `i64` -> `u8`, `i64` -> enum, mixed different enums, and pointers with different element types are rejected; explicit `as` is required for narrowing. `u8` literals validated 0..255, enum literals must match a declared variant, array literal element counts checked, logical/unary/pointer comparison operators validated, statement expressions checked, and compound assignment validates the right-hand type.
- Rejection of division/modulo by a constant zero (error 122), including `/=` and `%=`.
- Corpus grew to 49 files in `tests/native/` (27 positive + 22 negative) with widening/narrowing, `u8` literals, mixed enums, operators, division/modulo by zero, compound assignment, and expression-statement cases; plus multifile tests in `tests/multifile/` (success pair exits 42, duplicate across files exits 11) run by `test` mode.

### Changed

- Compiler version raised to `svarac 0.10.0`; `INSTALLER_VERSION` 0.10.0; wrapper version note aligned.
- Seed `seed/svarac` rotated for the fourth time to 0.10.0 `gen2` (hash `9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`); hash in the bootstrap tool updated; from a clean state `sha256(seed) == sha256(gen2) == sha256(gen3)`. Previous 0.9.0 seed (`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`) remains in Git history.
- Formatter and bootstrap tools use explicit `as` casts to satisfy type-tightening rules; a cstr-copy helper and string literals are used in the bootstrap tool.
- Documentation (`svara-core.md`, `bootstrap.md`, `roadmap-1.0.md`, `benchmark.md`, `ARCHITECTURE.md`, `README.md`, `compiler/README.md`, `docs/native/README.md`, `docs/install.md`) and the file/directory map updated for the modular structure and current limits.

### Limited (still unavailable)

- Slice/`str` fat pointer, tagged unions, generics, closures, language modules/imports, `defer`, floats, optimizer, ARM64, and full copy-by-value aggregate/sret. Aggregate model remains a pointer to frame data.
- `unsafe` does not yet gate pointer dereference/index/field access or implicit `*void` conversion; `unsafe` currently only covers dangerous pointer casts and `unsafe fn` calls. This is a known security gap tracked as a 1.0.0 requirement.

## [0.9.0] - 2026-12-17

Hardening toward 1.0.0: core semantics strengthened and a minimal stdlib added, without claiming unavailable features (slice/`str` fat pointer, tagged union, generics, closures, modules/multi-file, `defer`, floats, full copy-by-value aggregate/sret remain unavailable; see [docs/roadmap-1.0.md](docs/roadmap-1.0.md)).

### Added

- C-like payload-less enums (`enum Color { Red, Green = 5, Blue }`, access `Color.Blue`) and compile-time global `const` (constant expressions including arithmetic, references to other `const`s, enum variants, and scalar casts).
- Explicit cast `expr as Type` (`300 as u8 == 44`, `0 as bool == false`); pointer<->integer and cross-pointer casts require `unsafe`.
- `&x` yields `*const T` and `&mut x` yields `*mut T`; `unsafe { ... }` and `unsafe fn` (error 99 when unsafe context is missing).
- Fixed-array bounds check `[T; N]` including negative indexes: the program stops with exit code 134. Pointer indexing remains unchecked.
- Natural struct layout with field-alignment padding and consistent aggregate data size for array-of-struct.
- Builtin stdlib: memory copy/fill, string length/equality, and full write/read helpers (now `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`), with arity and argument type validation for all builtins.
- Expanded type checks: `let`, assignment, arguments, `return`, conditions (must be `bool`), array literal elements, and struct literals; rejection of duplicate declarations across functions/`const`s/structs/enums and duplicate parameters (error 118); codegen errors reported with position.
- Bootstrap tool: mode to run examples in `examples/`; new formatter tool `tools/format.svr` (conservative `--check` for CI, installed as `svara-fmt`).
- Wrapper `svara fmt` and `svara test` (test requires the source tree); installer installs `svara-fmt` and includes it in the smoke test and `--uninstall`.
- CI: example tests, format check across all `.svr` sources, installer smoke test into a temporary prefix, and an informational bootstrap benchmark. New documentation: `docs/roadmap-1.0.md` and `docs/benchmark.md`.
- Corpus grew to 38 files (24 positive + 14 negative), including `tests/native/features_090.svr`, `tests/native/stdlib_builtin.svr`, `tests/native/array_bounds.svr` (exit code 134), and negative type/argument/`return`/condition/`unsafe`/cast/duplicate/builtin tests. New example `examples/features_090.svr`.

### Changed

- `let` without initializer now zero-initializes scalars and explicitly typed aggregates; `let` without initializer and without a type is rejected (error 112).
- Compiler version raised to `svarac 0.9.0`; `INSTALLER_VERSION` 0.9.0. Seed `seed/svarac` explicitly rotated to 0.9.0 `gen2` (hash `3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`); hash recorded in the bootstrap tool updated; from a clean state `sha256(seed) == sha256(gen2) == sha256(gen3)`. Previous 0.8.0 seed (`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`) remains in Git history.

### Limited (still unavailable)

- Slice/`str` fat pointer, tagged union, generics, closures, modules/imports, `defer`, floats, optimizer, ARM64, and full copy-by-value aggregate/sret. Aggregate model remains a pointer to frame data.

## [0.8.0] - 2026-12-16

### Changed (breaking) — 0.8.0 syntax and core semantics redesign

- All compiler source, bootstrap tool, corpus, and examples migrated to international syntax: `fn`, `struct`, `let`, `let mut`, `const`, `if`/`else`, `while`, `for`, `return`, `break`, `continue`, `true`/`false`, `void`, `and`/`or`/`not`, `*mut T`/`*const T`, `[T; N]`, `//` and `/* ... */` comments. Legacy keyword aliases and prefix-style array types were still accepted temporarily by the lexer/parser for transition, not canonical syntax (removed in 0.11.0).
- Immutable bindings enforced: `let` and `const` reject assignment to the binding, field, array element, and `*p` with error 95 (exit code 13). `let mut` is a mutable binding; `usize`/`isize` are currently 64-bit aliases.
- Writes through `*const T` rejected at compile time (error 95).
- Logical operators `and`/`or`/`not` and `&&`/`||`/`!` use short-circuit evaluation; codegen bug that previously evaluated the right operand fixed.
- Address-of `&aggregate` (struct/array) returns the address of the aggregate data, not the address of the local pointer slot; field/index access through struct/array pointers fixed.
- Seed `seed/svarac` rotated to hash `e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`; bootstrap evidence `sha256(gen2) == sha256(gen3)` re-verified and seed hash updated in the bootstrap tool.
- Corpus grew to 25 files (21 positive + 4 negative), including `tests/native/features_080.svr`, `tests/native/immutable_fail.svr`, and `tests/native/const_ptr_fail.svr`.
- Compiler version raised to `svarac 0.8.0`; installer `INSTALLER_VERSION` 0.8.0 and `svara init` output use the new syntax.
- Interpreter-era examples in `examples/` that did not compile with `svarac` cleaned up and replaced with working 0.8 examples (`examples/hello.svr`, `examples/fibonacci.svr`, `examples/struct_pointer.svr`); `README.md`, `ARCHITECTURE.md`, `docs/native/*`, and `docs/rfc/*` aligned with actual implementation limits (slices/`str`, `unsafe`, enum, bounds check, copy-by-value aggregate remain proposals).

Note: entries below that mention legacy syntax are historical notes from the 0.7.x evolution; their legacy names and paths were later migrated to the English surface and current layout and are not accepted by 0.11.0.

### Added

- Installer `install.sh`: bootstrap `seed -> gen2 -> gen3`, fixpoint verification, corpus tests, installs `svarac` + `svara` wrapper into `$PREFIX/bin` (default `$HOME/.local/bin`), options `--prefix`, `--no-test`, `--no-build`, `--uninstall`, and remote `curl | sh` mode (requires `git`).
- Wrapper CLI `svara`: `init/new`, `build`, `run`, `check`, `version`, `help`, plus `svara <file.svr>` to compile and run.
- Documentation `docs/install.md` and design RFC `docs/rfc/RFC-010`.
- Character-based text indexing (including negative indexes), character-code, and code-to-character helpers for Unicode processing on the native backend.
- Character-based slicing for text and element slicing for lists, including negative indexes.
- Top-level global variables accessible and mutable from functions; global initializers run before `main`.
- Interpreter-era file import support with file read/write/append/exists helpers via direct Linux syscalls.
- Text lists in the arena: `["a", "b"]`, length, read/write indexing, print with quotes, iteration, slicing, and function parameters/returns matching number lists.
- Character iteration over text with an optional index, matching interpreter semantics.
- Join text lists with a separator, including empty lists and empty elements.
- Contains, starts-with, ends-with, and find helpers for text checks/search; find returns the character index or `-1`.
- Variable names in sibling blocks can be reused; shadowing error messages still appear for declarations that overwrite an active name.
- Clear runtime errors for out-of-range slice positions and file read/write failures.
- Explicit type annotations `: i64`, `: u8`, `: bool`, `*T`, and `[T; N]` on variables, parameters, and return values.
- `struct` with fixed layout, literals, field access/mutation, nested structs, and auto-deref through pointers `*T`.
- Pointer `&` and dereference `*`, assignment `*p = v`, `&arr[i]`, `&s.field`, and pointer arithmetic scaled by element size.
- Fixed array declarations, zero initialization, read/write indexing, and element addresses.
- General-purpose arena allocation `alloc(size)` shared by text, lists, structs, arrays, and pointers, plus raw `syscall` and wrappers for read, write, open, close, and `mmap`.
- Bitwise operators `&`, `|`, `^`, `~` and logical shifts `<<`, `>>`.
- Internal x86-64 assembler and ELF64 writer, so `svara native` no longer needs GNU `as` or `ld`.
- End-to-end tests for structs, pointers, fixed arrays, file syscalls, arena, `mmap`, and static ELF64 output.
- Self-hosted Svara Core compiler (lexer, parser, type inference, x86-64 code generator, ELF64 writer): seed builds `gen2`, `gen2` builds `gen3`, and both hashes are identical.
- Self-contained build without Rust/Cargo: gen1 seed binary preserved as `seed/svarac`; bootstrap tool runs `seed -> gen2 -> gen3`, verifies fixpoint, and checks the corpus on gen2/gen3.
- Mid-term diagnostics: pointer arithmetic `+`/`-` scaled by element size in the self-hosted compiler, and short-circuit word logic stops before dereferencing a null pointer.
- **Core 0.7.0 hardening:** `"..."` text literals as NUL-terminated `*u8` with escapes including `\xHH`; ASCII char literals `'a'`; hex `0x`, binary `0b`, and `_` separators; fixed array literals and zero-initialized array declarations.
- C-style `for init; condition; step { ... }` loops with `continue` advancing to the step.
- File and output builtins missing from the Rust backend restored in the self-hosted compiler: output (text and numbers), read, write, open, close, exit, and `mmap`.
- `svarac` CLI: required `-o` validation, `--help`/`-h`, and `--version` (`0.7.0`); input files read until EOF.
- Struct literals `Point { x: 1, y: 2 }` with full field validation (missing/duplicate/unknown fields rejected).

### Changed

- CI "no external languages" check now exempts `install.sh` as the only allowed bootstrap shell script; other `.sh` scripts remain rejected.
- **Compiler speed:** type objects and parameter vectors allocated from a bump arena (not one `mmap` per type), primitive/pointer types cached, and field vectors only for structs. Self-compilation time dropped from about 41 ms to about 13 ms; explicit limits of 256 parameters and 256 struct fields replace silent overflow.
- **Output binary speed:** literals fitting in i32 use 32-bit immediates (not always `movabs`), and binary/compound operations with a simple right operand no longer use push/pop (left kept in `rcx`). Arithmetic loop benchmark about 1.7x faster. Because the emission algorithm changed, the seed was rotated once using the documented rotation procedure.
- Native lists are now homogeneous per type: list of numbers or list of text; mixed lists rejected at compile time.
- `svara native` writes the ELF header and segments directly with no timestamp, temp path, symbols, or build ID, so output is deterministic.
- Function signatures can use explicit annotations; inference from arguments and `return` remains available for unannotated code.
- Tests grew to 51 native tests and 14 interpreter/native parity tests.
- **F5 — Rust archived:** all `.rs` files, `Cargo.toml`/`Cargo.lock`, and the Rust test harness removed from HEAD (preserved in Git history). CI now runs only the bootstrap seed and native corpus through the bootstrap tool; no step invokes Cargo, shell scripts, or a Makefile.
- Tests are now based on the `tests/native/*.svr` corpus plus bootstrap hash verification, not a Rust harness.
- All shell scripts and Makefile removed; build, test, install, and uninstall are now handled by the Svara bootstrap tool, and CI asserts there are no `.rs`, `.sh`, or `Makefile` files in the repository.

### Fixed

- Address-of `&` corrected: previously `&x` stored the *value* of `x` as a pointer, so `*(&x)` segfaulted on the output binary. Applies to local variables, `&a[i]`, `&s.field`, and `&*p`.
- Unterminated block comments (`/* ...`) are rejected by the lexer (error 59) instead of being silently accepted to EOF.
- Compound assignments (`+=`, `-=`, `*=`, `/=`, `%=`) are actually compound — previously the operator token was ignored so `x += 5` behaved like `x = 5` — including struct fields, `*p`, array elements, and pointer scaling.
- Pointer indexing `p[i]` now computes the correct element address; previously all indexes pointed to the same slot.
- Type/codegen errors (for example calling an undefined function) now fail compilation with exit code 13 and a stderr message instead of silently writing a garbage binary. Lexer/parser errors include line and column. Negative test `tests/native/must_fail.svr` locks this behavior in bootstrap test mode.
- Variable declarations without a type annotation (`let t = 65`) no longer segfault the compiler due to a null type pointer dereference; inference now works.
- Malformed numbers (`0b102`, `123abc`, `'ab'`) are properly rejected instead of silently miscompiled.
- `movabs` immediate encoding fixed in the seed assembler, so 64-bit literals outside i32 range compile correctly (inherited by the seed binary).
- Seed inference accepts compatible pointer return types (for example `*T` and `*u8`) in the same function.

### Notes

- F2 complete: native backend produces static ELF64 directly without GNU binutils.
- F3-F5 complete: compiler written in Svara Core, deterministic bootstrap proven (`sha256(gen2) == sha256(gen3)`), and Svara stands alone without Rust/Cargo. Dynamic interpreter versions 0.6.0 and below exist only in Git history.

## [0.6.0] - 2026-12-07

> Historical note: entries 0.1.0-0.6.0 describe the earlier dynamic interpreter and M1 native era; their legacy surface and tooling are not part of the current 0.11.0 Svara Core subset.

This release expands the native M1 backend: function signatures are inferred, text can be converted and concatenated, selection and ranges are supported, and number lists can be read, mutated, printed, and iterated. All dynamic values use a static 1 MiB arena without new Rust dependencies.

### Added

- Function signature inference: parameter types inferred from arguments and return type from `return` (`number`, `bool`, `text`, or `list`), including mutually recursive functions.
- Text length and text comparisons `==`/`!=`/`<`/`>`/`<=`/`>=`.
- Text conversion and concatenation with text, number, or bool via a static 1 MiB bump arena in `.bss`.
- Selection/case/default construct in the native backend.
- Iteration over ranges with positive, negative, or default step; zero step stops the binary with exit code 1.
- Number lists `[...]` in the arena: length, read/write indexing (including negative indexes), printing as `[1, 2, 3]`, and list iteration with snapshot and optional index.
- Output directory `-o` created automatically when missing.
- Clear runtime errors for out-of-range list indexes.

### Changed

- M1 documentation explains integer semantics, inferred types, and number-list limitations.
- Tests grew to 30 native tests and 7 interpreter/native parity tests.

### Notes

- Backend still uses GNU `as`/`ld`. Direct ELF emission and self-hosting targeted in F2-F4 in `docs/native/`.

## [0.5.0] - 2026-12-07

This release introduces the first native compilation path without adding Rust dependencies. The interpreter remains the primary and most complete path.

### Added

- `svara native` command compiles an integer subset to static ELF64 x86-64 via assembly and GNU `as`/`ld`.
- Native M1 support: variables, constants, `i64` arithmetic, comparisons, logic, conditionals, loops, `break`/`continue`, functions with up to six parameters, recursion, printing numbers/bools/text, and `main()` entry.
- Option to save intermediate assembly.
- Clear compile errors for features outside the subset: lists, dictionaries, indexing, closures, try/catch, imports, pattern selection, and collection iteration.
- Runtime division-by-zero guard with exit code 1.
- Native example and end-to-end tests.

### Changed

- Error type gained a compilation error variant.
- Status documentation distinguishes the dynamic interpreter from the native M1 backend.

### Notes

- Backend still uses GNU `as`/`ld`. Direct ELF emission and self-hosting targeted in F2-F4 in `docs/native/`.

## [0.4.0] - 2026-12-06

This release greatly expands the language, builtins, and CLI without adding external dependencies.

### Added

- Power operator `**` (right-associative) and compound assignment `**=`.
- Ternary expression `condition ? true_value : false_value` and null-coalescing operator `value ?? default`.
- Finally block on try, including try/finally without catch.
- Default function parameters evaluated at call time, allowed to reference earlier parameters.
- List and dictionary literals, and multi-line calls with trailing commas.
- Text helpers: capitalize, title case, repeat, count, replace-once, left pad, right pad, left trim, right trim, split lines, character code, character from code, format templates, and pattern matching. `format` supports width, alignment, fill, and numeric precision.
- Collection helpers: first, last, max, min, unique, flatten, intersection, union, difference, zip, enumerate, take, drop, remove key, take keys, merge dictionaries, entries, and from entries.
- Additional collection helpers: partition, frequency, all indexes, and rotate.
- Higher-order collection helpers: for-each, find, find index, count filter, take while, drop while, flat map, sort by, group by, map dictionary, and filter dictionary.
- `range(n)` shortcut for `range(0, n)`.
- Additional math: pi, e, log, log10, exp, sin, cos, tan, asin, acos, atan, atan2, degree/radian conversion, factorial, gcd, lcm, sign, clamp, fraction, random choice, monotonic time in milliseconds, and UTC date.
- JSON builtins: parse, stringify, and pretty stringify, including Unicode escapes and surrogate pairs.
- Encoding builtins: base64 encode/decode, hex encode/decode, and URL encode/decode.
- System helpers: arguments, environment get/all, sleep, OS name, and architecture.
- Additional assertions: equality and content assertions.
- Expanded file module: file info, make folder, remove folder, remove tree, copy, move, basename, dirname, extension, and join.
- HTTP responses can use custom status, headers, and structured body.
- CLI commands `eval`, `check`, and `run` (historical aliases removed). Program arguments passed via the args builtin, with a `--` separator.
- Test command accepts multiple files/folders, recursively walks `.svr` files, and prints a combined total.
- New example programs.

### Changed

- Version raised to 0.4.0.
- Builtin registry split into json, code, and system modules.
- Syntax errors for unclosed arguments now point to the actual closing token.

### Fixed

- All `cargo clippy --all-targets -- -D warnings` lints clean.

## [0.3.1] - 2026-12-05

### Added

- `install.sh`, a standalone installer: automatic build, `--prefix`, `--bin-dir`, `--no-path`, `--uninstall`, `--quiet`, and help.
- Installer detects the shell, adds `PATH` idempotently, and verifies the installed binary.
- `Makefile` with targets `build`, `install`, `uninstall`, `test`, and `clean`.
- `svara install` checks whether the target folder is already in `PATH` and prints the appropriate `export` command if not.
- `svara install` accepts `--prefix <folder>` in addition to `--dir`/`--bin-dir`.

### Changed

- Installation docs show the quick path `./install.sh`, `make install`, and `cargo install --path .`.
- Version raised to 0.3.1.

## [0.3.0] - 2026-12-05

### Added

- Functions as values: stored in variables, passed as arguments, and returned from other functions.
- Anonymous function expressions with parameter lists and block bodies.
- Lexical closures; captured variables can be read and mutated through shared scope, enabling counters and private state.
- New runtime `function` type, including `type()` inspection, identity comparison, and text representation.
- Higher-order builtins for call, map, filter, and fold.
- Built-in test blocks and assertion helpers.
- Test command with pass/fail report and exit code 1 on failure.
- Init command creates a starter project (module, entry point, tests, README).
- Install command installs the binary, defaulting to `$HOME/.local/bin`.
- Historical CLI aliases (removed later).
- Closure and test examples.

### Changed

- Function declarations bind names in a lexical environment instead of a separate global table; functions inside blocks no longer leak out of the block.
- Environment scope uses `Rc<RefCell<...>>` so closures can capture it.
- Version raised to 0.3.0; CLI docs, README, and architecture updated.

### Fixed

- Function calls restore the caller environment correctly, including when a function returns an error.

## [0.2.0] - 2026-12-04

### Added

- Logical operators `and`/`&&`, `or`/`||`, `not`/`!` with short-circuit evaluation.
- Modulo `%` and comparisons `>=` and `<=`.
- Compound assignments `+=`, `-=`, `*=`, `/=`, `%=`.
- Empty/null literal, string escapes, block comments, and numeric `_` separators.
- C-style loops and collection iteration for text, lists, and dictionaries.
- `break`, `continue`, and `else if` chains.
- Lists `[...]`, dictionaries `{...}`, indexing, negative indexes, and nested indexing.
- Index assignment and compound assignment on indexes.
- Dictionary property access with dot notation (`person.name`, nested fields).
- `#` line comments in addition to `//` and `/* ... */`.
- Historical keyword aliases (removed later).
- Switch-style selection with multiple patterns per case.
- Indexed iteration over collections.
- Error handling with try/catch/throw.
- Builtin libraries for text, math, collections, conversion, time, and random numbers.
- Collection helpers: copy, contains, range, sort, reverse, sum, and average; slice and find now accept lists.
- File module expanded: append, delete, and list files.
- Import of other `.svr` files with resolution relative to the module folder, load-once behavior, and circular import handling.
- Interactive REPL with persistent state and a multi-line prompt.
- CLI options `--help`, `--version`, and reading a program from stdin.
- Positioned diagnostics with line snippets and column markers.
- Integration tests, example programs, README, and CI.

### Changed

- Value moved to a new module and uses `Rc` for text/collections.
- Function definitions use `Rc` to avoid cloning on each call.
- If/else/loop blocks use their own scope.
- Release profile uses LTO, one codegen unit, strip, and `panic = "abort"`.
- Output binary exits with code 1 on error.
- Crate split into library, front-end, runtime, CLI, and engine facade.
- Scope management wrapped in an `Environment` type.
- Builtins split per domain and use a handler registry.
- Architecture documentation added.

### Fixed

- Unary minus and plus now supported (`-5`, `2 - -3`).
- Variables inside blocks no longer leak to the outer scope.
- Token column positions and error messages are now accurate.
- Output piped to a reader that closes early (for example `| head`) no longer panics on a broken pipe.

## [0.1.0] - 2026-12-04

### Added

- Lexer, recursive-descent parser, AST, and initial evaluator.
- Variables, constants, functions, recursion, conditionals, and loops.
- Builtin output and file/HTTP modules.
