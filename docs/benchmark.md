# Bootstrap and Test Diagnostics

The numbers in this document are **informational diagnostics**, not performance claims.

Svara prioritizes a small, auditable, byte-for-byte reproducible bootstrap. Speed is not the primary goal, but large regressions should be visible.

## How to measure

From the repository root:

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
time ./bootstrap build     # seed -> gen2 -> gen3 + byte comparison
time ./bootstrap test      # manifest/golden corpus + multifile/CLI/resource tests
time ./bootstrap examples  # examples on gen2 and gen3
wc -c seed/svarac build/native/svarac-gen2 compiler/main.svr compiler/modules/*.svr
sha256sum seed/svarac build/native/svarac-gen2 build/native/svarac-gen3
```

`build` verifies `seed/svarac` against `seed/SHA256`, compiles the compiler source (`compiler/modules/*.svr` then `compiler/main.svr`) twice (seed -> gen2, gen2 -> gen3), compares bytes, and checks that `tools/bootstrap.svr` compiles identically with gen2 and gen3. `test` reads `tests/native.manifest`, checks corpus/golden registration, compiles the native corpus with gen2 and gen3 while comparing binaries, runs positives, checks negatives for expected exit code, error token, full golden stderr (`tests/native/<name>.err`), and `--check` equivalence, and runs multifile, CLI/resource/output-limit, and metadata/seed checks.

## Reference snapshot (2026-12-23, local container)

Environment: Linux x86-64 container. Numbers will vary by machine; compare trends, not exact milliseconds.

| Metric | Value |
|---|---:|
| `./bootstrap build` | ~0.15 s |
| `./bootstrap test` | ~0.34 s |
| `./bootstrap examples` | ~0.01 s |
| Native test corpus | 116 files (45 positive/run + 71 negative compile-fail with golden `.err` snapshots) + 1 multifile driver test |

| Artifact | Size (bytes) |
|---|---:|
| `seed/svarac` | 258569 |
| `svarac-gen2` / `svarac-gen3` | 258569 |
| `bootstrap` (bootstrap tool) | 60545 |
| `svara-fmt` (from `tools/format.svr`) | 6998 |
| `compiler/main.svr` + `compiler/modules/*.svr` (source) | 275143 |
| `tools/bootstrap.svr` (source) | 51582 |
| `tools/format.svr` (source) | 6959 |

Largest compiler source modules (current):

| File | Size (bytes) |
|---|---:|
| `compiler/modules/codegen.svr` | 64097 |
| `compiler/modules/parser.svr` | 58079 |
| `compiler/modules/types.svr` | 27456 |
| `compiler/modules/diagnostics.svr` | 18899 |
| `compiler/main.svr` | 16204 |
| `compiler/modules/lexer.svr` | 11196 |
| `compiler/modules/core.svr` | 9742 |
| `compiler/modules/emitter.svr` | 7965 |
| `compiler/modules/elf.svr` | 2964 |

| Hash | Value |
|---|---|
| `sha256(seed/svarac)` | `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479` |
| `sha256(gen2)` | `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479` |
| `sha256(gen3)` | `0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479` |
| `sha256(bootstrap)` | `745b70cd7cd7dba4a3ac467265caec9e0efa95378c0e7d3d1d90cb9bc0cf7fff` |

## Notes

- The 2026-12-23 measurement (0.13.0) includes the contract/failure-safety release: entry/namespace validation, checked compiler resources and output I/O (exit codes 5/6), complete first-phase `unsafe` gates with unsigned pointer ordering, numeric literal/shift rules, `--check`, manifest/golden tests, centralized metadata, and the deliberate seed rotation to the fixpoint compiler (`seed == gen2 == gen3`).
- Historical seed snapshots from Git history: 0.8.0 `seed/svarac` = 126664 bytes (`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`), 0.9.0 = 180768 bytes (`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`), 0.10.0 = 200978 bytes (`9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`), 0.11.0 = 199041 bytes (`5bbfa89a94f033b59d60c98d27cef5f4b7d35df801c0362af69cc0ece79e275a`), 0.12.0 = 213736 bytes (`b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`).
- These numbers are **not** a general language benchmark: no optimization passes, no runtime benchmarks, and no cross-platform comparison.
- If a change makes build/test much slower or binaries much larger, note it in the PR/commit with a before/after measurement.
