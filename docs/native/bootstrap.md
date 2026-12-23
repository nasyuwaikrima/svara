# Native Bootstrap (Current)

## Chain

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
```

`bootstrap build` performs:

1. Verify `seed/svarac` SHA-256 matches the digest in `seed/SHA256`.
2. Compile `compiler/modules/` (`core`, `lexer`, `parser`, `types`, `emitter`, `codegen`, `elf`, `diagnostics`) followed by `compiler/main.svr` with `seed/svarac` -> `build/native/svarac-gen2`.
3. Compile the same sources with `gen2` -> `build/native/svarac-gen3`.
4. Verify `gen2` and `gen3` are byte-identical.
5. Compile `tools/bootstrap.svr` with `gen2` and `gen3` and verify those binaries are identical.

`bootstrap test` runs the manifest-driven native corpus (`tests/native.manifest`) with golden stderr snapshots (`tests/native/<name>.err`), `--check` validation on positives/negatives, multifile tests, CLI/resource/output-limit checks, and metadata/seed consistency checks.

## Evidence to record on seed rotation

- seed hash (before/after if rotated) and updated `seed/SHA256`
- gen2 hash
- gen3 hash
- confirmation that `seed == gen2 == gen3` and `gen2 == gen3`
- test corpus and examples result

## Current recorded seed/gen hash (0.13.0)

- `sha256(seed/svarac)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`
- `sha256(gen2)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`
- `sha256(gen3)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`

The 0.13.0 rotation replaced the 0.12.0 seed (`b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`) after the new compiler demonstrated a byte-identical fixpoint (`gen3 == gen4`) and all manifest/golden tests and examples passed.
