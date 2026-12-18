# Types and Layout

This document describes the type behavior implemented by the current compiler.

## Primitive types

| Type | Size | Notes |
|---|---:|---|
| `i64` | 8 | signed 64-bit integer |
| `u8` | 1 | unsigned 8-bit integer (range 0..255) |
| `bool` | 1 | `true` / `false` |
| `void` | 0 | result type for functions that return nothing |
| `usize` | 8 | currently an alias for `i64` |
| `isize` | 8 | currently an alias for `i64` |

Other primitive type names (such as `i32`, `u32`, `u64`, `char`, floats) are **not implemented**.

## Pointers

- `*T` and `*mut T` are mutable raw pointers (8 bytes).
- `*const T` is a const raw pointer (8 bytes).
- `&x` produces a `*const T`; `&mut x` produces a `*mut T`.
- Pointer element types matter: comparing or assigning pointers with different element types requires explicit unsafe casts (error 96/99 otherwise).
- `*mut T` can safely convert to `*const T`; writing through `*const T` is rejected (error 95).
- `*void` is compatible with pointer types (used by `int_to_ptr`).

There are no Rust-style `&T` / `&mut T` reference types in the current type syntax.

## Arrays

- Fixed arrays: `[T; N]`.
- Array literals: `[1, 2, 3]`.
- Indexing: `arr[i]` (bounds-checked) and `ptr[i]` (unchecked).
- Out-of-range fixed-array indexing stops the program with exit code 134.
- Arrays are laid out contiguously (`N * sizeof(T)`), aligned to the element alignment.
- Declared-but-uninitialized arrays are zero-initialized.

## Structs

```svara
struct Mixed {
    a: u8
    b: i64
    c: u8
}
```

- Fields are laid out in declaration order with natural alignment and padding.
- Field access uses `.` (`p.x`, `ptr.x`).
- Structs are nominal types (name-based).
- Struct literals require every field; missing/duplicate/unknown fields are rejected.
- Basic struct assignment, by-value parameter passing, and return values are supported in tested cases.

## Enums

```svara
enum Code { A, B = 5, C }
```

- C-like enums without payload/tagged variants.
- Variant values default to successive integers starting at 0, or may be set explicitly (`B = 5`).
- Enum values are 8 bytes.
- Access variants with `Enum.Variant`; casting scalar values with `as` is supported.

## Type rules

- `u8` widens implicitly to `i64`; `i64` narrowing to `u8` requires `as`.
- Enum values widen implicitly to `i64`; conversions between different enums or integer/enum assignments require explicit casts.
- `bool` does not implicitly convert to or from integers.
- Conditions in `if`, `while`, and `for` must have type `bool`.
- Integer literal assigned to `u8` is range-checked (0..255).
- Division/modulo by a constant zero is rejected at compile time (error 122).
- Local variables without initializers must have an explicit type and are zero-initialized (scalars, arrays, structs).
- Type inference works from initializers (`let mut x = 5` gives `i64`).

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

## Limits / not implemented

- No `str`/slice language type (strings are `*const u8` C-style byte pointers).
- No generics, traits, or tagged unions.
- No floating point types.
- Basic struct/array by-value arguments/returns/assignment work, but a complete ABI/layout conformance matrix for all aggregate shapes is not yet specified.
