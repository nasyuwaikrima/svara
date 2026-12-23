# Audit and 0.13 Design Plan (from 0.12.0)

Status: **implemented in Svara Core 0.13.0**; this document records the 0.12.0 audit and the plan that guided the 0.13.0 contract/failure-safety hardening. The source of truth for implemented behavior remains [syntax.md](syntax.md), [types.md](types.md), [stdlib.md](stdlib.md), [compiler.md](compiler.md), [diagnostics.md](diagnostics.md), and the compiler/tests.

Implementation evidence (0.13.0): `--check` plus manifest/golden corpus (116 native cases: 45 positive, 71 negative with 71 `.err` snapshots); compiler limits/version/exit codes centralized in `compiler/modules/core.svr`; seed digest in `seed/SHA256`; deliberate seed rotation to fixpoint compiler with `sha256(seed) == sha256(gen2) == sha256(gen3) == 0f91f7dc63bb99bc1e78b1a1593c2fb5705f87bfb77a64e1a07161565ebcd479`; `bootstrap build`, `test`, and `examples` pass. See [../CHANGELOG.md](../CHANGELOG.md) and [stability.md](stability.md) for breaking changes/migration notes.

## 1. Baseline and scope

- Audited line: **Svara Core 0.12.0** (pre-1.0).
- Target: Linux x86-64 static ELF; self-hosted compiler; deterministic seed bootstrap.
- Checks run on 2026-12-22:
  - `./bootstrap test`: 0 failures.
  - `./bootstrap examples`: 0 failures.
  - `sha256(seed/svarac) == sha256(svarac-gen2) == sha256(svarac-gen3) == b4c4511c6b94899e79fb0adc47a01d2ecf6883f868222c03a39ce03a4bd40199`.
  - Native corpus: 77 files in `tests/native/` (plus multifile cases in `tests/multifile/`).
- Scope: source/docs/CI review plus small local probe programs. This is not a formal verification or a full security audit.

## 2. Audit findings

Severity is relative to the current pre-1.0 baseline: **High** means a correctness/safety/contract hole, **Medium** means a near-term design or maintenance risk, **Low** means process hygiene.

