# Syntax Reference (Implemented Subset)

This page documents the syntax accepted by the current Svara Core compiler (0.13.0).

## Entry point

Programs must define `main` with one of these validated shapes:

```svara
fn main() -> i64 {
    return 0
}
```

or the two-parameter form:

```svara
fn main(argc: i64, argv: i64) -> i64 {
    return argc
}
```

`unsafe fn main` is explicitly allowed for raw-pointer tools. The compiler validates exact name bytes, parameter count/types, and the `i64` result before code generation. Missing `main`, wrong parameter counts/types, `void main`, and non-`i64` results fail with error 12. Parameter names in the two-parameter form are conventional; count and types are enforced.

## Comments

```svara
// line comment
# line comment
/* block comment (does not nest) */
```

## Names and reserved identifiers

- Identifiers are ASCII letters/digits/underscore, starting with a letter or underscore.
- Keywords (see [grammar.md](grammar.md)) are not valid declaration names.
- Builtin names (`print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`) and primitive type names `i64`, `u8`, `bool` are reserved for user declarations: functions, structs, enums, fields, variants, constants, parameters, and local bindings may not redeclare them (error 128). Keyword and builtin lookup compares full source bytes after a hash prefilter.

## Functions

```svara
fn add(a: i64, b: i64) -> i64 {
    return a + b
}

unsafe fn add_raw(p: *const i64) -> i64 {
    return *p + 1
}
```

- Function parameter types are required.
- Result type is optional (defaults to `void`).
- `return` with no value is allowed in `void` functions; `return expr` must match the result type.
- Non-void functions must return on every path under conservative analysis (error 124). `void` functions may fall through. An unbounded `while true`/`for` loop with no `break` counts as non-fallthrough; an `if` requires both branches to return.
- `unsafe fn` may only be called from an `unsafe` block or inside another `unsafe fn`.

## Bindings and mutability

```svara
let x: i64 = 10          // immutable
let mut y: i64 = 0       // mutable
let mut z = 5            // type inferred (i64)
let mut zero: i64        // zero-initialized
y = y + x
y += 2
const LIMIT: i64 = 100   // compile-time constant (scalar)
```

- `let` bindings are immutable; assignment to them is rejected (error 95).
- `let mut` bindings are mutable. The `mut` keyword is also used in `*mut T` and `&mut`.
- Local bindings may omit the type if an initializer is present (type inference).
- A local binding without an initializer must have a type and is zero-initialized.
- `const` is an immutable binding; global constants are evaluated at compile time and must be scalar. There is a limit of 512 global constants (error 129).

## Control flow

```svara
if cond {
    // ...
} else if other {
    // ...
} else {
    // ...
}

while cond {
    // ...
}

for let mut i: i64 = 0; i < 10; i += 1 {
    // C-style for loop; any of the three clauses may be empty
}

while true {
    break
}
```

- Conditions must have type `bool`.
- `break` and `continue` only valid inside loops.
- `for` uses C-style `init; condition; step` clauses.
- Loop nesting is limited to 512 active loops (error 129).

In this version, `loop`, `match`, `in`, `defer`, and inline `asm` are **not** implemented.

## Types

Implemented types:

- `i64` (8 bytes), `u8` (1 byte), `bool` (1 byte), `void`
- `usize` and `isize` (currently aliases of 64-bit `i64`)
- pointers: `*T` / `*mut T` (mutable pointer), `*const T` (const pointer)
- fixed arrays: `[T; N]`
- `struct` types and C-like `enum` types

See [types.md](types.md) for details.

## Structs

```svara
struct Pair {
    a: i64
    b: i64
}

fn main() -> i64 {
    let mut p: Pair = Pair { a: 1, b: 2 }
    p.a = 10
    return p.a + p.b
}
```

Fields are laid out in declaration order with natural alignment/padding; struct literals require all fields. Empty structs (`struct Empty { }`) are supported. Struct values copy by value on binding, assignment, arguments, and returns; aggregate equality (`==`/`!=`) is not implemented. Structs/enums are limited to 256 fields/variants (error 92).

## Enums

```svara
enum Color { Red, Green = 5, Blue }

fn main() -> i64 {
    let c: Color = Color.Green
    let n: i64 = c as i64
    return n
}
```

Enum variants are integer constants (8-byte enum type) with automatic or explicit values; values must fit in `i64` and auto-increment overflow is error 125. There are no payload/tagged variants.

## Arrays

```svara
fn sum(a: [i64; 3]) -> i64 {
    return a[0] + a[1] + a[2]
}

fn main() -> i64 {
    let mut a: [i64; 3] = [10, 20, 12]
    let mut zero: [i64; 3]
    a[1] = 30
    return sum(a) + sum([1, 2, 3]) + zero[0]
}
```

