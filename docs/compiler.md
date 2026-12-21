# Compiler CLI and Diagnostics

## CLI

Binary: `svarac` (native Svara compiler)

```text
Usage: svarac <input.svr>... -o <output>
```

Flags:

- `--help` / `-h` — print usage and exit 0 (prints to stdout)
- `--version` — print `svarac 0.12.0` and exit 0
- `-o <output>` — required last two arguments in normal compile mode

Behavior:

- Multiple input `.svr` files are read in order, each up to 1 MiB, and concatenated with newlines into a single compilation unit.
- An existing output file is replaced (ELF64 static executable is written).
- Invalid usage prints usage to stderr and exits 2.
- Unreadable input exits 3; empty/oversized input exits 4.
- Lexer/parser/type/codegen errors print diagnostics to stderr and exit 10/11/13; missing `main` exits 12.
- Runtime bounds-check failures exit 134; runtime division/modulo traps exit 136.

## Tools

- `bootstrap` (`tools/bootstrap.svr`): `build | test | examples | install <dir> | uninstall <dir>`. Negative corpus tests assert both the expected compiler exit code and diagnostic error token (stderr is captured for gen2 and gen3).
- `svara-fmt` (`tools/format.svr`): conservative formatter (`--check [file]` supported); normalizes whitespace outside literals/comments.
- `install.sh`: bootstraps, tests (by default), installs `svarac`, `svara`, and `svara-fmt`.

## Diagnostic format

The compiler reports English diagnostics with codes, source positions, and hints:

```text
error: unknown function (error 76)
  --> tests/native/must_fail.svr:2:12
  2 |     return missing_function(41) + 1
    |            ^
  = help: check the function name spelling and make sure it is declared
```

Type/operator/cast diagnostics may add expected/found lines:

```text
error: type mismatch (error 96)
  --> tests/native/narrowing_fail.svr:3:23
  3 |     let narrow: u8 = wide
    |                       ^
  = expected: `u8`
  = found: `i64`
  = help: check the type; use `as Type` for an explicit conversion
```

See [diagnostics.md](diagnostics.md) for the full error-code table.

## Limits (current)

- No separate module/import resolver (multi-file is concatenation into one unit).
- No optimizer pipeline or IR.
- No non-Linux-x86_64 backend.
- Compilation stops at the first error; there is no multi-error recovery.
