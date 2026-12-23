# Seed Freeze Policy

The committed `seed/svarac` is the bootstrap anchor for the project.

## Rules

- Do not replace `seed/svarac` casually.
- Any seed rotation must be explicit and documented.
- A rotated seed must be produced from the bootstrap chain (`seed -> gen2 -> gen3`) with identical `gen2/gen3` and fixpoint evidence (`seed == gen2 == gen3` after rotation).
- Update `seed/SHA256` to the new seed SHA-256; `seed/SHA256` is the single source of truth for the expected digest.
- Record the evidence in `CHANGELOG.md`, `docs/bootstrap.md`, `docs/native/bootstrap.md`, `docs/native/svara-core.md`, and `docs/benchmark.md`.

## Why

The seed is the trust anchor for reproducibility. Rotating it without evidence breaks auditability.

## Rotation checklist

1. Compile the candidate compiler from the current seed (`./bootstrap build`) and verify `gen2 == gen3` byte-for-byte, and for a candidate fixpoint verify the next generation equals it (`gen3 == gen4`).
2. Run `./bootstrap test`, `./bootstrap examples`, and formatter checks on the candidate.
3. Copy the verified fixpoint `build/native/svarac-gen2`/`gen3` to `seed/svarac` and keep it executable.
4. Update `seed/SHA256` to the new seed SHA-256 (no hardcoded hash in `tools/bootstrap.svr`).
5. Recompile `bootstrap` with the new seed and rerun `./bootstrap build` to confirm `seed == gen2 == gen3` and bootstrap tool determinism.
6. Update recorded hashes and sizes in `docs/bootstrap.md`, `docs/native/bootstrap.md`, `docs/native/svara-core.md`, `docs/benchmark.md`, `README.md`, and `CHANGELOG.md` as needed.
7. Run the full test, formatter, installer/wrapper, and CI hygiene checks before committing the rotation.
