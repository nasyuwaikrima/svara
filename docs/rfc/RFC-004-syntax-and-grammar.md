# RFC-004 — Syntax and Grammar

| Field | Value |
|---|---|
| RFC | 004 |
| Title | Syntax and Grammar |
| Status | **Historical proposal / draft; core syntax partly adopted in 0.8.0–0.13.0** |
| Draft date | 2026-12-16 |
| Depends on | RFC-001, RFC-002, RFC-003 |
| Affects | RFC-005, RFC-006, RFC-009 |

> **Implementation note (0.13.0):** The implemented syntax is documented in [../syntax.md](../syntax.md) and [../grammar.md](../grammar.md). It uses `fn`, `let`, `let mut`, `const`, `struct`, `enum`, `if`/`else`, `while`, C-style `for`, `break`, `continue`, `return`, `unsafe`, `and`/`or`/`not` plus `&&`/`||`/`!`, `*mut`/`*const`, `[T; N]` (including `[T; 0]`), `&`/`&mut` expressions, empty structs, and aggregate literals. 0.13.0 enforces the exact `main` entry shapes (`fn main() -> i64` or `fn main(argc: i64, argv: i64) -> i64`, plus `unsafe fn main`), reserves builtin/primitive names (error 128), adds complete first-phase `unsafe` gates including pointer arithmetic/comparisons and address-of, and adds exact numeric literal/shift rules. Not implemented: `loop`, `match`, `defer`, `asm`, `[]T`/`str` slice syntax, `&T` reference types, closures, generics, modules/imports, aggregate equality.

## 1. Summary

RFC-004 proposes an international English syntax replacing the legacy syntax, covering lexical rules, declarations, types, control flow, unsafe blocks, error/cast syntax, and an initial migration mapping.

## 2. Goals

- English keywords and regular lexical rules.
- Clean declarations/expressions consistent with RFC-002/003 semantics.
- Explicit mutability and pointer syntax.
- Bootstrap-friendly grammar (recursive descent, direct codegen).
- Multi-file source handling without pretending full modules exist.

## 3. Non-goals (initial)

- Macros, attributes, decorators, complex generics.
- Pattern matching with payload (deferred; `match` not implemented).
- Full C preprocessor compatibility.
- Optimizing syntax forms.
- Source compatibility with legacy keyword aliases.

## 4. Lexical style (proposal)

### Keywords (candidate final set, adopted subset)

Adopted: `fn`, `let`, `mut`, `const`, `struct`, `enum`, `if`, `else`, `while`, `for`, `break`, `continue`, `return`, `true`, `false`, `as`, `unsafe`, `and`, `or`, `not`, `void`, `usize`, `isize`.

Deferred/dropped candidates: `loop`, `match`, `in`, `defer`, `import`, `mod`, `impl`, `trait`, `type`.

### Comments

`//` line comments, `#` line comments, and `/* ... */` block comments (current lexer block comments do not nest).

### Literals

- Integer: decimal, `0x`/`0X` hex, `0b`/`0B` binary, `_` separators.
- Character literals (ASCII with escapes).
- String literals with escapes `\n \t \r \0 \" \\ \' \xHH`; current type `*const u8`.
- Boolean `true`/`false`.

## 5. Declarations (proposal)

### Bindings

- `let` immutable binding.
- `let mut` mutable binding.
- `const` compile-time/immutable constant.
- Optional type annotation: `let x: i64 = ...`; inference allowed with initializer; typed uninitialized locals zero-initialize in current compiler.

### Functions

```svara
fn add(a: i64, b: i64) -> i64 {
    return a + b
}

unsafe fn add_raw(p: *const i64) -> i64 {
    return *p + 1
}
```

- Parameter types explicit; result type optional (`void` default).
- `unsafe fn` requires unsafe context at call site.

### Structs

```svara
struct Point {
    x: i64
    y: i64
}
```

Field separators: newline, comma, or semicolon in current implementation; struct literals `Point { x: 3, y: 4 }`, all fields required.

### Enums

```svara
enum Code { A, B = 5, C }
```

C-like enum without payload, optional explicit integer values, `Code.B` variant access.

## 6. Types syntax (illustrative, adopted subset)

- `i64`, `u8`, `bool`, `void`, `usize`, `isize`.
- Pointers: `*T` (mutable pointer), `*mut T`, `*const T`.
- Arrays: `[T; N]`.
- Structs/enums by name.
- Deferred/proposed only: `[]T`, `[]mut T`, `str`, `&T`/`&mut T` reference types, function types.

## 7. Expressions and statements

- `if`/`else if`/`else`; conditions must be `bool`.
- `while` loop.
- C-style `for init; condition; step { ... }`; clauses optional.
- `break`, `continue`.
- `return` optional value.
- `unsafe { ... }` blocks.
- Assignment and compound assignment `= += -= *= /= %=`.
- Approachable operators: `+ - * / %`, `& | ^ << >>`, comparisons, logical `&&`/`||`/`!` (and word forms `and`/`or`/`not`), unary `-`, `!`, `not`, `*`, `&`, `&mut`.
- Postfix call, field access `.`, indexing `[]`.
- Array literals `[...]`, struct literals, casts `as`.
- Not implemented: `match`, `loop`, `defer`, `asm`.

## 8. Pointers and memory syntax (adopted subset)

- `&x` -> `*const T`; `&mut x` -> `*mut T`.
- `*p` dereference; `p[i]` pointer index (unchecked); `p.field` field access.
- `unsafe { ... }` and `unsafe fn`.
- Current compiler gates pointer casts, pointer deref/index/field access, low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), and `unsafe fn` calls with `unsafe` (error 99). Pointer arithmetic/comparisons and several I/O/string builtins remain available in safe code; see [../safety.md](../safety.md).

## 9. Error pattern syntax (proposal)

C-like enums and concrete result structs were proposed; generic `Result<T,E>` and tagged unions with payload were deferred. Current compiler supports enums without payload and structs; no standard `Result` library type.

## 10. Interop / ABI syntax

`extern "C"` / FFI syntax was an open question and is not implemented. Current compiler provides builtins for syscalls/memory; no foreign function declarations.

## 11. Grammar sketch

See [../grammar.md](../grammar.md) for the implemented grammar. Original illustrative grammar in this RFC was non-final; the implemented subset is smaller.

## 12. Migration from legacy syntax (historical)

The legacy surface was replaced with English keywords, builtins, entry-point naming, and source/tool paths. All legacy aliases and prefix-style array types were removed in 0.11.0.

## 13. Impact on compiler 0.7.0 (historical)

Lexer/parser replaced with English keywords; AST/codegen updated; tests/examples/compiler source migrated; separate later release added modular compiler sources and multi-file driver.

## 14. Open questions (historical)

- Final syntax for slices/views, string literals, `match`, `loop`, `defer`, generics.
- Exact operator precedence and word-vs-symbol operator policy.
- Error/Result syntax.
- Module/import syntax (not implemented).
- Whether `*T` shorthand should remain alongside `*mut T`.
