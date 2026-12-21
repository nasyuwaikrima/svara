# Roadmap

This roadmap is directional. Items move only when implemented, tested, and documented.

## 0.12.x (current stabilization line)

- `unsafe` gating for pointer dereference/index/field access and low-level memory/syscall builtins — done in 0.12.0.
- Aggregate layout, copy-by-value bindings/assignment/arguments/returns, internal sret ABI, empty structs, and zero-length arrays — done in 0.12.0.
- Numeric/type edge cases: integer promotion to `i64`, `u8` narrowing/wrapping, constant division diagnostics (102/122/123), deterministic runtime division traps (exit 136) — done in 0.12.0.
- Conservative missing-return checking for non-void functions (error 124) — done in 0.12.0.
- Diagnostics reference, formatter/tests/docs updates, and expanded negative tests with exit/error assertions — done in 0.12.0.
- Better diagnostics and type/error coverage for remaining edge cases.
- More tests (including negative/edge cases) and doc accuracy checks.

## Toward 0.13+ / 1.0

- Safer string/slice abstractions (without claiming full ownership yet).
- Finer `unsafe` policy for remaining low-level operations (pointer arithmetic/comparisons, I/O/string builtins).
- Decide aggregate equality/ordering and document or implement it.
- Define whether a C/System V ABI or `extern "C"` layer is in scope.
- Better multi-file/project ergonomics (still honest about the single-unit model until real modules exist).
- Loop/match ergonomics (`loop`, `match`) if accepted by proposal.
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
