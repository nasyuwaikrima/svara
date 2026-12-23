# Compiler CLI and Diagnostics

## CLI

Binary: `svarac` (native Svara compiler)

```text
Usage: svarac <input.svr>... -o <output>
       svarac <input.svr>... --check
       svarac --help | --version
```

Flags:

- `--help` / `-h` — print usage and exit 0 (prints to stdout)
- `--version` — print `svarac 0.13.0` and exit 0
- `-o <output>` — output path as two arguments; required in normal compile mode and rejected with `--check`.
- `--check` — lex, parse, validate the entry point, and run semantic/codegen checks without writing an ELF. `--check` may appear before, between, or after input files, may appear at most once, and cannot be combined with `-o` (exit 2).

Behavior:

- Multiple input `.svr` files are read in order and concatenated with newlines into a single compilation unit. Limits: at most 256 input files, 1 MiB per file, and 2 MiB total source bytes.
- An existing output file is replaced (ELF64 static executable is written) in compile mode.
- `--check` exits 0 on success and produces no output file; diagnostics and exit codes match compile mode.
- Invalid usage prints usage to stderr and exits 2.
- Unreadable/unopenable input exits 3.
- Input-contract failures exit 4: empty file, file over 1 MiB, total source over 2 MiB, or more than 256 input files.
- Compiler resource/capacity failure reports error 129 and exits 5.
- Output write/chmod/close failure exits 6; a partial output file is removed on failure.
- Lexer/parser/type/codegen errors print diagnostics to stderr and exit 10/11/13; missing or invalid `main` (shape validation) exits 12.
- Runtime bounds-check failures exit 134; runtime division/modulo traps exit 136.

## Compiler limits and metadata

Version constants, resource limits, and compiler exit codes are centralized in `compiler/modules/core.svr`:

| Limit | Value |
|---|---:|
| Input files | 256 (`MAX_INPUT_FILES`) |
| Bytes per input file | 1 MiB (`MAX_INPUT_FILE_BYTES`) |
| Total merged source bytes | 2 MiB (`MAX_TOTAL_SOURCE_BYTES`) |
| Local frame slots | 512 (`MAX_FRAME_SLOTS`) |
| Function parameters | 256 (`MAX_PARAMS`) |
| Struct/enum fields | 256 (`MAX_FIELDS`) |
| Global constants | 512 (`MAX_CONSTANTS`) |
| Symbols | 1024 (`MAX_SYMBOLS`) |
| Loop nesting depth | 512 (`MAX_LOOP_DEPTH`) |
| Pointer type cache entries | 128 (`MAX_POINTER_CACHE`) |
| Diagnostic size scale | 16 (`MAX_ERROR_SCALE`) |

Token/node/code/data/reloc/symbol/text buffers are sized from the merged source length with checked arithmetic and explicit capacity checks; exhaustion reports error 129 (exit 5). The compiler also checks `mmap`/allocation failures and ELF size arithmetic, loops partial output writes retrying `EINTR`, and removes partial output on failure.

## Tools

- `bootstrap` (`tools/bootstrap.svr`): `build | test | examples | install <dir> | uninstall <dir>`.
  - `build` verifies `seed/svarac` against `seed/SHA256`, compiles `seed -> gen2 -> gen3`, requires `gen2 == gen3`, and verifies the bootstrap tool binary is identical when built by gen2 and gen3.
  - `test` reads `tests/native.manifest` (`positive <name> <runtime-exit>` / `negative <name> <compile-exit> <error-code>`), verifies every `tests/native/*.svr` is registered, runs positives on gen2/gen3 (binary comparison, runtime exit code, and `--check` expected success with empty stderr), and runs negatives on gen2/gen3 (expected compile exit code, error token, full stderr equality between gen2/gen3, no output file, and `--check` identical full stderr). Negative errors must also match golden files `tests/native/<name>.err`. It also runs multifile and CLI/resource/output-limit checks plus metadata/seed consistency checks.
- `svara-fmt` (`tools/format.svr`): conservative formatter (`--check [file]` supported); normalizes whitespace outside literals/comments.
- `install.sh`: bootstraps, tests (by default), installs `svarac`, `svara`, and `svara-fmt`; the wrapper `svara check` uses native `svarac --check`.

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
- No optimizer pipeline or IR; type checking and code generation remain interleaved and stop at the first error.
- No non-Linux-x86_64 backend.
- `--check` skips ELF writing but still runs the current in-memory compilation/validation pipeline.
