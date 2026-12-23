# Bootstrap and Reproducibility

Svara uses a seed-based bootstrap to keep the compiler self-hosted.

## Bootstrap chain

1. `seed/svarac` (committed binary) compiles `compiler/modules/` in order (`core`, `lexer`, `parser`, `types`, `emitter`, `codegen`, `elf`, `diagnostics`) followed by `compiler/main.svr` into `build/native/svarac-gen2`.
2. `gen2` compiles the same sources into `build/native/svarac-gen3`.
3. `gen2` and `gen3` must be byte-identical.

`bootstrap build` also compiles `tools/bootstrap.svr` with `gen2` and `gen3` and verifies those binaries are byte-identical.

## Commands

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
./bootstrap test
./bootstrap examples
```

- `bootstrap build` checks the seed digest, performs the two compiler builds, compares `gen2`/`gen3`, and compares the gen2/gen3-built bootstrap tool binaries.
- `bootstrap test` reads `tests/native.manifest`, verifies every physical `tests/native/*.svr` is registered, runs positive and negative tests on gen2/gen3, compares full negative stderr against golden `tests/native/<name>.err` files, checks `--check` behavior, runs multifile and CLI/resource/output tests, and verifies version/seed metadata agreement.
- `bootstrap examples` compiles examples with gen2 and gen3, compares binaries, and runs both expecting exit 0.

## Seed policy

- The seed binary is Linux x86-64.
- The expected seed SHA-256 is recorded in `seed/SHA256` (single source of truth; the bootstrap tool no longer hardcodes a seed hash).
- `bootstrap build` checks `sha256(seed/svarac)` against `seed/SHA256` before building.
- A seed rotation is only valid when the new compiler was produced through the bootstrap chain with `gen2 == gen3` evidence, the rotated `seed/SHA256` is updated, and the full test/examples/format checks pass on the rotated seed.
- The 0.13.0 seed was deliberately rotated to the fixpoint compiler after confirming `seed -> gen2 -> gen3` are byte-identical. The previous 0.12.0 seed hash (`b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`) remains in Git history and the changelog.

## Reproducibility notes

- Target artifact is a static ELF Linux x86-64 binary.
- The project avoids external language toolchains in the main build path.
- CI enforces repository hygiene (no `.rs`, no `Makefile`, no shell scripts other than `install.sh`), diagnostics-table freshness, metadata consistency, and seed digest matching.

## Current recorded hashes (0.13.0)

- `sha256(seed/svarac)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`
- `sha256(gen2)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`
- `sha256(gen3)` = `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`

All three match, and `seed/SHA256` contains the same digest.
