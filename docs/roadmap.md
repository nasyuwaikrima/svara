# Roadmap

This roadmap is directional. Items move only when implemented, tested, and documented. See [audit-0.13-plan.md](audit-0.13-plan.md) for the lightweight 0.12.0 audit and the implemented 0.13 hardening plan.

## 0.13.x (current stabilization line)

- Entry and namespace contracts: exact `main` shape validation; keyword/builtin lookup by full byte comparison; builtin/primitive names reserved for user declarations (error 128) — done in 0.13.0.
- Compiler resource and I/O contract: centralized limits/version/exit codes, checked allocations/capacity/arithmetic, deterministic resource failure (error 129, exit 5), checked output writing with partial-write retry and cleanup (exit 6) — done in 0.13.0.
- Complete first `unsafe` boundary: pointer arithmetic/comparisons, address-of (`&`/`&mut`), and raw-pointer I/O/string builtin roles require `unsafe`; scalar `print`, `close`, `exit`, and `arg_count` stay safe; pointer ordering is unsigned — done in 0.13.0.
- Numeric contract: exact-range decimal/hex/binary literals (error 125), `INT64_MIN` spelling, compile-time shift bounds (error 126), and runtime shift masking — done in 0.13.0.
- CLI/tooling: `--check` mode, manifest-driven native test registry, full golden stderr snapshots, metadata consistency checks, and `seed/SHA256` as the seed digest source — done in 0.13.0.
- Fixpoint bootstrap and deliberate 0.13.0 seed rotation (`seed == gen2 == gen3`) — done in 0.13.0.
- Better diagnostics and type/error coverage for remaining edge cases.
- More tests (including negative/edge cases) and doc accuracy checks.

## 0.12.x (previous stabilization line)

- `unsafe` gating for pointer dereference/index/field access and low-level memory/syscall builtins — done in 0.12.0.
- Aggregate layout, copy-by-value bindings/assignment/arguments/returns, internal sret ABI, empty structs, and zero-length arrays — done in 0.12.0.
- Numeric/type edge cases: integer promotion to `i64`, `u8` narrowing/wrapping, constant division diagnostics (102/122/123), deterministic runtime division traps (exit 136) — done in 0.12.0.
- Conservative missing-return checking for non-void functions (error 124) — done in 0.12.0.
- Diagnostics reference, formatter/tests/docs updates, and expanded negative tests with exit/error assertions — done in 0.12.0.

## Toward 0.14+ / 1.0

- Safe `str` and slice views (`{ptr, len}`) with bounds-checked indexing and safe I/O/string wrappers; keep raw-pointer builtins unsafe-only until safe wrappers exist.
- Decide aggregate equality/ordering and document or implement it.
- Define whether a C/System V ABI or `extern "C"` layer is in scope.
- Real module/import resolution rather than plain multi-file concatenation.
- Decide concrete error/result representation and whether tagged unions/`match` are in scope.
- Decide final `usize`/`isize` semantics and overflow policy beyond the current aliases/wrapping model.
- Loop ergonomics (`loop`) and `defer` if accepted by proposal.
- Fuzz/property tests for lexer/parser/type checker/codegen where practical.

## Longer term (post-1.0 candidates)

- Real module/import system.
- Generics/traits and richer type system features.
- Ownership/borrow checking.
- Optimizer, IR, and additional backends.
- Standard library growth and defined scope.

## Explicit non-goals for now

- Claiming 1.0 stability before semantics/tooling/docs are actually ready.
- Adding features to docs before they exist in the compiler and tests.