| ID | Severity | Finding | Evidence | Impact |
|---|---|---|---|---|
| A1 | High | Entry-point contract is not enforced. `main` is found by a 32-bit name hash only, and its parameter/result shape is not validated. A probe with `fn main(a: i64) -> i64` compiled and returned `argc`; `fn main() -> void` also compiled. | `compiler/main.svr:198-213`; `_start` always passes argc/argv; `compiler/modules/parser.svr:1326-1396`. | Invalid entry programs compile with surprising behavior; hash collisions are not checked. |
| A2 | High | Compiler failure paths are not checked. `mmap` results are used without a null/error check; token/node/code/reloc/symbol buffers have no capacity checks; ELF `write` and partial-write results are ignored; only per-file size is capped, while total merged size and allocation arithmetic are unbounded. | `compiler/main.svr:84-179`; `compiler/modules/core.svr:168`; `compiler/modules/emitter.svr:3-7`; `compiler/modules/lexer.svr:3-8`; `compiler/modules/parser.svr:98-110`; `compiler/modules/elf.svr:17-60`. | Out-of-memory, large inputs, or output I/O errors can crash the compiler or silently truncate output instead of producing a deterministic diagnostic. |
| A3 | High | The `unsafe` boundary is incomplete, and pointer ordering uses signed condition codes. Pointer arithmetic/comparisons, address-of (`&`/`&mut`), and raw-pointer I/O/string builtins remain callable in safe code. Pointer `< <= > >=` compile to signed comparisons (`setl/setg/setle/setge`). | `docs/safety.md:28-39`; `compiler/modules/types.svr:123-127`; `compiler/modules/codegen.svr:712-719`. | "Safe" code can still manipulate or read raw memory; pointer ordering semantics are undefined and would misorder addresses above the sign bit. |
| A4 | Medium | Keywords and builtins are dispatched by truncated 32-bit FNV hashes without byte comparison. User declarations do not reserve builtin names; a probe defining `fn print() -> i64` compiled the function but calls resolved to the builtin and failed with error 88. | `compiler/modules/core.svr:180`; `compiler/modules/lexer.svr:25-50`; `compiler/modules/types.svr:123-127,192-307`; `compiler/modules/parser.svr:1326-1396`. | Collisions or reserved-name confusion produce wrong resolution or confusing errors; the language lacks a clear keyword/builtin namespace rule. |
| A5 | Medium | Numeric literal and shift edge rules are not defined or enforced. `number_value` wraps silently: `18446744073709551615` was accepted as `i64` `-1`. Shift counts rely on x86 masking behavior; `usize`/`isize` remain aliases of `i64`. | `compiler/modules/parser.svr:52-96,549-665`; `compiler/modules/codegen.svr:698-711`; `compiler/modules/emitter.svr:163-168`. | Silent mistakes at literal boundaries, portability questions, and an unfinished numeric contract before 1.0. |
| A6 | Medium | Type checking and code generation are interleaved; only the first error is reported, there is no check-only CLI mode, and limits are scattered across modules (`512` frame slots, `256` params/fields, `512` constants, `128` pointer cache entries, `1 MiB` per input file). | `compiler/modules/types.svr:331-713`; calls from `compiler/modules/codegen.svr`; `compiler/modules/parser.svr:397,1364`, `compiler/main.svr:84,135-178`; `docs/compiler.md:58-63`. | Harder tooling/editor integration, fragile diagnostics, and limit changes require editing multiple modules/modules' callers. |
| A7 | Medium | Known 1.0 feature gaps remain: no `str`/slices, aggregate equality fails with error 113, multi-file compilation is plain concatenation with one flat namespace, and there is no real module/import system. | `docs/types.md:39,56,113-120`; `compiler/main.svr:84-131`; `compiler/modules/types.svr:520-531`; `docs/roadmap-1.0.md:44-58`. | Limits what can be written safely and keeps the project short of a coherent 1.0 memory/type model. |
| A8 | Medium | Test/CI gates are brittle. The test list is manually maintained in `bootstrap test()`; the compiler module list is hardcoded in `compile_compiler`; binary comparison stops at 1 MiB while the compiler is already 213,736 bytes; negative tests assert exit code and an error token, not full diagnostics; CI pins exact diagnostic table counts (88/16); there is no fuzz/property suite or exhaustive ABI matrix. | `tools/bootstrap.svr:75-86,399-418,660-747`; `.github/workflows/ci.yml`; `docs/benchmark.md`. | New tests can be forgotten, compiler growth can break the determinism check, and doc/diagnostic drift is caught only by narrow counters. |
| A9 | Low | Version and seed metadata are duplicated: `0.12.0` and the seed hash appear in compiler source, bootstrap tool, installer, and several docs. | `compiler/main.svr:24`; `tools/bootstrap.svr:fill_hash_seed`; `install.sh:17`; `docs/stability.md`; `docs/bootstrap.md`; `docs/benchmark.md`. | Release edits are error-prone and can leave stale claims in docs. |

Already documented non-goals/gaps in [roadmap-1.0.md](roadmap-1.0.md) remain out of scope for a light 0.13 pass: `str`/slices, tagged unions, generics, traits, closures, `defer`, floats, optimizer/IR, non-x86_64 backends, and C/System V FFI.

## 3. Design principles for the next line

1. **Keep bootstrap deterministic and toolchain-free.** No external compiler/toolchain dependency; seed rotation only with `seed -> gen2 -> gen3` byte-equality evidence.
2. **One theme per release.** Finish contracts and failure behavior before adding surface area. Breaking changes are allowed pre-1.0 but must be documented with migration notes.
3. **Fail closed and diagnose.** Compiler resource exhaustion, output I/O errors, or malformed input must produce a deterministic error code/message, never a crash or truncated binary.
4. **Complete the safety boundary before expanding safe APIs.** A safe operation should not hide an unchecked raw-pointer access. Ergonomics come next through slices/`str`.
5. **Keep direct codegen for now.** Follow RFC-006 Option A: targeted helper layers and explicit stages; defer a thin IR until semantics and internal ABI are frozen.
6. **Docs describe implemented behavior only.** Plans stay explicitly marked as proposals like this page.

## 4. Proposed release sequence

Sequencing is directional; each line is an exit-criteria proposal, not a commitment to implement all features in one step.

