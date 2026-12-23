# RFC-010 — Installation and Distribution

| Field | Value |
|---|---|
| RFC | 010 |
| Title | Installation and Distribution |
| Status | **Historical proposal; current installer implemented in `install.sh`** |
| Draft date | 2026-12-16 |
| Depends on | RFC-005, RFC-006 |
| Affects | Release/docs/tooling |

> **Implementation note (0.13.0):** `install.sh` (version 0.13.0) builds `bootstrap` with `seed/svarac`, runs `bootstrap build` (verifies `seed/SHA256` and seed -> gen2 -> gen3 equality), runs tests unless `--no-test` (manifest/golden corpus including compiler exit codes, error tokens, full stderr snapshots, and `--check`), installs `svarac`/`svara`/`svara-fmt`, and supports `--prefix`, `--no-build`, `--no-test`, `--uninstall`. The wrapper's `check` uses native `svarac --check`, and `svara init` wraps raw-pointer `print` in `unsafe`. See [../install.md](../install.md).

## 1. Summary

RFC-010 describes installer and distribution expectations for Svara binaries, prioritizing deterministic bootstrap and auditable artifacts.

## 2. Goals

- Simple install flow from repo or remote `curl | sh` (requires git).
- Install `svarac` and convenience wrapper `svara` (+ formatter) to a configurable prefix.
- Support uninstall/no-test/no-build options.
- Preserve self-hosted bootstrap verification and seed hash checks.
- Keep `install.sh` as the sole allowed shell script.

## 3. Non-goals (initial)

- Native packages (deb/rpm/brew) and registry publishing.
- Cross-platform binaries beyond Linux x86-64.
- Auto-update daemons.
- Signed release infrastructure (still desirable later).

## 4. Components (proposal -> implemented shape)

- Bootstrap tool (`tools/bootstrap.svr` compiled by seed to `bootstrap`).
- Compiler artifacts (`build/native/svarac-gen2`, `svarac-gen3`).
- Wrapper `svara` (`run`, `build`, `check`, `fmt`, `test`, `init`/`new`, `version`, `help`).
- Formatter `svara-fmt` (`tools/format.svr`).
- Installer `install.sh` with prefix/options/smoke checks.

## 5. Installer flow (implemented outline)

1. Locate repo or clone source for remote mode (requires `git`).
2. Verify `seed/svarac` is executable.
3. Compile `bootstrap` with seed if missing/outdated.
4. Run `bootstrap build` unless `--no-build`; verify gen2==gen3 when skipping build.
5. Run `bootstrap test` unless `--no-test`.
6. Run `bootstrap install <BIN_DIR>` to install `svarac`.
7. Compile/install `svara-fmt` with gen2.
8. Generate `svara` wrapper script (English CLI/help/init template).
9. Verify versions, formatter presence, and wrapper smoke test (`init`/`run`/`fmt`).
10. Print PATH instructions and SHA-256 of installed `svarac`.

## 6. Security/trust (proposal)

- Prefer auditing source and running from repo; remote `curl | sh` trusts GitHub content + git.
- Recorded seed hash verifies the committed seed; future releases should add signed checksums/artifacts.
- Installer should fail on gen2 != gen3 fixpoint mismatch.

## 7. CI exceptions

CI permits `install.sh` as the only `.sh` file in the repo and rejects other `.sh`, `.rs`, and `Makefile` files.

## 8. Distribution roadmap

- Future: release tarballs, checksums, release notes, maybe versioned remote refs (`SVARA_VERSION`), eventually signed releases.
- Current: source + committed seed binary.

## 9. Open questions (historical)

- Binary release packaging/signing.
- Versioned installer URLs/refs and checksum verification.
- Additional installer options (quiet, custom install targets, etc.).
- Whether to ship `svara-fmt` as part of core release artifacts.
