# Builtins / Standard Facilities

Svara Core currently exposes a small set of compiler builtins. There is not yet a separate standard library package system.

## I/O and process

- `print(value) -> void` — with a `*u8` value, writes the NUL-terminated bytes to stdout; with a scalar (`i64`/`u8`/`bool`/enum), prints decimal representation plus newline.
- `read(fd: i64, buf: *u8, len: i64) -> i64`
- `write(fd: i64, buf: *u8, len: i64) -> i64`
- `open(path: *u8, flags: i64, mode: i64) -> i64`
- `close(fd: i64) -> i64`
- `exit(code: i64) -> void`

## Pointers and memory

- `int_to_ptr(value: i64) -> *void` (assignable to pointer types)
- `ptr_to_int(ptr: *T) -> i64`
- `memcpy(dst: *u8, src: *u8, len: i64) -> void`
- `memset(dst: *u8, value: i64, len: i64) -> void`
- `strlen(ptr: *u8) -> i64`
- `str_eq(a: *u8, b: *u8) -> bool`
- `mmap(length: i64) -> *u8` (anonymous memory mapping helper)

## Program arguments

- `arg_count() -> i64`
- `raw_arg(index: i64) -> *u8`

## Syscalls

- `syscall(number, a1, a2, a3, a4, a5, a6) -> i64` — exactly 7 arguments; low-level Linux x86-64 syscall interface.

## Convenience

- `write_all(fd: i64, buf: *u8, len: i64) -> i64`
- `read_all(fd: i64, buf: *u8, len: i64) -> i64`

## Notes

- Builtin names are English-only.
- Argument counts and types are validated at compile time (errors 81-88, 96).
- Low-level builtins `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, and `memset` require an `unsafe` context (error 99).
- Other builtins that accept raw pointers (`print` with a `*u8`, `read`, `write`, `open`, `strlen`, `str_eq`, `write_all`, `read_all`) and `raw_arg` remain callable in safe code in 0.12.0; this is a documented gap in [safety.md](safety.md).
- Exact code generation behavior is defined in `compiler/modules/codegen.svr`.
