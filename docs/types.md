# Types, Layout, and Aggregate Behavior

This document describes the type behavior implemented by the current compiler (0.13.0).

## Primitive types

| Type | Size | Notes |
|---|---:|---|
| `i64` | 8 | signed 64-bit integer; arithmetic wraps in two's complement |
| `u8` | 1 | unsigned 8-bit integer (range 0..255) |
| `bool` | 1 | `true` / `false` |
| `void` | 0 | result type for functions that return nothing |
| `usize` | 8 | currently an alias for `i64` |
| `isize` | 8 | currently an alias for `i64` |

Other primitive type names (such as `i32`, `u32`, `u64`, `char`, floats) are **not implemented**. The primitive type names `i64`, `u8`, and `bool` (and keywords) are reserved for declarations; redeclaring them is error 128.

## Numeric literals

- Decimal, `0x`/`0X` hexadecimal, and `0b`/`0B` binary integer literals are parsed with exact byte arithmetic; `_` separators are allowed.
- Positive literals must fit in `0..9223372036854775807` (`INT64_MAX`). Larger decimal/hex/binary literals are rejected with error 125 instead of wrapping silently.
- The standard `INT64_MIN` spelling is unary minus applied to the magnitude literal: `-9223372036854775808` (also `-0x8000000000000000` and the equivalent binary spelling). The positive magnitude by itself is out of range and rejected with error 125.
- Malformed literals and invalid digits in a base are rejected by the lexer/parser (errors 54/55), not accepted as truncated values.
- `u8` literals must be in `0..255`; `300 as u8` and `(-1) as u8` wrap to the low 8 bits via explicit cast.
- Enum variant values are `i64` literals (optionally negated); out-of-range variant values and automatic increment past `INT64_MAX` are rejected with error 125.
- Global `const` evaluation uses the same range and overflow checks.

## Shift rules

- Shift operators are `<<` and `>>` on integer values; operands promote to `i64`.
- A compile-time-foldable shift count must be in `0..63`; otherwise compilation fails with error 126 in parser/constant evaluation, type checking, and code generation. This includes global `const` expressions and ordinary expressions whose right side constant-folds (for example `1 << 64`, `1 << -1`).
- Runtime shift counts are masked to six bits (`count & 63`) before the shift, both for `<<` and `>>`. For example `1 << 64` with a runtime count yields `1`.
- `<<` wraps modulo 64 bits; `>>` is an arithmetic shift preserving the sign bit (for example `-8 >> 2 == -2`).
- Division/modulo rules are separate from shifts: zero divisors and `INT64_MIN / -1` / `% -1` remain compile-time errors (102/122/123) or runtime traps (exit 136).

## Pointers

- `*T` and `*mut T` are mutable raw pointers (8 bytes).
- `*const T` is a const raw pointer (8 bytes).
- `&x` produces a `*const T`; `&mut x` produces a `*mut T`; both require an `unsafe` context (error 99).
- Pointer element types matter: comparing or assigning pointers with different element types requires explicit unsafe casts (error 96/99 otherwise).
- `*mut T` can safely convert to `*const T`; writing through `*const T` is rejected (error 95).
- `*void` is compatible with pointer types (used by `int_to_ptr`).
- The following require an `unsafe` context (error 99): pointer dereference (`*p`), pointer indexing (`p[i]`), field access through a pointer (`p.field`), pointer arithmetic (`+`/`-` involving pointers, including `p - q`), and all pointer comparisons (`< <= > >= == !=`).
- Pointer `< <= > >=` use unsigned address comparison in generated code (`setb/setae/setbe/seta`), so addresses above the sign bit order correctly. Ordering is only meaningful for related pointers; equality is the appropriate identity check.
- Pointer arithmetic with a zero-sized pointee is guarded: adding an offset preserves the pointer and pointer difference is 0.

There are no Rust-style `&T` / `&mut T` reference types in the current type syntax.

## Arrays

- Fixed arrays: `[T; N]`, where `N` is a non-negative integer literal or integer `const`. Negative lengths are rejected (error 20).
- Zero-length arrays `[T; 0]` are implemented. Their data size is 0 and alignment follows the element type; storage uses a 1-slot frame fallback. Any index traps with exit code 134, and pointer arithmetic with a zero-sized pointee preserves the pointer (difference 0).
- Array literals: `[...]`; the empty literal `[]` is valid for a zero-length array.
- Indexing: `arr[i]` (bounds-checked) and `ptr[i]` (unchecked, requires `unsafe`).
- Out-of-range fixed-array indexing, including negative indexes, stops the program with exit code 134.
- Arrays are laid out contiguously (`N * sizeof(T)`), aligned to the element alignment.
- Declared-but-uninitialized arrays are zero-initialized.
- Array elements copy by value. Array equality/ordering is not implemented (`==`/`!=` fail with error 113).

## Structs

