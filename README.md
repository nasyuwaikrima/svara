# Svara

Svara is a small, self-hosted native programming language project. The compiler is written in Svara, compiles to static Linux x86-64 ELF binaries, and is bootstrapped from a committed seed binary.

> Status: **experimental / pre-1.0**. The current implemented compiler is **Svara Core 0.12.0**. The project is not yet a general-purpose 1.0 language.

## What works today

- Deterministic bootstrap: `seed -> gen2 -> gen3` with identical `gen2`/`gen3` binaries.
- Native Linux x86-64 static ELF code generation (no libc/runtime dependency in generated binaries).
- Multi-file compilation: all `.svr` inputs are concatenated into one compilation unit.
- Implemented language surface:
  - functions, `let` / `let mut` / `const` bindings, type inference and optional explicit types;
  - `i64`, `u8`, `bool`, `void`, `usize`/`isize` (64-bit aliases), `*T` / `*mut T` / `*const T` pointers, fixed arrays `[T; N]` (including zero-length arrays), structs (including empty structs), C-like enums;
  - `if` / `else if` / `else`, `while`, C-style `for`, `break`, `continue`, `return`, `unsafe` blocks and `unsafe fn`;
  - integer literals (decimal, `0x` hex, `0b` binary, `_` separators), char/string literals with escapes, arrays, casts with `as`, address-of (`&`, `&mut`), dereference, pointer arithmetic/indexing/field access;
  - pointer dereference, pointer indexing, pointer field access, and the low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`) require an `unsafe` context (error 99);
  - natural aggregate layout and aggregate copy-by-value on binding, assignment, arguments, and returns (internal calling convention, not C ABI);
  - integer arithmetic promotes to `i64`; `u8` narrowing wraps on explicit cast, storage, and compound assignment;
  - bounds checks on fixed-array indexing (out-of-range stops with exit code 134);
  - compile-time rejection of constant division/modulo problems (errors 102/122/123) and deterministic runtime division traps (exit code 136);
  - non-void functions must return on every path under conservative analysis (error 124).
- Builtins (English-only): `print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`.
- Human-readable English diagnostics with error codes, source locations, expected/found context, and hints.
- Conservative whitespace formatter (`svara-fmt`) with `--check`.
- CI checks that block `.rs`, `Makefile`, and non-`install.sh` shell scripts.

## Not implemented yet (do not assume)

- `str`/slice types, tagged unions, generics, traits, closures, `defer`, floats.
- `loop`, `match`, and inline `asm` syntax.
- Module/import system (multi-file currently means "merge sources into one unit").
- Full general type checker, complete borrow/ownership/lifetime analysis, and a full memory-safety guarantee.
- Aggregate equality and ordering (`==`/`!=` on arrays/structs currently fail with error 113).
- C-compatible/System V aggregate ABI and `extern "C"`/FFI; the aggregate ABI is an internal compiler convention.
- Optimizer passes, non-x86_64 backends, and a standard library beyond the builtins.
- Full `unsafe` gating for every low-level operation: pointer arithmetic/comparisons, `&`/`&mut`, and several I/O/string builtins are still available in safe code (see [docs/safety.md](docs/safety.md)).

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
tools/                    Bootstrap and formatter tools (Svara)
tests/native/             Native test corpus (pass and *_fail cases)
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

- `seed/svarac` builds `gen2`.
- `gen2` builds `gen3`.
- `gen2` and `gen3` are byte-identical (`sha256` match).
- The native test corpus and examples pass.

The current seed hash is recorded in `tools/bootstrap.svr` (`fill_hash_seed`) and verified during `bootstrap build`.

## License

MIT. See [LICENSE](LICENSE).
