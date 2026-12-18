# Seed Freeze Policy

The committed `seed/svarac` is the bootstrap anchor for the project.

## Rules

- Do not replace `seed/svarac` casually.
- Any seed rotation must be explicit and documented.
- A rotated seed must be produced from the bootstrap chain (`seed -> gen2 -> gen3`) with identical `gen2/gen3`.
- Update `fill_hash_seed` in `tools/bootstrap.svr` to the new seed hash.
- Record the evidence in `CHANGELOG.md` / release notes.

## Why

The seed is the trust anchor for reproducibility. Rotating it without evidence breaks auditability.

## Rotation checklist

1. Compile the candidate compiler from the current seed (`./bootstrap build`) and verify `gen2 == gen3` byte-for-byte.
2. Run `./bootstrap test`, `./bootstrap examples`, and formatter checks on the candidate.
3. Copy the verified `build/native/svarac-gen2` to `seed/svarac` and keep it executable.
4. Update `fill_hash_seed` in `tools/bootstrap.svr` to the new seed SHA-256.
5. Recompile `bootstrap` with the new seed and rerun `./bootstrap build` to confirm the rotated fixpoint.
6. Update recorded hashes in `docs/bootstrap.md`, `docs/native/bootstrap.md`, `docs/native/svara-core.md`, `docs/benchmark.md`, and `CHANGELOG.md`.
7. Run the full test, formatter, installer/wrapper, and CI hygiene checks before committing the rotation.
