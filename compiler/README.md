# Svara Compiler

This directory contains the native Svara compiler (self-hosted). The compiler is written entirely in Svara and compiles to a static Linux x86-64 ELF binary with no external runtime.

## Structure

- `main.svr` — CLI entry point (`-o`, `--check`, `--help`, `--version`), input loading/limits, multi-file compilation, `main` entry validation, checked context setup, and output writing.
- `modules/` — compiler modules included by `main.svr`:
  - `core.svr` — centralized version/limits/exit codes/builtin IDs, shared structs, checked arithmetic/allocation helpers, memory arenas, hashing, and byte-exact name lookup/reserved-name helpers.
  - `lexer.svr` — tokenization and exact-byte keyword recognition with token capacity checks.
  - `parser.svr` — parser, type parser, AST construction, constant evaluation, exact numeric literal parsing, shift diagnostics, and capacity checks.
  - `types.svr` — type compatibility, casts, builtin validation/dispatch, and `unsafe` context checks.
  - `emitter.svr` — byte/code buffer emission helpers with checked capacity/patch bounds.
  - `codegen.svr` — x86-64 code generation, builtin lowering, `unsafe` gates, pointer ordering, shift masking, and frame/loop capacity checks.
  - `elf.svr` — checked ELF binary writer with partial-write handling and cleanup on failure.
  - `diagnostics.svr` — error codes, messages, hints, bounded diagnostic rendering, and low-memory fallback reporting.

## Build

From the repository root:

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
```

`bootstrap build` verifies `seed/svarac` against `seed/SHA256`, compiles `compiler/modules/*.svr` in order (`core`, `lexer`, `parser`, `types`, `emitter`, `codegen`, `elf`, `diagnostics`) followed by `compiler/main.svr` with `seed/svarac` to produce `gen2`, then recompiles with `gen2` to produce `gen3`, and verifies `gen2 == gen3`.

## Notes

- The active language is Svara Core 0.13.0 (implemented native subset).
- All top-level compiler/tool functions are marked `unsafe fn` because they access raw context memory and low-level builtins directly; this is an implementation detail of the self-hosted tools, not a language-level safety guarantee.
- Canonical keywords and builtins are English only; legacy aliases are not accepted. Builtin, primitive, and keyword names are reserved for user declarations (error 128).
- The language entry point is `main` only, with the validated contract `fn main() -> i64` or `fn main(argc: i64, argv: i64) -> i64`; `unsafe fn main` is explicitly allowed.
- See `docs/syntax.md`, `docs/types.md`, `docs/stdlib.md`, `docs/compiler.md`, and `docs/diagnostics.md` for the implemented contract.
