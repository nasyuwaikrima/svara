# RFC-006 — Compiler Evolution

| Field | Value |
|---|---|
| RFC | 006 |
| Title | Compiler Evolution |
| Status | **Historical proposal / draft; direct codegen retained** |
| Draft date | 2026-12-16 |
| Depends on | RFC-002, RFC-003, RFC-004, RFC-005 |

> **Implementation note (0.13.0):** The compiler still uses direct AST-to-x86-64 code generation with no IR/optimizer, modular source under `compiler/main.svr` + `compiler/modules/*`. 0.13.0 adds `--check`, checked compiler resource/capacity handling (error 129, exit 5), checked ELF output with partial-write retry/cleanup (exit 6), complete first-phase `unsafe` gates with unsigned pointer ordering, exact numeric literal/shift rules, manifest/golden diagnostics, and centralized metadata in `core.svr`/`seed/SHA256`. See [../roadmap.md](../roadmap.md) and [../roadmap-1.0.md](../roadmap-1.0.md).

## 1. Summary

RFC-006 compares compiler architecture options for the native self-hosted compiler: continue direct codegen, introduce a thin IR, or move to a full SSA/backend framework.

## 2. Baseline condition (at drafting time)

- Self-hosted compiler in Svara with lexer/parser/type checking and direct AST-to-x86-64 codegen.
- Native static ELF output without libc; codegen writes machine code bytes directly.
- Deterministic bootstrap fixpoint from seed.
- Multi-file support added later (0.10.0) as concatenated compilation unit.

## 3. Goals

- Keep bootstrap deterministic and self-hostable.
- Make correctness/diagnostics improvements feasible.
- Improve ABI/layout support incrementally.
- Avoid premature optimizer complexity.

## 4. Non-goals (initial)

- Full optimizing compiler early.
- LLVM/Cranelift or external codegen backend.
- Multiple targets simultaneously.
- IR framework with complex passes.

## 5. Architecture options

- **Option A — direct codegen (continue)**: simplest, keeps self-hosted compiler small, deterministic output; harder optimization and complex ABI handling.
- **Option B — thin IR**: structured/lowered intermediate representation for better checking/layout/ABI and modest optimizations; moderate complexity.
- **Option C — full SSA/backend framework**: strong optimization/multi-target potential, but very large scope incompatible with near-term bootstrap simplicity.

## 6. Recommendation (initial)

Continue Option A for the stabilization line; add targeted helper layers (type/layout/emission) as needed. Consider a thin IR (Option B) after semantics/ABI stabilize and before serious optimization work.

## 7. Anticipated technical changes (proposal)

- More systematic type/layout validation and diagnostics.
- Clear aggregate ABI rules and tests.
- Optional basic peephole/constant optimizations later.
- Structured module layout for maintainability (done in 0.10.0/0.11.0).

## 8. Determinism

- Generated ELF must avoid nondeterministic metadata (timestamps/paths/build IDs).
- Bootstrap fixpoint must remain verifiable.
- Codegen changes require seed rotation evidence when they change output.

## 9. Verification criteria

- Deterministic `gen2 == gen3`.
- Corpus tests catch semantic regressions.
- New features covered by positive/negative tests and docs.
- No external toolchain dependency.

## 10. Open questions (historical)

- When to introduce a thin IR.
- Optimization scope/benchmarking.
- Multi-target strategy (deferred).
- Whether to expose more low-level builtins vs library code.
