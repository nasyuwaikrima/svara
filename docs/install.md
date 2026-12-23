# Installation

Svara is currently distributed as source plus a committed bootstrap seed (`seed/svarac`) with its digest in `seed/SHA256`.

## Supported platform

- Linux x86-64 (current compiler and seed)

## Install from source

```sh
git clone https://github.com/nasyuwaikrima/svara.git
cd svara
./install.sh
```

Default install prefix: `$HOME/.local` (binaries in `$HOME/.local/bin`).

## Useful options

```sh
./install.sh --prefix "$HOME/.svara"
./install.sh --no-test
./install.sh --no-build
./install.sh --uninstall
```

## What the installer does

1. Builds `bootstrap` with `seed/svarac` (if needed).
2. Bootstraps `gen2`/`gen3`, verifies the seed digest (`seed/SHA256`) and `gen2 == gen3` (unless `--no-build`).
3. Runs the test corpus (unless `--no-test`): manifest/golden native tests, `--check` validation, multifile/CLI checks, metadata/seed checks.
4. Installs `svarac`, `svara` (wrapper), and `svara-fmt`.
5. Runs wrapper smoke checks (init/run/fmt) unless `--no-test`; `svara check` invokes native `svarac --check`.
6. Verifies installed `svarac --version` and reports the installed binary SHA-256 when `sha256sum` is available.

## Manual build (without installer)

```sh
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
./bootstrap test
```
