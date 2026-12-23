# Svara Documentation

This documentation describes the **implemented** Svara Core compiler in this repository (version 0.13.0). It is intentionally explicit about what works today versus what is planned.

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
- [Audit and 0.13 design plan](audit-0.13-plan.md)
- [Stability and versioning](stability.md)
- [Contributing](../CONTRIBUTING.md)
- [RFC archive (historical proposals)](rfc/README.md)

## Status notes

- Current implemented version: **0.13.0** (pre-1.0).
- Target platform: Linux x86-64 static ELF.
- The compiler is self-hosted and bootstrapped from `seed/svarac`; its expected digest is recorded in `seed/SHA256`.
- Legacy keyword/builtin aliases were removed in 0.11.0; use the English names documented here.
- 0.13.0 is contract and failure-safety hardening: exact entry-point validation, reserved builtin/primitive names, byte-verified keyword/builtin lookup, checked compiler resources and output I/O (exit codes 5/6), complete first-phase `unsafe` gates (pointer arithmetic/comparisons, address-of, and raw-pointer I/O/string builtin roles) with unsigned pointer ordering, exact numeric literal and shift rules (errors 125/126), `--check`, manifest/golden tests, and centralized metadata. It is still pre-1.0 and not a full memory-safety or type-safety guarantee.
