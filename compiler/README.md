# Svara Compiler

This directory contains the native Svara compiler (self-hosted). The compiler is written entirely in Svara and compiles to a static Linux x86-64 ELF binary with no external runtime.

## Structure

- `main.svr` — CLI entry point, argument parsing, multi-file compilation, and output writing.
- `modules/` — compiler modules included by `main.svr`:
  - `core.svr` — shared constants, structs, memory arenas, hashing, and utility helpers.
  - `lexer.svr` — tokenization and keyword recognition.
  - `parser.svr` — parser, type parser, AST construction, constant evaluation.
  - `types.svr` — type compatibility, casts, and builtin validation.
  - `emitter.svr` — byte/code buffer emission helpers.
  - `codegen.svr` — x86-64 code generation and builtin lowering.
  - `elf.svr` — ELF binary writer.
  - `diagnostics.svr` — error codes, messages, hints, and diagnostic rendering.

## Build

From the repository root:

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
```

`bootstrap build` verifies the seed hash, compiles `compiler/modules/*.svr` in order followed by `compiler/main.svr` with `seed/svarac` to produce `gen2`, then recompiles with `gen2` to produce `gen3`, and verifies `gen2 == gen3`.

## Notes

- The active language is Svara Core 0.12.0 (implemented native subset).
- All top-level compiler/tool functions are marked `unsafe fn` because they access raw context memory and low-level builtins directly; this is an implementation detail of the self-hosted tools, not a language-level safety guarantee.
- Canonical keywords and builtins are English only; legacy aliases are not accepted.
- The language entry point is `main` only.
- See `docs/syntax.md`, `docs/types.md`, `docs/stdlib.md`, and `docs/diagnostics.md` for the implemented contract.