| Line | Theme | Scope proposal | Exit criteria |
|---|---|---|---|
| **0.13.0** | Contract and failure-safety hardening | Entry validation; checked compiler resources/I/O; complete first phase of `unsafe` gating; numeric literal/shift rules; namespace/hash hardening; `--check` CLI; test registry/full-diagnostic gates; central limits/version metadata. | A1-A6 and A8 addressed with tests/docs; bootstrap fixpoint and seed rotation evidence; no new language feature beyond the safety/numeric rules. |
| **0.14.0** | Data abstraction and safe I/O | `str` and `[]T`/`[]mut T` views (`{ptr, len}`, 16 bytes, align 8); bounds-checked safe indexing; safe string/slice I/O wrappers; make remaining raw-pointer builtins unsafe-only; decide and implement aggregate equality (`==`/`!=`). | Safe code can write text/byte programs without raw pointers; A7 memory/type portions resolved; exhaustive layout/ABI/slice tests. |
| **0.15.0** | Project system and error model | Real module/import resolution (file identity, once-only loading, cycle diagnostics, visibility rule); decide concrete error/result representation and whether tagged unions/`match` are in 1.0 scope; optional `loop`/`defer` syntax if accepted; define `usize`/`isize` final semantics. | Multi-file programs have real namespaces and deterministic diagnostics; error model decision recorded in RFCs and implemented subset documented. |
| **1.0.0** | Freeze and conformance | Normative internal ABI and diagnostics/CLI contract; exhaustive conformance matrix; fuzz/property checks; reproducible release artifacts and checksums; documented decision that Linux x86-64 is the only 1.0 target. | All 1.0 checklist items in [roadmap-1.0.md](roadmap-1.0.md) closed; no known correctness bugs in 1.0 scope. |

## 5. 0.13.0 detailed design

### 5.1 Entry point and namespace rules

- Resolve names by comparing source byte spans after hash lookup; keep the 32-bit hash only as a fast prefilter.
- Reserve builtin and keyword names for user declarations; reject conflicting declarations with a clear diagnostic instead of silently resolving calls to builtins.
- Validate the entry point shape before code generation:
  - `fn main() -> i64`, or
  - `fn main(argc: i64, argv: i64) -> i64`.
  - Allow `unsafe fn main` explicitly if the compiler/tools still need it, and document that exception; reject other parameter counts/types and non-`i64` results.
- Add regression probes for invalid arity/result, `void main`, and builtin-name conflicts.

### 5.2 Compiler resource and I/O contract

- Introduce checked allocation/read/write helpers used everywhere in the compiler and tools: treat negative syscall results/`MAP_FAILED` as failures, check every token/node/code/data/reloc/symbol capacity, and guard size arithmetic against overflow.
- Add an explicit total merged-source limit and per-buffer growth or rejection policy; document all limits in one place in `core.svr` and in [compiler.md](compiler.md).
- Check ELF write results, loop on partial writes, and remove or avoid leaving a partial output on failure.
- Define deterministic compiler exit codes for resource/write failures (for example a dedicated output I/O code and a resource-limit code) and add docs/tests for each.
- Keep output deterministic: no temporary paths, timestamps, or host metadata in generated ELF files.

### 5.3 Complete the first `unsafe` boundary

Phase the safety work so the rule is simple to state and test:

1. Gate pointer arithmetic (`+`/`-` involving pointers), pointer comparisons (`< <= > >= == !=` on pointers), and address-of (`&`/`&mut`) behind `unsafe` (error 99), matching RFC-002 section 7.
2. Gate every builtin that accepts or returns a raw pointer when used in a raw-pointer role: `print` with a pointer argument, `read`, `write`, `open`, `raw_arg` consumers, `strlen`, `str_eq`, `write_all`, `read_all`; keep scalar-only builtins (`print` with scalar, `close`, `exit`, `arg_count`) safe. The six already-gated low-level builtins stay gated.
3. Define pointer ordering as unsigned address comparison while gated (or restrict ordering to equality until an object-identity rule exists); add tests for both.
4. Provide migration notes: entry points or helper functions that perform raw I/O use `unsafe fn`/`unsafe {}` until 0.14 safe slice APIs exist.
5. Keep the unsafe contract documented: `unsafe` remains a syntactic audit boundary, not a proof of non-null, alignment, lifetime, or aliasing validity.