- Fixed array indexing is bounds-checked, including negative indexes; out-of-range stops the program with exit code 134.
- Zero-length arrays `[T; 0]` are supported; any index traps with exit code 134, and `[]` is a valid literal for `[T; 0]`.
- Negative array lengths are rejected at parse time (error 20).
- Pointer indexing is not bounds-checked and requires an `unsafe` context.
- Array literals must match the declared element count; arrays copy by value.
- Array/struct equality (`==`/`!=`) is not implemented (error 113).

## Expressions

```svara
let x: i64 = (1 + 2) * 3
let y: i64 = x % 5
let b: bool = true && false || !false
let bits: i64 = (x << 2) | (y ^ 1) & 7
let flag: bool = not (x == 0) or (y > 1)
let wide: u8 = (x as u8)
```

- Arithmetic: `+ - * / %` (with compound assignments `+= -= *= /= %=`)
- Bitwise: `& | ^ << >>`
- Comparison: `== != < <= > >=`
- Logical: `&&`/`and`, `||`/`or`, `!`/`not` with short-circuit evaluation
- Cast: `expr as Type`
- Address-of: `&x` yields `*const T`; `&mut x` yields `*mut T` (both require `unsafe`)
- Dereference: `*p` (requires `unsafe`)
- Postfix: `f(args...)`, `obj.field`, `arr[index]`, `ptr[index]` (pointer indexing requires `unsafe`)

`u8` values widen implicitly to `i64`; integer arithmetic promotes operands to `i64` and produces `i64`. Narrowing to `u8` requires an explicit `as` cast, occurs on storage into `u8` declarations/parameters, and wraps on compound assignment to a `u8` target. `bool` does not implicitly convert to/from integers. `~` is bitwise NOT on integer values.

Division/modulo by a statically recognizable zero (literal `0`, a zero global `const`, unary negation of a zero, or a cast of a zero) in `/`, `%`, `/=`, or `%=` is rejected at compile time (error 122); zero in a global `const` expression is error 102, constant `INT64_MIN / -1` or `% -1` is error 123, and runtime zero divisors or signed overflow trap with exit code 136.

Shift counts: a compile-time-foldable count must be in `0..63` or compilation fails with error 126; runtime counts are masked to six bits (`count & 63`) for both `<<` and `>>`. `>>` is arithmetic (sign-preserving); `<<` wraps modulo 64 bits.

## Pointers and unsafe

```svara
fn main() -> i64 {
    let mut x: i64 = 41
    unsafe {
        let mut p: *mut i64 = &mut x
        *p += 1
        let q: *const i64 = p
        return *q
    }
}
```

`unsafe { ... }` blocks and `unsafe fn` are supported. `unsafe` is required (error 99) for:

- pointer dereference (`*p`), pointer indexing (`p[i]`), and field access through a pointer (`p.field`);
- pointer arithmetic (`+`/`-` involving pointers, including difference `p - q`);
- pointer comparisons (`<`, `<=`, `>`, `>=`, `==`, `!=`) where either operand is a pointer; ordering compares unsigned addresses;
- address-of (`&` and `&mut`);
- pointer↔integer casts and pointer casts between different element types;
- calling an `unsafe fn`;
- the six low-level builtins `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, and `memset`;
- raw-pointer builtin roles: `print` with a pointer argument, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, and `read_all`.

Scalar `print` (`i64`/`u8`/`bool`/enum), `close`, `exit`, and `arg_count` remain safe outside `unsafe`. For example, `print("text")` passes a raw `*u8` pointer and must be inside `unsafe` (or an `unsafe fn`). See [safety.md](safety.md) for the full safety model and remaining gaps.

## Literals

- Decimal integers, `0x`/`0X` hex, `0b`/`0B` binary, `_` separators. Literals must fit `i64` (positive magnitude up to `INT64_MAX`; `INT64_MIN` is written with unary minus plus the magnitude literal); out-of-range literals fail with error 125. Malformed digits fail with errors 54/55.
- Character literals `'A'` (ASCII with escapes).
- String literals `"..."` with escapes `\n \t \r \0 \" \\ \' \xHH`; type is `*const u8`.
- Boolean literals `true` and `false`.

## Builtins

See [stdlib.md](stdlib.md) for the complete list and signatures.

## Not supported (current compiler)

- `str`/slice types, tagged unions, generics, traits, closures, `defer`
- `loop`, `match`, inline `asm`
- modules/imports (multi-file compilation merges sources into one unit)
- floats
- optimizer and non-x86_64 backends
