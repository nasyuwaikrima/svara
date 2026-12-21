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

## Seed policy

- The seed binary is Linux x86-64.
- The expected seed hash is recorded in `tools/bootstrap.svr` (`fill_hash_seed`).
- `bootstrap build` checks the seed hash before building.
- A seed rotation is only valid when the new compiler was produced through the bootstrap chain and the new seed/gen2/gen3 evidence is recorded.

## Reproducibility notes

- Target artifact is a static ELF Linux x86-64 binary.
- The project avoids external language toolchains in the main build path.
- CI also enforces repository hygiene (no `.rs`, no `Makefile`, no shell scripts other than `install.sh`).

## Current recorded hashes (0.12.0)

- `sha256(seed/svarac)` = `b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`
- `sha256(gen2)` = `b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`
- `sha256(gen3)` = `b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`
