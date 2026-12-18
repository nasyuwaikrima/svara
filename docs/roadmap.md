# Roadmap

This roadmap is directional. Items move only when implemented, tested, and documented.

## 0.11.x (current stabilization line)

- English-only language surface (keywords/builtins/diagnostics/docs) — done in 0.11.0.
- Compiler source modularization and clearer internal layout — done in 0.11.0.
- Documentation accuracy pass and diagnostics reference — done in 0.11.0.
- CI formatter idempotence, wrapper CLI smoke, legacy guard, and diagnostics freshness checks — done in 0.11.0.
- Better diagnostics and type/error coverage.
- More tests (including negative/edge cases) and doc accuracy checks.

## Toward 0.12+

- Stronger type checking and clearer `unsafe` boundaries (gate pointer deref/index/field).
- Safer string/slice abstractions (without claiming full ownership yet).
- Better multi-file/project ergonomics (still honest about the single-unit model until real modules exist).
- Improved aggregate ABI/layout conformance tests and specification.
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
