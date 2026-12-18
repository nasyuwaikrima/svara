# Bootstrap and Test Diagnostics

The numbers in this document are **informational diagnostics**, not performance claims.

Svara prioritizes a small, auditable, byte-for-byte reproducible bootstrap. Speed is not the primary goal, but large regressions should be visible.

## How to measure

From the repository root:

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
time ./bootstrap build     # seed -> gen2 -> gen3 + byte comparison
time ./bootstrap test      # native corpus + multifile tests on gen2/gen3
time ./bootstrap examples  # examples on gen2 and gen3
wc -c seed/svarac build/native/svarac-gen2 compiler/main.svr compiler/modules/*.svr
sha256sum seed/svarac build/native/svarac-gen2 build/native/svarac-gen3
```

`build` compiles the compiler source (`compiler/modules/*.svr` then `compiler/main.svr`) twice (seed -> gen2, gen2 -> gen3) and compares bytes. `test` compiles the native corpus with gen2 and gen3, compares binaries, runs them, then runs the multifile tests in `tests/multifile/`.

## Reference snapshot (2026-12-18, local container)

Environment: Linux x86-64 container. Numbers will vary by machine; compare trends, not exact milliseconds.

| Metric | Value |
|---|---:|
| `./bootstrap build` | ~0.09 s |
| `./bootstrap test` | ~0.06 s |
| Native test corpus | 49 files (27 positive + 22 negative) + 1 multifile driver test |

| Artifact | Size (bytes) |
|---|---:|
| `seed/svarac` | 199041 |
| `svarac-gen2` / `svarac-gen3` | 199041 |
| `bootstrap` (bootstrap tool) | 30711 |
| `svara-fmt` (from `tools/format.svr`) | 6998 |
| `compiler/main.svr` + `compiler/modules/*.svr` (source) | 164788 |
| `tools/bootstrap.svr` (source) | 24904 |
| `tools/format.svr` (source) | 6910 |

Largest compiler source modules (current):

| File | Size (bytes) |
|---|---:|
| `compiler/modules/codegen.svr` | 51537 |
| `compiler/modules/parser.svr` | 44851 |
| `compiler/modules/types.svr` | 23814 |
| `compiler/modules/diagnostics.svr` | 13887 |
| `compiler/modules/lexer.svr` | 9989 |
| `compiler/main.svr` | 8574 |
| `compiler/modules/emitter.svr` | 6061 |
| `compiler/modules/core.svr` | 4191 |
| `compiler/modules/elf.svr` | 1884 |

| Hash | Value |
|---|---|
| `sha256(seed/svarac)` | `5bbfa89a94f033b59d60c98d27cef5f4b7d35df801c0362af69cc0ece79e275a` |
| `sha256(gen2)` | `5bbfa89a94f033b59d60c98d27cef5f4b7d35df801c0362af69cc0ece79e275a` |
| `sha256(gen3)` | `5bbfa89a94f033b59d60c98d27cef5f4b7d35df801c0362af69cc0ece79e275a` |

## Notes

- The 2026-12-18 measurement (0.11.0) includes the English-only surface, modular compiler layout, deterministic bootstrap, formatter, and expanded tests.
- Historical seed snapshots from Git history: 0.8.0 `seed/svarac` = 126664 bytes (`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`), 0.9.0 = 180768 bytes (`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`), 0.10.0 = 200978 bytes (`9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`).
- These numbers are **not** a general language benchmark: no optimization passes, no runtime benchmarks, and no cross-platform comparison.
- If a change makes build/test much slower or binaries much larger, note it in the PR/commit with a before/after measurement.