### 5.4 Numeric contract

- Define integer literal acceptance explicitly: decimal/hex/binary literals must fit the target type; reject out-of-range literals instead of wrapping silently. Allow the standard `INT64_MIN` spelling (unary minus with the corresponding magnitude literal) and document it.
- Keep `u8` range checks (0..255) and explicit wrapping casts as implemented; add boundary tests for `i64`, `u8`, enum values, and negative literals.
- Define shift semantics: recommend masking runtime counts to `0..63`, rejecting out-of-range constant counts at compile time, and using the same rule in constant evaluation and code generation. Document arithmetic wrap-around and the existing division/modulo traps together.
- Defer changing `usize`/`isize` to distinct types unless 0.15 decides to do so; document the current alias rule until then.

### 5.5 Compiler structure and CLI

- Keep the current bootstrap-compatible single AST/context model in 0.13, but concentrate limits/version strings and add a `--check` mode that runs lex/parse/type validation without writing an ELF. This gives tooling a non-destructive entry point and makes semantic regressions easier to test.
- Later refactor toward explicit stages (`lex -> parse -> resolve/check -> layout -> codegen -> write`) without committing to an IR yet; revisit RFC-006 Option B only after language/ABI freeze.
- Add golden stderr snapshots for negative tests (full message/location/hint), while retaining exit-code and error-token assertions. Validate that every `tests/native/*.svr` is registered (or derive the list from a manifest), and replace the fixed 1 MiB comparison cap with a bounded streaming/larger-cap comparison plus an explicit failure when exceeded.
- Derive a single version/seed-hash source where practical and add a CI check that `--version`, installer metadata, and docs agree.

## 6. Gap register and verification plan

| Gap | Target line | Verification |
|---|---|---|
| Entry validation and symbol/builtin namespace collisions (A1, A4) | 0.13 | Positive/negative tests for `main` shapes, reserved names, and byte-compared identifiers. |
| Compiler OOM/I/O/capacity failures (A2) | 0.13 | Fault-injection or oversized-input tests; truncated-output tests; documented exit codes. |
| Incomplete `unsafe` gate and pointer ordering (A3) | 0.13 | Positive/negative tests for every gated operation; pointer comparison tests; migration note in `CHANGELOG.md` and `docs/stability.md`. |
| Numeric literal/shift edge rules (A5) | 0.13 | Boundary literal, cast, shift, and const-eval tests; docs table for overflow/trap behavior. |
| Interleaved checking, first-error-only diagnostics, no check mode (A6) | 0.13/0.15 | `--check` smoke tests; golden diagnostic tests; staged-pipeline refactor notes. |
| Test/CI fragility and duplicated metadata (A8, A9) | 0.13 | Corpus registration guard, full stderr comparison, metadata consistency check, updated bootstrap limits. |
| No slices/`str`, no aggregate equality (A7) | 0.14 | Layout/indexing/bounds tests for views; equality tests for structs/arrays of every scalar/aggregate shape; safe I/O examples without raw pointers. |
| No module/import system, error model undecided | 0.15 | Multi-file name-resolution/cycle/visibility tests; RFC decision record and implemented subset docs. |
| 1.0 quality gates | 1.0 | Exhaustive ABI/conformance matrix, fuzz/property smoke suite, reproducible release checksum and seed-rotation evidence. |

## 7. Risks and mitigations

- **Bootstrap deadlock**: new compiler features must stay compilable by the committed seed until an intentional seed rotation; keep migration steps small and rotate only after fixpoint evidence.
- **Breaking safety changes**: gating more operations breaks examples/tools/tests; update all corpus/examples and provide migration notes in the same release.
- **Scope creep**: 0.13 stays hardening-only; `str`/slices, modules, and tagged unions are explicitly later lines.
- **Hash/name resolution change risk**: use byte-span comparison after hash lookup and test collision cases; do not change the hash function casually if it would perturb seed determinism without evidence.
- **Test growth vs compiler limits**: replace fixed-size comparisons and manually maintained lists before the corpus/compiler outgrows them.
