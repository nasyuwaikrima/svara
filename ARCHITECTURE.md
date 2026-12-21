# Svara Architecture

## Overview

Svara is a self-hosted native language project. The compiler is written in Svara and emits static Linux x86-64 ELF binaries.

Current implemented line: **Svara Core 0.12.0** (pre-1.0).

## Components

- `compiler/main.svr` — CLI driver: argument parsing, source loading, multi-file merge, compilation pipeline, output.
- `compiler/modules/core.svr` — shared constants, data structures, arenas, hashing, and helper routines.
- `compiler/modules/lexer.svr` — tokenization and keyword recognition (English-only keywords).
- `compiler/modules/parser.svr` — parsing, type parsing, constant evaluation, and AST construction.
- `compiler/modules/types.svr` — type representation, compatibility rules, cast checks, builtin validation.
- `compiler/modules/emitter.svr` — low-level byte/code emission helpers.
- `compiler/modules/codegen.svr` — x86-64 code generation and builtin lowering.
- `compiler/modules/elf.svr` — ELF binary writer.
- `compiler/modules/diagnostics.svr` — diagnostic codes/messages/rendering.
- `tools/bootstrap.svr` — seed-based bootstrap/build/test/examples/install tool.
- `tools/format.svr` — conservative formatter (`svara-fmt`).
- `seed/svarac` — committed bootstrap seed binary.

## Compilation model

1. Read one or more `.svr` source files (up to 1 MiB each).
2. Concatenate inputs into a single compilation unit.
3. Lex and parse into compiler AST structures.
4. Run type/semantic checks implemented by the current compiler.
5. Emit x86-64 machine code and data.
6. Write a static ELF64 executable.

There is no IR or optimizer pipeline yet; code generation is direct AST-to-x86-64.

## Bootstrap model

- `seed/svarac` compiles the compiler source to `gen2`.
- `gen2` compiles the same source to `gen3`.
- `gen2` and `gen3` must be byte-identical.
- The seed SHA-256 is checked by `bootstrap build`.

## Current boundaries

- Target: Linux x86-64 only.
- No external runtime/stdlib linkage in generated binaries.
- No real module/import system yet; multi-file means concatenating sources into one unit.
- Safety model is partial: explicit `unsafe` gates pointer casts, pointer dereference/index/field access, the low-level memory/syscall builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), and `unsafe fn` calls. There is no borrow checker, ownership model, or lifetime analysis, and some low-level operations such as pointer arithmetic/comparisons and I/O builtins remain available in safe code.
- No `str`/slice type, tagged unions, generics, traits, closures, `defer`, `loop`, `match`, `asm`, floats, or optimizer.
- Natural aggregate layout and copy-by-value arguments, returns, and assignment use an internal compiler ABI (including hidden sret for aggregate returns); this is not a C/System V ABI guarantee. Aggregate equality is not implemented.
