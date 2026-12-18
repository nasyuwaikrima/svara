# Svara Documentation

This documentation describes the **implemented** Svara Core compiler in this repository (version 0.11.0). It is intentionally explicit about what works today versus what is planned.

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

- Current implemented version: **0.11.0** (pre-1.0).
- Target platform: Linux x86-64 static ELF.
- The compiler is self-hosted and bootstrapped from `seed/svarac`.
- Legacy keyword/builtin aliases were removed in 0.11.0; use the English names documented here.
