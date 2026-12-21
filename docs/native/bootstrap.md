# Native Bootstrap (Current)

## Chain

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
```

`bootstrap build` performs:

1. Verify `seed/svarac` SHA-256 matches the recorded hash.
2. Compile `compiler/modules/` (`core`, `lexer`, `parser`, `types`, `emitter`, `codegen`, `elf`, `diagnostics`) followed by `compiler/main.svr` with `seed/svarac` -> `build/native/svarac-gen2`.
3. Compile the same sources with `gen2` -> `build/native/svarac-gen3`.
4. Verify `gen2` and `gen3` are byte-identical.
5. Compile `tools/bootstrap.svr` with `gen2` and `gen3` and verify those binaries are identical.

## Evidence to record on seed rotation

- seed hash (before/after if rotated)
- gen2 hash
- gen3 hash
- confirmation that gen2 == gen3
- test corpus and examples result

## Current recorded seed/gen hash (0.12.0)

`b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`
