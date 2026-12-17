# RFC-007 — Core Library

| Bidang | Isi |
|---|---|
| RFC | 007 |
| Judul | Core Library |
| Status | **Proposal / Draft; builtin compiler + stdlib minimal tersedia, modul pustaka belum** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001..006 |
| Mempengaruhi | stdlib, syscall wrappers, tooling, examples, self-hosting |

> **Catatan implementasi 0.10.0:** dokumen ini tetap proposal desain. Yang tersedia saat ini adalah builtin compiler (`cetak`, `baca`, `tulis`, `buka`, `tutup`, `keluar`, `mmap`, `syscall`, konversi pointer/argumen) dan builtin stdlib minimal (`salin_memori`, `isi_memori`, `panjang_teks`, `teks_sama`, `tulis_semua`, `baca_semua`) yang tercantum di [svara-core.md](../../native/svara-core.md) dengan validasi argumen berposisi; belum ada pustaka standar sebagai modul/impor bahasa terpisah.

## 1. Ringkasan

RFC ini mendefinisikan batas core library Svara 0.8. Fokus: API minimum untuk systems programming dan self-hosting, di atas Linux x86-64 syscall, dengan boundary `unsafe` yang jelas.

## 2. Tujuan

- Menyediakan fondasi memory, bytes/str, I/O, proses, dan syscall.
- Menjaga API kecil, deterministik, dapat diaudit.
- Memungkinkan compiler/alat Svara ditulis dengan model 0.8.

## 3. Non-goal 0.8

- Networking stack lengkap.
- Filesystem abstraction lintas platform penuh.
- Async runtime.
- Package manager ecosystem.
- Format/print kaya.
- Collections kaya (map generik, dll) sebelum generics.

## 4. Lapisan

| Lapisan | Isi |
|---|---|
| `core` | tipe dasar, mem intrinsics, slice/str helpers, panic/abort |
| `sys` | syscall Linux x86-64 constants/wrappers unsafe |
| `io` | read/write/open/close file descriptor helpers |
| `mem` | arena/alloc primitives |
| `os` | exit, args, env (minimal) |
| `text` | UTF-8/bytes helpers minimal |

Nama modul final tergantung sistem module (belum ada; 0.8 mungkin masih single-namespace).

## 5. API minimum (proposal)

### 5.1 Sys/OS

- `syscall6(num, a1..a6) -> isize` (**unsafe**)
- `exit(code: i32) -> never` (atau noreturn convention)
- `write(fd: i32, buf: []u8) -> IoResult` (wrapper safe di atas unsafe syscall) — OQ
- `read(fd: i32, buf: []mut u8) -> IoResult`
- `open(path_cstr: *const u8, flags: i32, mode: i32) -> IoResult`
- `close(fd: i32) -> IoResult`

### 5.2 Memory

- `mem_copy(dst: *mut u8, src: *const u8, len: usize)` (**unsafe**)
- `mem_set(dst: *mut u8, value: u8, len: usize)` (**unsafe**)
- `arena_alloc(arena: *mut Arena, size: usize, align: usize) -> *mut u8` (unsafe/internal)

### 5.3 Bytes/str

- `str.as_bytes(self) -> []u8`
- `str.ptr(self) -> *const u8` (NUL-terminated backing, documented)
- `str.len(self) -> usize`
- `slice<T>.ptr/len`
- `bytes_eq(a: []u8, b: []u8) -> bool`

### 5.4 Error

- `struct Error { code: i32 }`
- `fn is_ok(e: Error) -> bool`
- result struct konkret per operasi I/O.

## 6. Boundary unsafe

- Syscall/raw pointer/mem_copy/mem_set: unsafe.
- Wrapper high-level boleh safe jika kontrak divalidasi (fd valid bukan tanggung jawab compiler, tapi API dapat mendefinisikan precondition; OQ).
- Pembuatan `str` dari bytes butuh validasi atau unsafe assert.

## 7. Dampak ke self-hosting

Compiler/alat butuh:
- argumen proses,
- baca file,
- tulis file/stdout/stderr,
- exit code,
- arena/mmap,
- manipulasi bytes.

Core library 0.8 harus cukup untuk menulis ulang `compiler_native/utama.svr` dan `alat/jalankan.svr`.

## 8. Kriteria penerimaan

- Daftar API minimum untuk self-hosting disetujui.
- Setiap API diberi kelas safe/unsafe.
- Error convention konsisten.
- Tidak bergantung pada generics.

## 9. Open Questions

- OQ-CL1 Syscall wrapper aman vs unsafe.
- OQ-CL2 Bentuk args/env API.
- OQ-CL3 `mmap` wrapper masuk core.
- OQ-CL4 Panic/abort mechanism.
- OQ-CL5 Apakah `print`/format masuk 0.8.

*Dokumen ini adalah proposal desain; status implementasi 0.10.0 dicatat di [svara-core.md](../../native/svara-core.md).*
