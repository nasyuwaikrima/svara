# Contributing

Thanks for contributing to Svara.

## Principles

- Keep the compiler self-hosted (Svara source).
- Do not add `.rs`, `Makefile`, or shell scripts other than `install.sh`.
- Keep docs honest: only document implemented behavior as implemented.
- Keep all code, identifiers, diagnostics, comments, tests, tools, and documentation in English.
- Prefer small, testable changes with bootstrap evidence.

## Local workflow

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
./bootstrap test
./bootstrap examples
```

Format Svara sources:

```sh
./build/native/svarac-gen2 tools/format.svr -o svara-fmt
find compiler tools tests examples -name '*.svr' -print0 | xargs -0 -n1 ./svara-fmt --check
```

## When changing the compiler

- Keep the compiler compilable by the committed `seed/svarac` until you intentionally rotate the seed.
- If you rotate the seed, update `seed/SHA256` and include bootstrap evidence (`seed == gen2 == gen3` and `gen2/gen3` identical hashes).
- Add/update tests in `tests/native/` and register them in `tests/native.manifest` (`positive <name> <runtime-exit>` or `negative <name> <compile-exit> <error-code>`). Negative tests also need a golden `tests/native/<name>.err` snapshot matching full stderr from both compile and `--check`.
- Update the docs affected by any behavior change; `docs/diagnostics.md` must match the tables in `compiler/modules/diagnostics.svr`.

## Pull requests

Please include:

- what changed
- why it changed
- test/bootstrap commands run
- any breaking changes and migration notes
