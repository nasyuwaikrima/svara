# Svara Documentation

This documentation describes the **implemented** Svara Core compiler in this repository (version 0.12.0). It is intentionally explicit about what works today versus what is planned.

## Start here

- [Quick start](quickstart.md)
- [Syntax reference](syntax.md)
- [Grammar (implemented subset)](grammar.md)
- [Types](types.md)
- [Builtins](stdlib.md)
- [Diagnostics](diagnostics.md)
- [Examples](examples.md)

## Compiler and tooling

- [Compiler CLI](compiler.md)
- [Safety model](safety.md)
- [Installation](install.md)
- [Bootstrap and reproducibility](bootstrap.md)
- [Benchmark and test diagnostics](benchmark.md)
- [Native core contract](native/svara-core.md)

## Project and process

- [Architecture](../ARCHITECTURE.md)
- [Roadmap](roadmap.md)
- [Roadmap to 1.0](roadmap-1.0.md)
- [Stability and versioning](stability.md)
- [Contributing](../CONTRIBUTING.md)
- [RFC archive (historical proposals)](rfc/README.md)

## Status notes

- Current implemented version: **0.12.0** (pre-1.0).
- Target platform: Linux x86-64 static ELF.
- The compiler is self-hosted and bootstrapped from `seed/svarac`.
- Legacy keyword/builtin aliases were removed in 0.11.0; use the English names documented here.
- 0.12.0 adds `unsafe` gating for pointer dereference/index/field access and low-level builtins, natural aggregate copy/layout behavior, zero-length arrays, division/missing-return diagnostics, and deterministic runtime division traps. It is still pre-1.0 and not a full memory-safety or type-safety guarantee.
