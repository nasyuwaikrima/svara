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
- If you rotate the seed, update the recorded hash in `tools/bootstrap.svr` and include bootstrap evidence (`gen2/gen3` identical hash).
- Add/update tests in `tests/native/` (use `*_fail.svr` for negative cases) and register them in `tools/bootstrap.svr` if needed.
- Update the docs affected by any behavior change.

## Pull requests

Please include:

- what changed
- why it changed
- test/bootstrap commands run
- any breaking changes and migration notes
