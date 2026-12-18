# Diagnostics

The compiler reports diagnostics to stderr and exits with a non-zero status. Each diagnostic includes an English message and a numeric error code, followed by a source location when available.

## Format

```text
error: <message> (error N)
  --> <file>:<line>:<col>
  <line> | <source line>
           ^
  = expected: `<type>`
  = found: `<type>`
  = help: <hint>
```

- `file:line:col` maps positions back to the original input file (multi-file builds map merged positions to the originating file).
- `expected` / `found` and `help` lines are emitted when relevant to the error code.

## Exit codes

| Exit code | Meaning |
|---:|---|
| 0 | Success |
| 2 | Invalid CLI usage (missing `-o`, wrong argument shape) |
| 3 | Could not open an input file |
| 4 | Input file is empty or exceeds the 1 MiB per-file limit |
| 10 | Lexer error |
| 11 | Parser error |
| 12 | `main` function not found |
| 13 | Type/codegen error |

## Error code table

This table is generated from `compiler/modules/diagnostics.svr`.

| Code | Message | Hint |
|---:|---|---|
| 10 | unknown character |  |
| 12 | function `main` not found |  |
| 20 | invalid array length |  |
| 21 | invalid type name |  |
| 23 | expected `struct` |  |
| 24 | expected type name |  |
| 25 | expected `{` after struct name |  |
| 26 | expected field name |  |
| 27 | expected `:` after field name |  |
| 28 | expected `}` closing struct |  |
| 30 | expected `]` |  |
| 31 | expected type name |  |
| 32 | expected `>` closing pointer type |  |
| 33 | expected `)` |  |
| 34 | expected `]` closing array literal |  |
| 35 | invalid expression |  |
| 40 | expected binding name after `let` |  |
| 41 | expected `{` |  |
| 42 | unclosed block, expected `}` |  |
| 43 | expected `fn` declaration |  |
| 44 | expected function name |  |
| 45 | expected `(` after function name |  |
| 46 | expected parameter name |  |
| 47 | expected `:` after parameter name |  |
| 48 | expected `)` closing parameters |  |
| 49 | expected `{` for function body |  |
| 50 | unclosed function body, expected `}` |  |
| 51 | unknown top-level declaration |  |
| 52 | unterminated string literal |  |
| 53 | invalid escape in string literal |  |
| 54 | invalid numeric literal |  |
| 55 | invalid numeric literal |  |
| 56 | unterminated or empty character literal |  |
| 57 | invalid character literal |  |
| 59 | unterminated block comment |  |
| 60 | unknown name | declare the name with `let`, `const`, or `fn` before use |
| 61 | unknown type or struct |  |
| 62 | invalid index operation |  |
| 70 | field not found |  |
| 71 | field not found |  |
| 72 | index must be an integer |  |
| 73 | operand is not an lvalue |  |
| 74 | dereference requires a pointer |  |
| 75 | invalid operand for `&` or `&mut` |  |
| 76 | unknown function | check the function name spelling and make sure it is declared |
| 77 | mismatched argument |  |
| 78 | unknown statement |  |
| 79 | `continue` outside a loop |  |
| 80 | `break` outside a loop |  |
| 81 | `int_to_ptr` requires 1 argument |  |
| 82 | `ptr_to_int` requires 1 argument |  |
| 83 | `arg_count` takes no arguments |  |
| 84 | `raw_arg` requires 1 argument |  |
| 85 | `syscall` requires 7 arguments |  |
| 86 | invalid compound assignment operator |  |
| 87 | local frame exceeds 512 slots |  |
| 88 | wrong builtin arity |  |
| 90 | array literal element count mismatch |  |
| 91 | function has more than 256 parameters |  |
| 92 | struct or enum has more than 256 fields |  |
| 93 | invalid struct literal |  |
| 94 | mismatched field in struct literal |  |
| 95 | assignment to immutable value | use `let mut`, `*mut T`, or `&mut` for values that can change |
| 96 | type mismatch | check the type; use `as Type` for an explicit conversion |
| 97 | invalid cast | casts are for scalars only; dangerous pointer casts require `unsafe` |
| 98 | condition must have type `bool` | conditions of `if`, `while`, and `for` must have type `bool` |
| 99 | operation requires `unsafe` context | wrap the operation in `unsafe { ... }` or mark the function as `unsafe fn` |
| 100 | invalid `const` syntax |  |
| 101 | invalid constant expression |  |
| 102 | division by zero in constant expression |  |
| 103 | invalid cast in constant expression |  |
| 105 | expected enum variant name |  |
| 106 | enum variant value must be an integer |  |
| 107 | `const` type must be scalar |  |
| 108 | recursive or infinite type |  |
| 109 | type is not declared |  |
| 110 | wrong number of function arguments | match the argument count to the function declaration |
| 111 | `return` value type mismatch | match the `return` value to the function result type |
| 112 | `let` without a type requires an initial value |  |
| 113 | operator operand type mismatch | check the left and right operand types; use `as` when needed |
| 115 | field access on enum value |  |
| 118 | duplicate name or declaration | every declaration name must be unique in a compilation unit |
| 119 | expected `enum` | write enum declarations as `enum Name { ... }` |
| 120 | expected `}` closing enum |  |
| 121 | expected `{` after `unsafe` | write unsafe blocks as `unsafe { ... }` |
| 122 | division by zero | ensure the divisor is non-zero before `/` or `%` |

## Notes

- Codes are stable identifiers for tests/tools, but the exact message text may still improve in pre-1.0 releases.
- Lexer codes include 10 and 52–59; parser codes are mostly 20–51; type/codegen/constant codes are 60 and above. Some numbers are unused.
- `error 122` rejects division/modulo by a constant zero (`/`, `%`, `/=`, `%=`).
