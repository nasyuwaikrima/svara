# Svara Architecture

## Overview

Svara is a self-hosted native language project. The compiler is written in Svara and emits static Linux x86-64 ELF binaries.

Current implemented line: **Svara Core 0.13.0** (pre-1.0).

## Components

- `compiler/main.svr` — CLI driver: argument parsing (`-o`, `--check`, `--help`, `--version`), source loading, multi-file merge, `main` entry validation, checked context setup, pipeline orchestration, and output.
- `compiler/modules/core.svr` — single source for version constants, resource/input limits, compiler exit codes, builtin IDs, structs, checked arithmetic/allocation helpers, byte-compared name lookup, and reserved-name policy.
- `compiler/modules/lexer.svr` — tokenization and exact-byte keyword recognition (English-only keywords) with token capacity checks.
- `compiler/modules/parser.svr` — parsing, type parsing, constant evaluation, arena/node/declaration capacity checks, exact numeric literal parsing, shift/constant diagnostics, and AST construction.
- `compiler/modules/types.svr` — type representation, compatibility rules, cast checks, builtin validation/dispatch, and `unsafe` context checks.
- `compiler/modules/emitter.svr` — low-level byte/code emission helpers with checked code/patch/reloc capacity.
- `compiler/modules/codegen.svr` — x86-64 code generation, builtin lowering, `unsafe` enforcement, pointer ordering with unsigned condition codes, shift masking, and frame/loop checks.
- `compiler/modules/elf.svr` — checked ELF binary writer: size arithmetic checks, partial-write retrying, error mapping, and partial-output cleanup.
- `compiler/modules/diagnostics.svr` — bounded diagnostic formatting/rendering, message/help tables, and low-memory fallback reporting.
- `tools/bootstrap.svr` — seed-based bootstrap/build/test/examples/install tool; verifies `seed/SHA256`, runs the manifest/golden test corpus, and checks metadata consistency.
- `tools/format.svr` — conservative formatter (`svara-fmt`).
- `seed/svarac` — committed bootstrap seed binary.
- `seed/SHA256` — single source of truth for the expected seed digest.

## Compilation model

1. Read one or more `.svr` source files (up to 256 files, 1 MiB per file, 2 MiB total), concatenating them with newlines into a single compilation unit.
2. Lex and parse into compiler AST structures with bounded token/node/declaration buffers.
3. Resolve and validate the `main` entry contract (`fn main() -> i64` or `fn main(argc: i64, argv: i64) -> i64`; `unsafe fn main` is allowed).
4. Run type/semantic checks implemented by the current compiler (interleaved with code generation; first error stops compilation).
5. Emit x86-64 machine code and data into an in-memory buffer.
6. In `--check` mode, stop before ELF output and exit based on the diagnostics result.
7. In normal mode, patch relocations and write a static ELF64 executable; output write failures exit 6 and do not leave a partial file.

There is no IR or optimizer pipeline yet; code generation is direct AST-to-x86-64. Compiler resource/capacity failures report error 129 and exit 5.

## Bootstrap model

- `seed/svarac` SHA-256 must match `seed/SHA256`.
- `seed/svarac` compiles the compiler source to `gen2`.
- `gen2` compiles the same source to `gen3`.
- `gen2` and `gen3` must be byte-identical; the rotated 0.13.0 seed is the fixpoint compiler.
- `tools/bootstrap.svr` is also compiled with both `gen2` and `gen3` and compared byte-for-byte.

## Current boundaries

- Target: Linux x86-64 only.
- No external runtime/stdlib linkage in generated binaries.
- No real module/import system yet; multi-file means concatenating sources into one unit.
- Safety model is partial: explicit `unsafe` gates pointer casts, pointer dereference/index/field access, pointer arithmetic/comparisons, address-of (`&`/`&mut`), `unsafe fn` calls, the six low-level memory/syscall builtins, and raw-pointer I/O/string builtin roles (`print` with pointer, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`). There is no borrow checker, ownership model, or lifetime analysis, and no safe `str`/slice API yet; scalar `print`, `close`, `exit`, and `arg_count` stay safe.
- No `str`/slice type, tagged unions, generics, traits, closures, `defer`, `loop`, `match`, `asm`, floats, or optimizer.
- Natural aggregate layout and copy-by-value arguments, returns, and assignment use an internal compiler ABI (including hidden sret for aggregate returns); this is not a C/System V ABI guarantee. Aggregate equality is not implemented.
