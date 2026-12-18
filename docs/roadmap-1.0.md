# Roadmap to 1.0

This document tracks what is **already done** and what still remains before a `svarac 1.0.0` claim is justified.

- 0.9.0 and 0.10.0 were hardening releases, not 1.0.
- Current implemented version: **0.11.0**.
- The source of truth for implemented behavior is [syntax.md](syntax.md), [types.md](types.md), [stdlib.md](stdlib.md), [diagnostics.md](diagnostics.md), and the compiler/tests in this repo.
- Broader design proposals remain in [rfc/](rfc/README.md) and are not implemented unless explicitly stated.

## Completed (through 0.11.0)

### Language/compiler
- [x] Self-hosted native compiler (Linux x86-64, static ELF).
- [x] Deterministic bootstrap (`seed -> gen2 -> gen3`, identical hash).
- [x] English-only keywords/builtins/diagnostics/docs (0.11.0 breaking cleanup).
- [x] Entry point is `main` only; `main(argc, argv)` supported.
- [x] Functions (including `unsafe fn`), recursion, explicit parameter types, `void` returns.
- [x] `let`, `let mut`, `const` bindings; type inference; zero-init; mutability enforcement.
- [x] C-like enums (no payload), optional explicit values, `Enum.Variant` access.
- [x] `i64`, `u8`, `bool`, `void`, `usize`/`isize` aliases, pointers `*T`/`*mut`/`*const`, fixed arrays.
- [x] `if`/`else if`/`else`, `while`, C-style `for`, `break`, `continue`, `return`.
- [x] Arithmetic/bitwise/comparison/logical operators, short-circuiting, compound assignment, `as` casts.
- [x] Address-of (`&`, `&mut`), dereference, pointer arithmetic/index/field access.
- [x] Structs with natural alignment/padding and struct literals.
- [x] Fixed arrays with bounds checks (exit 134 on violation).
- [x] Basic struct/array by-value parameters, returns, and assignment (tested cases).
- [x] Explicit `unsafe {}` and `unsafe fn`; pointer casts and unsafe calls gated.
- [x] Multi-file compilation as a single compilation unit.
- [x] Rich English diagnostics with error codes, positions, expected/found, hints.

### Tooling
- [x] `bootstrap` tool (`build|test|examples|install|uninstall`).
- [x] Conservative formatter (`svara-fmt`) with `--check`.
- [x] Installer/wrapper (`install.sh`, `svara`).
- [x] CI checks for bootstrap/tests/examples/format, wrapper smoke tests, and forbidden files.

### Docs/tests
- [x] Native test corpus with positive and negative (`*_fail`) cases plus multifile tests.
- [x] English documentation for implemented behavior (including diagnostics table and English RFC archive).

## Required before 1.0 can be claimed

### Semantics and correctness
- [ ] Define and implement a coherent memory model (slices/`str` or an explicit safe alternative).
- [ ] Full type-checking pass with clear soundness boundaries (including constant/enum rules).
- [ ] Complete `unsafe` rules (pointer dereference/index/field access gating, builtins policy), enforced by compiler.
- [ ] Full aggregate ABI/calling convention specification and exhaustive tests for every struct/array shape.
- [ ] Numeric model clarified (`usize/isize` semantics, overflow behavior, casts, division edge cases).

### Language features (only if in 1.0 scope)
- [ ] Modules/imports with real name resolution (or explicitly defer from 1.0).
- [ ] Standard library scope defined and implemented (or explicitly minimal).
- [ ] Error-handling model decision (current low-level/builtin style vs tagged unions/Result).
- [ ] Decide whether `loop`, `match`, `defer`, `asm` are in scope for 0.12/1.0.

### Tooling and release
- [ ] Stable CLI contract and diagnostic format policy.
- [ ] Versioned release process with reproducible artifacts and checksums.
- [ ] Cross-platform/release targets decision (or explicitly Linux x86-64 only for 1.0).
- [x] Seed rotation procedure documented and exercised (checklist in [native/freeze.md](native/freeze.md)).

### Quality gates
- [x] Formatter idempotence and literal/comment preservation checks in CI.
- [ ] Expanded conformance tests (ABI, parser/type edge cases, diagnostics edge cases).
- [ ] Fuzz/property tests for parser/lexer/codegen where practical.
- [ ] No known correctness bugs in implemented 1.0-scope features.

## Non-goals / do not claim

- No borrow checker, generics, traits, closures, `defer`, floats, optimizer, or non-x86_64 backend unless implemented and documented.
- No "1.0" label until the 1.0 scope is explicitly met.
