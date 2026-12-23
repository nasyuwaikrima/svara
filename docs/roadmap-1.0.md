# Roadmap to 1.0

This document tracks what is **already done** and what still remains before a `svarac 1.0.0` claim is justified.

- 0.9.0 through 0.13.0 were hardening releases, not 1.0.
- Current implemented version: **0.13.0**.
- The source of truth for implemented behavior is [syntax.md](syntax.md), [types.md](types.md), [stdlib.md](stdlib.md), [compiler.md](compiler.md), [diagnostics.md](diagnostics.md), and the compiler/tests in this repo.
- Broader design proposals remain in [rfc/](rfc/README.md) and are not implemented unless explicitly stated.

## Completed (through 0.13.0)

### Language/compiler
- [x] Self-hosted native compiler (Linux x86-64, static ELF).
- [x] Deterministic bootstrap (`seed -> gen2 -> gen3`, identical hash; 0.13.0 seed rotated to fixpoint with digest in `seed/SHA256`).
- [x] English-only keywords/builtins/diagnostics/docs (0.11.0 breaking cleanup).
- [x] Entry point contract: exact `main() -> i64` / `main(argc: i64, argv: i64) -> i64` validation, including explicit `unsafe fn main` (0.13.0).
- [x] Reserved builtin/primitive names (error 128) and exact-byte keyword/builtin lookup after hash prefilter (0.13.0).
- [x] Functions (including `unsafe fn`), recursion, explicit parameter types, `void` returns.
- [x] `let`, `let mut`, `const` bindings; type inference; zero-init; mutability enforcement.
- [x] C-like enums (no payload), optional explicit values, `Enum.Variant` access, value overflow diagnostics.
- [x] `i64`, `u8`, `bool`, `void`, `usize`/`isize` aliases, pointers `*T`/`*mut`/`*const`, fixed arrays (including zero-length arrays).
- [x] `if`/`else if`/`else`, `while`, C-style `for`, `break`, `continue`, `return`.
- [x] Arithmetic/bitwise/comparison/logical operators, short-circuiting, compound assignment, `as` casts.
- [x] Address-of (`&`, `&mut`), dereference, pointer arithmetic/index/field access, pointer comparisons; complete first-phase `unsafe` gates and unsigned pointer ordering (0.13.0).
- [x] Structs with natural alignment/padding, empty structs, and struct literals.
- [x] Fixed arrays with bounds checks (exit 134 on violation), including zero-length arrays.
- [x] Aggregate copy-by-value parameters, returns, and assignment with internal sret ABI (0.12.0).
- [x] Explicit `unsafe {}` and `unsafe fn`; pointer casts, pointer dereference/index/field access, pointer arithmetic/comparisons, address-of, low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), raw-pointer I/O/string builtin roles, and unsafe calls gated; scalar `print`, `close`, `exit`, `arg_count` safe (0.13.0).
- [x] Integer arithmetic promotion to `i64`; `u8` narrowing/wrapping on cast/storage/compound assignment (0.12.0).
- [x] Numeric literal range rules (error 125), `INT64_MIN` spelling, constant shift-bound checks (error 126), and runtime shift masking (0.13.0).
- [x] Constant division errors (102/122/123), deterministic runtime division traps (exit 136), and missing-return checking (error 124) (0.12.0).
- [x] Checked compiler resource/allocation/capacity failures (error 129, exit 5) and output I/O failures (exit 6) with partial-write retry/cleanup (0.13.0).
- [x] Multi-file compilation as a single compilation unit with per-file/total/file-count limits.
- [x] Rich English diagnostics with error codes, positions, expected/found, hints.

### Tooling
- [x] `--check` mode for validation without ELF output (0.13.0).
- [x] `bootstrap` tool (`build|test|examples|install|uninstall`) with manifest/golden tests, `--check` coverage, CLI/resource/output checks, and metadata/seed checks (0.13.0).
- [x] Conservative formatter (`svara-fmt`) with `--check`.
- [x] Installer/wrapper (`install.sh`, `svara`); wrapper `check` uses native `svarac --check`.
- [x] CI checks for bootstrap/tests/examples/format, wrapper smoke tests, forbidden files, diagnostics table freshness, metadata/seed consistency, and manifest/golden coverage.

### Docs/tests
- [x] Manifest-driven native test corpus (`tests/native.manifest`) with positive and negative cases plus multifile tests; 116 native cases in 0.13.0 (45 positive, 71 negative) with 71 golden stderr snapshots.
- [x] English documentation for implemented behavior (including diagnostics table and English RFC archive).
- [x] Permanent edge-case tests for unsafe gating, numeric/division semantics, missing returns, aggregate layout/ABI, zero-size aggregates (0.12.0), and entry/namespace/resource/numeric/shift rules (0.13.0).

## Required before 1.0 can be claimed

### Semantics and correctness
- [ ] Define and implement a coherent memory model (safe `str`/slice views or an explicit safe alternative).
- [ ] Full type-checking pass with clear soundness boundaries (including constant/enum rules); current checking remains interleaved with codegen and reports only the first error.
- [ ] Complete remaining `unsafe` rules beyond 0.13.0 gates (safe I/O/string wrappers, aliasing/lifetime contract, null/alignment/bounds policy).
- [ ] Decide whether aggregate equality/ordering is supported; currently rejected with error 113.
- [ ] Complete aggregate ABI policy beyond the internal convention (including whether any C/System V compatibility is in scope) and exhaustive tests for every aggregate shape.
- [ ] Finalize numeric model (`usize`/`isize` semantics, overflow policy beyond wrapping, casts, division edge cases; 0.13.0 implements exact literals/shifts and preliminary arithmetic rules).

### Language features (only if in 1.0 scope)
- [ ] Modules/imports with real name resolution (or explicitly defer from 1.0).
- [ ] Standard library scope defined and implemented (or explicitly minimal).
- [ ] Error-handling model decision (current low-level/builtin style vs tagged unions/Result).
- [ ] Decide whether `loop`, `match`, `defer`, `asm` are in scope for 1.0.

### Tooling and release
- [ ] Stable CLI contract and diagnostic format policy beyond 0.13.0 `--check`/exit codes.
- [x] Version/limits/seed metadata centralized (`compiler/modules/core.svr`, `seed/SHA256`) with consistency checks (0.13.0).
- [ ] Versioned release process with reproducible artifacts and checksums.
- [ ] Cross-platform/release targets decision (or explicitly Linux x86-64 only for 1.0).
- [x] Seed rotation procedure documented and exercised (checklist in [native/freeze.md](native/freeze.md)).

### Quality gates
- [x] Formatter idempotence and literal/comment preservation checks in CI.
- [x] Manifest/golden diagnostics coverage and `--check` gating (0.13.0).
- [ ] Expanded conformance tests (ABI, parser/type edge cases, diagnostics edge cases); 0.12.0/0.13.0 added initial coverage but the matrix is not exhaustive.
- [ ] Fuzz/property tests for parser/lexer/codegen where practical.
- [ ] No known correctness bugs in implemented 1.0-scope features.

## Non-goals / do not claim

- No borrow checker, generics, traits, closures, `defer`, floats, optimizer, or non-x86_64 backend unless implemented and documented.
- No "1.0" label until the 1.0 scope is explicitly met.