```svara
struct Mixed {
    a: u8
    b: i64
    c: u8
}
```

- Fields are laid out in declaration order with natural alignment and padding; struct size includes tail padding to alignment. There is no minimum aggregate size of 8.
- Empty structs (`struct Empty { }`) are supported with size 0.
- Field access uses `.` (`value.x`, `ptr.x`; pointer field access requires `unsafe`).
- Structs are nominal types (name-based).
- Struct literals require every field; missing/duplicate/unknown fields are rejected. Struct literals zero-fill their frame storage before initializing fields.
- Struct values copy by value on binding, assignment, parameter passing, and return. Struct equality/ordering is not implemented (`==`/`!=` fail with error 113).

## Aggregates: copy semantics and internal ABI

Aggregate values (structs and arrays) use copy-by-value semantics on bindings, assignments, arguments, and returns:

- `size_data` returns the actual byte size. Arrays use `N * sizeof(T)`; structs use natural layout with tail padding.
- Frame allocation rounds aggregate storage up to 8-byte slots, with a 1-slot fallback for zero-sized aggregates.
- Aggregate expressions yield their data address. Locals and parameters store a pointer to inline data; assignment copies `size_data` bytes.
- Aggregate arguments are copied into a caller-frame temporary and passed by pointer.
- Aggregate returns use a hidden sret pointer at `16 + 8 * param_count`: the callee copies the data and returns the destination pointer in `rax`. Calls with aggregate returns push the sret pointer before the arguments and pop `param_count + 1` stack words.
- Local frame capacity is limited to 512 slots (error 87); functions are limited to 256 parameters (error 91) and structs/enums to 256 fields (error 92).

This ABI is internal to the Svara compiler; it is not a C/System V ABI and is not yet a frozen 1.0 guarantee.

## Enums

```svara
enum Code { A, B = 5, C }
```

- C-like enums without payload/tagged variants.
- Variant values default to successive integers starting at 0, or may be set explicitly (`B = 5`); values must fit in `i64` and automatic increment past `INT64_MAX` is error 125.
- Enum values are 8 bytes.
- Access variants with `Enum.Variant`; casting scalar values with `as` is supported.
- In integer arithmetic, enum values promote to `i64`.

## Type rules

- Integer arithmetic (`+ - * / %`), bitwise operators (`& | ^ << >>`), and unary integer operators (`-`, `~`) promote integer operands (`i64`, `u8`, enum) to `i64` and produce `i64`.
- `u8` values widen implicitly to `i64`; narrowing/wrapping to `u8` happens on explicit `as u8` casts, storage into `u8` declarations/parameters, and compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`), which normalizes the result to the target type before storing. Assigning a non-literal `i64` expression to `u8` still requires `as u8`.
- `u8` literals are range-checked (0..255); `300 as u8` and `(-1) as u8` wrap to the low 8 bits.
- Enum values widen implicitly to `i64`; conversions between different enums or integer/enum assignments require explicit casts.
- `bool` does not implicitly convert to or from integers.
- Conditions in `if`, `while`, and `for` must have type `bool`.
- Division/modulo by a statically recognizable zero (`/`, `%`, `/=`, `%=`) is rejected at compile time (error 122). Zero in a global `const` expression is error 102. Constant `INT64_MIN / -1` or `% -1` is error 123.
- Runtime `/`, `%`, `/=`, `%=` check the divisor and signed overflow, trapping deterministically with exit code 136.
- Non-void functions must return on every path under conservative analysis (error 124); `void` functions may fall through.
- Local variables without initializers must have an explicit type and are zero-initialized (scalars, arrays, structs).
- Type inference works from initializers (`let mut x = 5` gives `i64`).
- Aggregate `==`/`!=` is not implemented and fails with error 113.

## Casts

Use `as` for explicit conversions:

```svara
let small: u8 = 300 as u8
let n: i64 = p as i64
let p2: *mut u8 = n as *mut u8
```

- Scalar casts are explicit (`i64`, `u8`, `bool`, enum).
- Pointer↔integer and pointer↔different-pointer casts require an `unsafe` context.
- Casting pointer values is low-level unsafe behavior.
- `as` casts on aggregates are invalid (error 97).

## Limits / not implemented

- `usize`/`isize` remain aliases of `i64`; distinct semantics are deferred.
- No `str`/slice language type (strings are `*const u8` C-style byte pointers; raw-pointer operations require `unsafe`).
- No generics, traits, or tagged unions.
- No floating point types.
- No aggregate equality/ordering.
- No C/System V aggregate ABI or `extern "C"`/FFI.
- No explicit alignment/packed-layout control; layout is the compiler's natural layout.
- Compiler resource limits (input sizes, 512 frame slots, 256 parameters/fields, 512 constants, symbol/loop/cache limits) are documented in [compiler.md](compiler.md) and centralized in `compiler/modules/core.svr`; exhaustion reports error 129 and exit 5.
