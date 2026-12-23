# RFC-007 — Core Library

| Field | Value |
|---|---|
| RFC | 007 |
| Title | Core Library |
| Status | **Historical proposal / draft; only builtins implemented** |
| Draft date | 2026-12-16 |
| Depends on | RFC-002, RFC-003, RFC-004, RFC-006 |

> **Implementation note (0.13.0):** There is no separate standard library package system yet. Implemented builtins: `print`, `read`, `write`, `open`, `close`, `exit`, `int_to_ptr`, `ptr_to_int`, `arg_count`, `raw_arg`, `syscall`, `mmap`, `memcpy`, `memset`, `strlen`, `str_eq`, `write_all`, `read_all`. `int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`, and raw-pointer roles (`print` with a pointer, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`) require an `unsafe` context; scalar `print`, `close`, `exit`, and `arg_count` stay safe. See [../stdlib.md](../stdlib.md) and [../safety.md](../safety.md).

## 1. Summary

RFC-007 sketches minimum core library layers for the native compiler ecosystem: OS/file/memory/text/error helpers with explicit unsafe boundaries.

## 2. Goals

- Provide enough low-level functionality for self-hosting compiler/tooling.
- Keep APIs explicit about pointers, lengths, and failure codes.
- Avoid building a large standard library before language semantics stabilize.
- Keep unsafe operations visible and reviewable.

## 3. Non-goals (initial)

- Rich collections/generics-based containers (deferred until generics).
- Async/concurrency runtime.
- Full POSIX/Win32 portability layer.
- Package manager/module registry.
- High-level formatted I/O or JSON/networking libraries.

## 4. Layers (proposal)

- Sys/OS layer: process exit, args, file descriptors, read/write/open/close, mmap, raw syscall.
- Memory layer: memory copy/set, allocation helpers, pointer conversions.
- Bytes/text layer: C-string length/equality, byte read/write helpers, later safe bytes/str views.
- Error layer: integer error codes/concrete error structs, later tagged/Result-based APIs.

## 5. Minimum API (proposal)

### Sys/OS

- `syscall(...)`, `exit`, `arg_count`, `raw_arg`, `read`, `write`, `open`, `close`, `mmap`.
- Current implementations are direct builtins/Linux syscalls rather than a wrapped library.

### Memory

- `memcpy`, `memset`, `int_to_ptr`, `ptr_to_int`, plus allocator helpers (`mmap` now; general alloc/free open).

### Bytes/Text

- C-string helpers `strlen`, `str_eq`; write/read loops `write_all`, `read_all`; `print` output helper.
- Safe `[]u8`/`str` APIs were proposed but are not implemented yet.

### Errors

- Builtins traditionally return integer results; e.g., `-1` on syscall/file errors.
- Concrete error structs and `Result`-like types were proposed but not implemented as a standard library.

## 6. Unsafe boundary

- Builtins that touch raw memory/syscalls are low-level and unsafe-by-nature (`int_to_ptr`, `ptr_to_int`, `syscall`, `mmap`, `memcpy`, `memset`).
- As of 0.13.0 these low-level builtins require an `unsafe` context (error 99). Raw-pointer roles of I/O/string builtins (`print` with a pointer argument, `read`, `write`, `open`, `raw_arg`, `strlen`, `str_eq`, `write_all`, `read_all`) also require `unsafe`; scalar `print`, `close`, `exit`, and `arg_count` remain callable in safe code. Safe `str`/slice wrappers remain planned work; see [../safety.md](../safety.md).
- Compiler validates builtin arity and argument types at compile time.

## 7. Impact on self-hosting

- Bootstrap/test tool and formatter are written in Svara using these builtins.
- Direct Linux syscalls avoid libc dependency.
- Additional core library features must remain implementable in the small self-hosted compiler.

## 8. Acceptance criteria (historical)

- Bootstrap/tools/tests compile using only compiler builtins and language features.
- Builtin arity/type validation exists.
- Docs accurately list builtins and their limits.
- No claim of safe slices/str/error library before implemented.

## 9. Open questions (historical)

- API names/signatures and error code conventions.
- Safe byte/slice/str API design.
- Allocation API (`alloc`/`free` vs arena/bump).
- Error struct/Result design and module/package layout.
- Whether syscall/memory builtins should require `unsafe`.
