# Svara

Svara is a small, self-hosted native programming language project. The compiler is written in Svara, compiles to static Linux x86-64 ELF binaries, and is bootstrapped from a committed seed binary.

> Status: **experimental / pre-1.0**. The current implemented compiler is **Svara Core 0.13.0**. The project is not yet a general-purpose 1.0 language.

## What works today

- Deterministic bootstrap: `seed -> gen2 -> gen3` with identical `gen2`/`gen3` binaries; the committed seed digest is recorded in `seed/SHA256`.
- Native Linux x86-64 static ELF code generation (no libc/runtime dependency in generated binaries).
- Multi-file compilation: all `.svr` inputs are concatenated into one compilation unit (up to 256 files, 1 MiB per file, 2 MiB total).
- `--check` mode: lex, parse, entry validation, and semantic/codegen checks without writing an ELF.
- Implemented language surface:
  - functions, `let` / `let mut` / `const` bindings, type inference and optional explicit types;
  - `i64`, `u8`, `bool`, `void`, `usize`/`isize` (64-bit aliases), `*T` / `*mut T` / `*const T` pointers, fixed arrays `[T; N]` (including zero-length arrays), structs (including empty structs), C-like enums;
  - `if` / `else if` / `else`, `while`, C-style `for`, `break`, `continue`, `return`, `unsafe` blocks and `unsafe fn`;
  - integer literals (decimal, `0x` hex, `0b` binary, `_` separators), char/string literals with escapes, arrays, casts with `as`, address-of (`&`, `&mut`), dereference, pointer arithmetic/indexing/field access;
  - exact-bounds numeric literals (out-of-range decimal/hex/binary literals are rejected with error 125; `INT64_MIN` is spelled with unary minus plus magnitude); shift counts are compile-time checked to 0..63 (error 126) and runtime counts are masked to 6 bits;
  - entry contract: exact `fn main() -> i64` or `fn main(argc: i64, argv: i64) -> i64` (plus explicit `unsafe fn main`); invalid shapes fail with error 12 before codegen;
  - builtin, primitive, and keyword names are reserved for user declarations (error 128); keyword and builtin lookup verifies full source bytes after a hash prefilter;
  - `unsafe` gating (error 99) for pointer dereference/indexing/field access, pointer arithmetic (`+`/`-`), all pointer comparisons (`< <= > >= == !=`), address-of (`&`/`&mut`), pointer casts, `unsafe fn` calls, the six low-level memory/syscall builtins, and raw-pointer roles of `print`, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, and `read_all`; scalar `print`, `close`, `exit`, and `arg_count` remain safe;
  - pointer ordering compares unsigned addresses;
  - natural aggregate layout and aggregate copy-by-value on binding, assignment, arguments, and returns (internal calling convention, not C ABI);
  - integer arithmetic promotes to `i64`; `u8` narrowing wraps on explicit cast, storage, and compound assignment;
  - bounds checks on fixed-array indexing (out-of-range stops with exit code 134);
  - compile-time rejection of constant division/modulo problems (errors 102/122/123) and deterministic runtime division traps (exit code 136);
  - non-void functions must return on every path under conservative analysis (error 124);
  - checked compiler allocation/capacity failure handling (error 129, exit code 5) and output I/O failure handling (exit code 6), including full-write loops and partial-output cleanup.
- Builtins (English-only): `print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`.
- Human-readable English diagnostics with error codes, source locations, expected/found context, and hints.
- Conservative whitespace formatter (`svara-fmt`) with `--check`.
- Manifest-driven native tests (`tests/native.manifest`) with full golden stderr snapshots (`tests/native/<name>.err`) and `--check` verification on gen2/gen3.
- CI checks that block `.rs`, `Makefile`, and non-`install.sh` shell scripts, plus metadata, seed-digest, and diagnostics-table freshness checks.

## Not implemented yet (do not assume)

- `str`/slice types, tagged unions, generics, traits, closures, `defer`, floats.
- `loop`, `match`, and inline `asm` syntax.
- Module/import system (multi-file currently means "merge sources into one unit").
- Full general type checker, complete borrow/ownership/lifetime analysis, and a full memory-safety guarantee.
- Safe APIs for raw-pointer I/O and strings; in 0.13 those operations require `unsafe` and `str`/slice wrappers remain deferred to 0.14.
- Aggregate equality and ordering (`==`/`!=` on arrays/structs currently fail with error 113).
- C-compatible/System V aggregate ABI and `extern "C"`/FFI; the aggregate ABI is an internal compiler convention.
- Optimizer passes, non-x86_64 backends, and a standard library beyond the builtins.

## Quick start

```sh
# Build the compiler (seed -> gen2 -> gen3)
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build

# Run tests and examples
./bootstrap test
./bootstrap examples

# Compile and run a program
./build/native/svarac-gen2 examples/hello.svr -o /tmp/hello
/tmp/hello

# Syntax/type check without writing an ELF
./build/native/svarac-gen2 examples/hello.svr --check

# Format sources
./build/native/svarac-gen2 tools/format.svr -o svara-fmt
./svara-fmt --check compiler/main.svr
```

Or use the installer/wrapper:

```sh
./install.sh
svara run examples/hello.svr
```

## Repository layout

```text
compiler/                 Native compiler source (Svara)
  main.svr                CLI entry point
  modules/                Compiler modules
seed/svarac               Committed bootstrap seed binary (Linux x86-64)
seed/SHA256               Seed digest (single source of truth)
tools/                    Bootstrap and formatter tools (Svara)
tests/native/             Native test corpus (positive, negative, and golden .err files)
tests/native.manifest     Native test registry (kind, name, exit, error code)
tests/multifile/          Multi-file compilation tests
examples/                 Example programs
docs/                     Documentation (including diagnostics and RFC archive)
install.sh                Bootstrap/install script (the only allowed shell script)
```

## Documentation

- [Docs index](docs/README.md)
- [Quick start](docs/quickstart.md)
- [Syntax reference](docs/syntax.md)
- [Grammar](docs/grammar.md)
- [Types](docs/types.md)
- [Builtins](docs/stdlib.md)
- [Diagnostics](docs/diagnostics.md)
- [Examples](docs/examples.md)
- [Architecture](ARCHITECTURE.md)
- [Bootstrap & reproducibility](docs/bootstrap.md)
- [Roadmap](docs/roadmap.md)
- [Roadmap to 1.0](docs/roadmap-1.0.md)
- [Stability & versioning](docs/stability.md)

## Bootstrap evidence

The release/verification flow checks:

- `seed/svarac` SHA-256 matches `seed/SHA256`.
- `seed/svarac` builds `gen2`.
- `gen2` builds `gen3`.
- `gen2` and `gen3` are byte-identical (`sha256` match), and the rotated 0.13.0 seed matches the fixpoint compiler.
- The manifest-driven native test corpus (including golden diagnostics and `--check`) and examples pass.

Current 0.13.0 seed/gen2/gen3 SHA-256: `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479` (recorded in `seed/SHA256`).

## License

MIT. See [LICENSE](LICENSE).
