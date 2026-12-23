# RFC-001 — Language Charter

| Field | Value |
|---|---|
| RFC | 001 |
| Title | Language Charter |
| Status | **Historical proposal / draft; principles partly adopted in 0.8.0–0.13.0** |
| Author | Svara design team (AI-assisted draft for review) |
| Draft date | 2026-12-16 |
| Depends on | Initial baseline recommendations |
| Affects | RFC-002, RFC-003, RFC-004, RFC-005, RFC-006, RFC-007 |

> **Implementation note (0.13.0):** This document remains a historical design proposal. For the implemented language subset, see [../syntax.md](../syntax.md), [../types.md](../types.md), [../stdlib.md](../stdlib.md), [../diagnostics.md](../diagnostics.md), and [../../docs/native/svara-core.md](../native/svara-core.md). 0.13.0 added exact entry/namespace validation, complete first-phase `unsafe` gates (pointer arithmetic/comparisons, address-of, and raw-pointer I/O/string builtin roles), exact numeric literal/shift rules, `--check`, and resource/output failure contracts, while still remaining pre-1.0. For remaining work toward 1.0, see [../roadmap-1.0.md](../roadmap-1.0.md).

## 1. Summary

RFC-001 frames Svara as a **systems programming language**: international English syntax, statically typed, native-compiled, with explicit memory and ABI control. It sets decision boundaries for later RFCs rather than final syntax/layout details.

## 2. Baseline reality (at drafting time)

- Self-hosted compiler in Svara, modular source (`compiler/main.svr` + `compiler/modules/*` as of 0.10.0+).
- Frozen seed binary `seed/svarac` with deterministic fixpoint `sha256(gen2) == sha256(gen3)`.
- Target: Linux x86-64, static ELF64, no libc/runtime in generated binaries.
- Bootstrap/test tooling written in Svara (`tools/bootstrap.svr`).
- No Rust/Cargo/assembler/linker in the main build path.

Implication: every design decision must respect bootstrap viability, determinism, and implementability in a small self-hosted compiler.

## 3. Agreed baseline (proposal)

1. A language/semantic redesign release (not all features at once), with explicit cut-list.
2. Initial memory model: manual memory + explicit `unsafe` boundary (manual does not mean "all unsafe by default").
3. Initial error model: concrete error representation; generic `Result<T,E>` deferred.
4. Bootstrap migration must be mechanically verifiable, with dual-parser only as a comparison option.

## 4. Proposal decisions

### D1.1 — Language identity

Svara targets systems/infrastructure/tooling programmers and compiler/runtime contributors who need small, predictable native Linux binaries. Not primarily dynamic scripting, GC-dependent web apps, or framework-first ergonomics.

Open question: "general-purpose systems language" vs "focused systems language" for 1.0.

### D1.2 — Design principles (normative priority)

1. Correctness and predictability (static semantics, no hidden conversions/effects).
2. Bootstrap/self-hosting viability.
3. Determinism and auditability.
4. Memory/control transparency (layout/allocation understandable).
5. Ergonomics.
6. Feature breadth.

Conflict rule: if ergonomics conflicts with predictability/bootstrap, ergonomics loses.

### D1.3 — Platform anchor

- Anchor: Linux x86-64, System V AMD64 ABI, ELF64 static executable.
- No libc dependency for generated outputs.
- Other targets are research only, not a 0.8 promise.

### D1.4 — Versioning and breaking changes

- Separate language version and compiler version.
- 0.x breaking changes allowed, but each needs specification, migration guide, tests, bootstrap/fixpoint evidence, and seed impact notes.
- No silent breaking changes in patch releases.
- Pre-1.0 gates: stable documented grammar; stable memory/type model; documented deterministic bootstrap; stable minimum core library; conformance suite; post-1.0 compatibility policy.

### D1.5 — `unsafe` policy

- Safe by default: safe code should not perform operations whose definition permits memory corruption without `unsafe`.
- `unsafe` is an explicit, limited capability marker, not "disable all rules".
- Candidate unsafe operations: raw pointer dereference, pointer arithmetic, unproven pointer/integer casts, raw representation access, syscall/FFI, unchecked views from raw pointers.

Open questions: granularity (`unsafe {}` vs `unsafe fn` vs per-operation) and whether `syscall` is exposed directly as an unsafe intrinsic or wrapped.

### D1.6 — Bootstrap and seed policy

Invariants:

- Self-hosting: Svara compiler builds itself.
- Determinism: `sha256(gen2) == sha256(gen3)` for the same source.
- Seed is verifiable (recorded hash, documented rotation procedure).
- Main build does not depend on another language toolchain.

Old seeds are not assumed to understand new syntax. Bootstrap migrations should use a mechanically verifiable transitional artifact (source translator or bridge). Seed rotation is a controlled event: identified commit, updated hash, recorded reason and evidence.

## 5. Scope proposal (historical cut-list)

In scope: international English syntax/grammar, value/aggregate model, binding mutability, fundamental types (`i64`/`u8`/`bool`/pointers/arrays/structs/`usize`/`isize`), manual memory + raw pointers + `unsafe`, concrete error representation, `if/while/for`, functions with explicit signatures, bootstrap + migration procedure, minimum `svarac` tooling, grammar/semantic docs.

Deferred: generics, generic `Result`, ownership/borrowing, traits, modules/packages, concurrency/async, multi-target backend, large IR/optimizer pipeline, formatter/LSP/package manager maturity, floats (at drafting time).

Non-goals: source compatibility with old Svara syntax, dynamic interpreter behavior compatibility, GC/RC as primary model, dynamic runtime-tagged semantics, matching Rust/Zig/C feature breadth at once.

## 6. Impact on compiler 0.7.0 (historical)

- Compiler source migrated to modular layout over later releases; old paths are historical.
- Lexer/parser/type checker/codegen/ELF writer retained and strengthened incrementally.
- Seed only replaced through controlled rotation with fixpoint evidence.
- Tests, docs, examples migrated to the international surface.

## 7. Acceptance criteria (historical)

- Normative terms (`safe`, `unsafe`, `anchor platform`, `breaking change`, `bootstrap fixpoint`) have working definitions.
- Cut-list (in/deferred/non-goal) is explicit.
- RFC dependency map exists.
- Migration/seed policy preserves determinism.
- Critical open questions have owners.

## 8. Rejected alternatives (temporary)

- Keep the legacy syntax and add systems features: rejected for the international target and dual-design burden.
- Design the "ideal language" (generics/ownership/modules/async) immediately: fails bootstrap/simplicity constraints.
- Replace the compiler with Rust/LLVM: loses proven self-hosted deterministic bootstrap advantage.
- Split compiler into modules before language redesign: desirable long-term, not a prerequisite.

## 9. Open questions (historical)

- O1.1 1.0 positioning (general-purpose vs focused systems).
- O1.2 Is "zero-cost abstraction" normative or guidance?
- O1.3 OS/syscall abstraction layer from 0.8?
- O1.4 Bridge/compiler/language version naming.
- O1.5 `unsafe` granularity.
- O1.6 `syscall` as unsafe intrinsic vs API.
- O1.7 Bootstrap transitional artifact shape.
- O1.8 Concrete enum in 0.8?
- O1.9 `usize/isize` mandatory in 0.8?
- O1.10 Floats deferred in 0.8?
