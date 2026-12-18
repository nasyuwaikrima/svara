# Grammar (Implemented Subset)

This is an informal grammar for the currently implemented Svara Core subset. The compiler in `compiler/` is the source of truth.

```text
program      := item*
item         := function | struct_def | enum_def | global_const

function     := "unsafe"? "fn" ident "(" params? ")" ("->" type)? block
params       := param ("," param)*
param        := ident ":" type

struct_def   := "struct" ident "{" field_sep* field (field_sep+ field)* field_sep* "}"
field        := ident ":" type
field_sep    := "," | ";" | newline

enum_def     := "enum" ident "{" enum_variant (","? enum_variant)* "}"
enum_variant := ident ("=" "-"? integer)?

global_const := "const" ident (":" type)? "=" expr

type         := "void"
              | "usize" | "isize"
              | "i64" | "u8" | "bool"
              | "*" ("mut" | "const")? type
              | "[" type ";" integer "]"
              | ident

block        := "{" stmt* "}"

stmt         := let_stmt
              | const_stmt
              | if_stmt
              | while_stmt
              | for_stmt
              | "break"
              | "continue"
              | return_stmt
              | unsafe_stmt
              | assign_or_expr_stmt

let_stmt     := "let" "mut"? ident (":" type)? ("=" expr)?
const_stmt   := "const" ident (":" type)? ("=" expr)?
if_stmt      := "if" expr block ("else" (if_stmt | block))?
while_stmt   := "while" expr block
for_stmt     := "for" stmt? ";" expr? ";" stmt? block
return_stmt  := "return" expr?
unsafe_stmt  := "unsafe" block
assign_or_expr_stmt := expr (assign_op expr)?
assign_op    := "=" | "+=" | "-=" | "*=" | "/=" | "%="

expr         := or_expr
or_expr      := and_expr (("||" | "or") and_expr)*
and_expr     := bit_or (("&&" | "and") bit_or)*
bit_or       := bit_xor ("|" bit_xor)*
bit_xor      := bit_and ("^" bit_and)*
bit_and      := equality ("&" equality)*
equality     := relational (("==" | "!=") relational)*
relational   := shift (("<" | "<=" | ">" | ">=") shift)*
shift        := additive (("<<" | ">>") additive)*
additive     := term (("+" | "-") term)*
term         := cast (("*" | "/" | "%") cast)*
cast         := unary ("as" type)*
unary        := ("!" | "not" | "-" | "*" | "&" "mut"?) unary | postfix
postfix      := primary ("(" args? ")" | "." ident | "[" expr "]")*
primary      := integer | char_lit | string_lit | "true" | "false"
              | ident | "(" expr ")" | array_lit | struct_lit
array_lit    := "[" (expr ("," expr)*)? "]"
struct_lit   := ident "{" (ident ":" expr (","? ident ":" expr)*)? "}"
```

## Notes

- Identifiers are ASCII letters/digits/underscore, starting with a letter or underscore.
- Newlines terminate declarations/statements unless inside parentheses/brackets/braces; commas separate parameters, arguments, fields, and array elements.
- `let mut` is the mutable binding form; `*mut T`/`*const T` are pointer types; `&x` produces `*const T`, `&mut x` produces `*mut T`.
- A global `const` without an explicit type defaults to `i64`; an annotated global `const` must be scalar.
- A local `let`/`const` without a type requires an initializer. Typed bindings without an initializer are zero-initialized.
- Fixed arrays use `[T; N]` only; prefix-style array types are rejected.
- `for` is C-style (`init; condition; step`), not range-based.
- The parser/compiler rejects constructs that look plausible but are not implemented (`var`, `loop`, `match`, `in`, `defer`, `asm`, `&T` reference types, generic syntax, etc.).
