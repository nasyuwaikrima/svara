# RFC-009 — Implementation Plan (Design-Only)

| Field | Value |
|---|---|
| RFC | 009 |
| Title | Implementation Plan (Design-Only) |
| Status | **Historical design proposal; later work executed in simplified form through 0.10.0–0.13.0** |
| Draft date | 2026-12-16 |
| Depends on | RFC-001..008 |

> **Implementation note (0.13.0):** This plan was a pre-implementation design checklist. Actual evolution completed through 0.13.0: international English surface, modular compiler source, multi-file driver, diagnostics, seed rotations, tools/tests/docs migration, unsafe gating for pointer dereference/index/field access and low-level builtins, aggregate copy/ABI behavior, numeric/division hardening, missing-return checks, complete first-phase unsafe gates (pointer arithmetic/comparisons, address-of, raw-pointer I/O/string builtins), exact literal/shift rules, `--check`, manifest/golden tests, checked resources/output I/O, and centralized metadata. Remaining work is tracked in [../roadmap.md](../roadmap.md) and [../roadmap-1.0.md](../roadmap-1.0.md).

## 1. Purpose

Plan phased implementation of the redesigned language/compiler without violating bootstrap determinism. Design-only; no code changes approved by this RFC alone.

## 2. Prerequisites before code

- Accept RFC-001..008 decisions.
- Freeze seed baseline hash and deterministic verification procedure.
- Ensure corpus/tests cover current behavior (positive + negative).
- Agree migration mapping and documentation policy.

## 3. Proposed work phases

### Phase D — Design (now)

- Resolve open questions in RFC-003/004/005/006/007/008.
- Record decisions and migration mapping.

### Phase 0 — Test baseline (no language behavior change)

- Record baseline hashes; characterize tests; CI guard for forbidden files.
- Confirm deterministic bootstrap.

### Phase 1 — Mechanical translator (old syntax)

- Build deterministic old->new source translator or bootstrap bridge.
- Tests for mappings; no seed change yet.

### Phase 2 — Grammar/lexer specification

- Finalize grammar, keyword set, literals, comments, operators.
- Implement lexer changes and tests.

### Phase 3 — Parser + AST

- Implement declarations, statements, expressions, types, structs/enums.
- Negative parser tests and diagnostics.

### Phase 4 — Semantic/type checker

- Implement compatibility, casts, builtin validation, constant evaluation, unsafe checks.
- Add positive/negative type tests.

### Phase 5 — Codegen/ABI/layout

- Implement struct/enum layout, pointers, bounds checks, aggregate ABI.
- Keep determinism; add tests per feature.

### Phase 6 — Migrate repo source

- Translate compiler source, tools, tests, examples, docs to new surface.
- Keep old aliases out (or temporary transition explicitly tracked).

### Phase 7 — Cross bootstrap and seed rotation

- Bootstrap old seed -> stage/gen2 -> gen3; verify identical hashes.
- Rotate seed with recorded evidence and updated bootstrap hash.

### Phase 8 — Cleanup

- Remove translators/legacy paths/aliases; verify docs/tests/CI.
- Record release notes/changelog.

## 4. Syntax migration matrix (early)

Historical keyword/identifier mapping: legacy keywords and builtins -> English names; file/directory names -> English paths; compiler source modularized. See [../../CHANGELOG.md](../../CHANGELOG.md) for the actual 0.8.0, 0.11.0, and 0.12.0 changes.

## 5. Main risks

- Bootstrap deadlock; determinism regression; stale outputs/source caches; hidden semantic changes; docs drift.
- Mitigation: fixpoint evidence each step, corpus tests, docs updates, seed hash checks, clean builds.

## 6. Approval checklist

- Decisions recorded and mapped to code/tests/docs.
- Migration tool/bridge verified.
- Bootstrap/test evidence reproducible.
- No unapproved breaking changes.

## 7. Non-actions at this stage

- No seed rotation without evidence.
- No multi-target/optimizer scope creep.
- No external language/toolchain dependency.
