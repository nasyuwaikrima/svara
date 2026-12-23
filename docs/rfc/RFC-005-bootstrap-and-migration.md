# RFC-005 — Bootstrap and Migration

| Field | Value |
|---|---|
| RFC | 005 |
| Title | Bootstrap and Migration |
| Status | **Historical proposal / partly executed through 0.8.0–0.13.0 seed rotations** |
| Draft date | 2026-12-16 |
| Depends on | RFC-001, RFC-004 |
| Affects | RFC-006, RFC-009, RFC-010 |

> **Implementation note (0.13.0):** The internationalization migration is complete in source/tools/tests/docs, and the seed was rotated to the final 0.13.0 fixpoint compiler. Current seed/gen2/gen3 hash: `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`, recorded in `seed/SHA256` (single source of truth). The bootstrap chain and manifest/golden corpus (including negative tests that assert compiler exit codes, error tokens, full stderr snapshots, and `--check` behavior) are the regression gate. See [../bootstrap.md](../bootstrap.md) and [../../docs/native/bootstrap.md](../native/bootstrap.md).

## 1. Summary

RFC-005 proposes how to migrate syntax/semantics without breaking self-hosting or determinism, and defines seed rotation and verification gates.

## 2. Problem

A seed compiler only understands the old syntax. New source cannot be compiled by the old seed directly. Options must preserve self-hosting, determinism, and auditability.

## 3. Transition options

- **Option A — mechanical source-to-source translator** (recommended default): deterministic mapping of old syntax to new syntax, verified by tests; use it to port compiler source, re-bootstrap, then remove the translator.
- **Option B — dual-frontend compiler bridge** temporarily accepts both syntaxes; more code complexity and risk of divergence.
- **Option C — manual re-bootstrap with a new seed**; rejected because it loses reproducible bootstrap evidence.

## 4. Recommendation

Prefer Option A mechanical translator for syntax changes; use a bootstrap bridge/procedure only as a secondary choice. Every step must produce fixpoint evidence.

## 5. Target bootstrap procedure (proposal)

- **Phase 0 — Preparation**: freeze design, record seed baseline/hashes, add characterization tests.
- **Phase 1 — Translator**: implement deterministic source translator for old syntax; test mappings.
- **Phase 2 — Port source**: translate compiler source to new syntax.
- **Phase 3 — Cross bootstrap**: old seed builds translated compiler (stage A/bridge), which then builds final source; verify determinism.
- **Phase 4 — Seed rotation**: explicit controlled seed replacement using verified gen2; update recorded hash in bootstrap tool; record evidence.
- **Phase 5 — Cleanup**: remove translator/legacy aliases; keep corpus green; update docs.

## 6. Verification gates

- `sha256(gen2) == sha256(gen3)` for the compiler.
- Bootstrap tool determinism across gen2/gen3.
- Test corpus passes on gen2 and gen3.
- Examples/format checks pass.
- Forbidden-file checks pass (no extra languages/toolchains).
- Seed hash check and commit-level evidence.

## 7. Migration artifacts (proposal)

- Bootstrap tool, compiler modules/main, tests, examples, docs, installer/wrapper references, CI workflows.
- All references to old file names/keywords updated or removed.

## 8. Risks

- Silent semantic mismatches during translation.
- Stale aliases surviving in docs/tools/tests.
- Bootstrap deadlock if seed cannot parse new sources.
- Determinism regression from codegen changes.

Mitigations: translator tests, stage-A bootstrap, fixpoint checks, corpus, explicit seed rotation with recorded hashes.

## 9. Mechanical source migration strategy

Map identifiers/keywords/token forms deterministically; preserve formatting/comments where practical; validate with seed compilation and tests; commit translator outputs reviewed.

## 10. Acceptance criteria (historical)

- Old syntax/tools/tests/docs fully migrated or removed.
- Seed rotation done with evidence and updated hash.
- No external language/toolchain dependency in main build.
- Corpus and bootstrap deterministic.

## 11. Open questions (historical)

- Translator implementation language (host script vs Svara tool) vs no external-language rule; ultimately legacy tooling was removed from HEAD and seed/tools are self-hosted.
- Handling semantic changes beyond syntax mapping (const, unsafe, types) across stages.
- How long to keep old aliases (resolved: removed in 0.11.0).
