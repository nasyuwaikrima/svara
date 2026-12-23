# Builtins / Standard Facilities

Svara Core currently exposes a small set of compiler builtins. There is not yet a separate standard library package system.

Builtin names are reserved: user declarations may not redeclare them (error 128).

## I/O and process

- `print(value) -> void` — with a scalar value (`i64`/`u8`/`bool`/enum), writes decimal representation plus newline and is **safe** outside `unsafe`. With a `*u8` pointer, writes the NUL-terminated bytes to stdout; passing a raw pointer requires an `unsafe` context (error 99).
- `read(fd: i64, buf: *u8, len: i64) -> i64` — requires `unsafe`.
- `write(fd: i64, buf: *u8, len: i64) -> i64` — requires `unsafe`.
- `open(path: *u8, flags: i64, mode: i64) -> i64` — requires `unsafe`.
- `close(fd: i64) -> i64` — safe.
- `exit(code: i64) -> void` — safe.

## Pointers and memory

All builtins in this section require an `unsafe` context (error 99):

- `int_to_ptr(value: i64) -> *void` (assignable to pointer types)
- `ptr_to_int(ptr: *T) -> i64`
- `memcpy(dst: *u8, src: *u8, len: i64) -> void`
- `memset(dst: *u8, value: i64, len: i64) -> void`
- `strlen(ptr: *u8) -> i64`
- `str_eq(a: *u8, b: *u8) -> bool`
- `mmap(length: i64) -> *u8` (anonymous memory mapping helper)

## Program arguments

- `arg_count() -> i64` — safe.
- `raw_arg(index: i64) -> *u8` — requires `unsafe` (raw-pointer role).

## Syscalls

- `syscall(number, a1, a2, a3, a4, a5, a6) -> i64` — exactly 7 arguments; low-level Linux x86-64 syscall interface; requires `unsafe`.

## Convenience

Both require `unsafe` (error 99):

- `write_all(fd: i64, buf: *u8, len: i64) -> i64`
- `read_all(fd: i64, buf: *u8, len: i64) -> i64`

## Notes

- Builtin names are English-only and reserved for user declarations (error 128). Keyword/builtin lookup compares full source bytes after a hash prefilter.
- Argument counts and types are validated at compile time (errors 81-88, 96).
- `unsafe` is required for the six low-level builtins (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`), raw-pointer I/O/string builtin roles (`print` with pointer, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`), pointer arithmetic/comparisons, address-of, pointer dereference/index/field access, dangerous pointer casts, and `unsafe fn` calls.
- Scalar-only builtins (`print` with scalar, `close`, `exit`, `arg_count`) remain safe outside `unsafe`.
- There is no safe `str`/slice wrapper yet; safe string/byte I/O wrappers are planned for 0.14 (see [safety.md](safety.md)).
- Exact code generation behavior is defined in `compiler/modules/codegen.svr`.
