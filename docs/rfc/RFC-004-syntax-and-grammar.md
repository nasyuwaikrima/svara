# RFC-004 — Syntax & Grammar

| Bidang | Isi |
|---|---|
| RFC | 004 |
| Judul | Syntax & Grammar |
| Status | **Proposal / Draft; subset sintaks 0.8.0 diimplementasikan** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | RFC-001, RFC-002, RFC-003 |
| Mempengaruhi | RFC-005 (Bootstrap & Migration), RFC-006, RFC-007, compiler frontend |

> **Catatan implementasi 0.10.0:** dokumen ini tetap proposal desain. Sintaks yang sudah diimplementasikan adalah subset yang tercantum di [svara-core.md](../../native/svara-core.md): `fn`, `let`/`let mut`/`const`, `if`/`else`, `while`, `for`, `return`, `*mut`/`*const`, `[T; N]`, `and`/`or`/`not`, `enum` C-like, `&mut`, cast `as`, `unsafe {}`/`unsafe fn`; driver menerima beberapa berkas `.svr` sebagai satu unit kompilasi (tanpa `import`/modul bahasa), dan diagnostik berposisi per berkas tersedia; slice, `defer`, dan sintaks modul tetap belum tersedia.

## 1. Ringkasan

RFC ini mengusulkan arah sintaks Svara 0.8 yang internasional, eksplisit, dan mudah diparse oleh compiler monolitik. Sintaks ini **proposal**; grammar final hanya dikunci setelah keputusan semantik Prioritas A/B (RFC-002/003) cukup stabil.

Prinsip: sintaks mengikuti semantik, bukan sebaliknya.

## 2. Tujuan

- Memberi bentuk sintaks yang familiar bagi programmer systems (C/Rust/Zig-adjacent) tanpa menyalin salah satu bahasa.
- Menjaga grammar dapat diparse sederhana (LL/LR sederhana; cocok untuk compiler handwritten).
- Membuat batas `unsafe`, mutability, pointer, slice, dan error pattern terlihat jelas.
- Memudahkan migrasi mekanis dari sintaks lama.

## 3. Non-goal

- Macro kompleks.
- Syntax sugar berat (pattern matching kaya, destructuring kompleks, operator overloading).
- Kompatibilitas sintaks lama.
- Generics syntax final (ditunda).

## 4. Gaya leksikal (proposal)

### 4.1 Keyword (kandidat)

```text
fn var let const struct enum unsafe return if else while for break continue
true false null as mut extern syscall sizeof alignof defer
```

Catatan:
- `let`/`const` pemisahan final mengikuti OQ-B1/B2.
- `extern`/`defer`/`enum` tergantung keputusan cakupan 0.8.
- Tidak ada keyword Indonesia.

### 4.2 Komentar

```text
// line comment
/* block comment */
```

Komentar blok bersarang: **OQ-SY1** (rekomendasi: tidak bersarang, lebih sederhana).

### 4.3 Literal

```text
123
1_000
0xff
0b1010
"hello"        // str literal (proposal)
true false
null
```

Literal char/byte string: OQ.

## 5. Deklarasi (proposal)

### 5.1 Binding

```text
var x: i32 = 10;      // mutable
let y: i32 = 10;      // immutable binding (kandidat)
const N: usize = 4;   // compile-time constant (kandidat)
```

Dengan inferensi lokal terbatas:

```text
var x = 10;           // infer dari initializer
let name = "Svara";  // infer str
```

Aturan:
- Anotasi tipe opsional bila initializer jelas.
- Parameter fungsi wajib anotasi tipe.
- Binding top-level/global: aturan mutability/const ditentukan RFC-002/003.

**OQ-SY2:** Pemakaian `;` wajib atau gaya newline (rekomendasi: `;` wajib untuk 0.8, grammar sederhana).
**OQ-SY3:** `let` immutable vs `let mut` vs `var`.

### 5.2 Fungsi

```text
fn add(a: i32, b: i32) -> i32 {
    return a + b;
}

fn main() -> i32 {
    return 0;
}
```

Tanpa return value:

```text
fn log(msg: str) {
    // no return value
}
```

Aturan:
- Return type default: `void`/unit implisit bila dihilangkan (OQ-SY4).
- `return` wajib untuk keluar dengan nilai (tidak ada implicit tail expression di 0.8, rekomendasi).

### 5.3 Struct

```text
struct Point {
    x: i32,
    y: i32,
}

var p = Point { x: 1, y: 2 };
```

### 5.4 Enum C-like (jika diterima)

```text
enum Status {
    Ok,
    NotFound,
    IoError,
}
```

Tagged union payload ditunda.

## 6. Tipe (sintaks ilustratif)

```text
i8 i16 i32 i64
u8 u16 u32 u64
usize isize
bool
*mut T
*const T
[T; N]
[]T
[]mut T
str
```

Contoh:

```text
fn read(buf: []mut u8) -> ReadResult { ... }
fn puts(s: *const u8) -> i32 { ... }
```

**OQ-SY5:** Sintaks array `[T; N]` vs `[N]T` (lama). Rekomendasi: `[T; N]` (internasional umum).
**OQ-SY6:** Sintaks slice `[]T`/`[]mut T` vs `*[T]` dsb.

## 7. Ekspresi dan statement

### 7.1 If

```text
if x > 0 {
    do_something();
} else if x == 0 {
    do_zero();
} else {
    do_other();
}
```

Kondisi harus `bool`.

### 7.2 While

```text
while i < 10 {
    i = i + 1;
}
```

### 7.3 For (terbatas)

Kandidat 0.8 (hanya range integer):

```text
for i in 0..10 {
    // i: integer/index (aturan tipe final RFC-003)
}
```

Atau ditunda dan pakai `while` saja.

**OQ-SY7:** `for` range masuk 0.8 atau tunda? (rekomendasi: tunda jika menambah beban parser/semantik; `while` cukup.)

### 7.4 Block/unsafe

```text
unsafe {
    var v = *ptr;
}
```

**OQ-SY8:** `unsafe {}` saja, atau juga `unsafe fn`.

## 8. Pointer dan memori (sintaks ilustratif)

```text
var x: i32 = 10;
var p: *const i32 = &x;
var q: *mut i32 = &mut x;

unsafe {
    *q = 20;
}
```

Membuat slice dari raw pointer (unsafe, API ilustratif):

```text
unsafe {
    var s: []mut u8 = slice_from_raw(ptr, len);
}
```

## 9. Error pattern (sintaks ilustratif)

Tanpa generic Result:

```text
struct Error {
    code: i32,
}

struct ReadResult {
    value: usize,
    err: Error,
}

fn read_file(fd: i32, buf: []mut u8) -> ReadResult {
    // ...
}
```

Pemakaian:

```text
var r = read_file(fd, buf);
if r.err.code != 0 {
    return r.err.code;
}
```

## 10. Interop/ABI (ilustratif)

```text
extern "C" fn puts(s: *const u8) -> i32;

fn main() -> i32 {
    unsafe {
        syscall(1, 1, msg_ptr, msg_len, 0, 0, 0);
    }
    return 0;
}
```

Catatan:
- `extern "C"` dan `syscall` tergantung OQ-A4/A5.
- Bentuk syscall bisa intrinsic.

## 11. Grammar sketsa (tidak final)

```text
program      := item*
item         := fn_decl | struct_decl | enum_decl | const_decl | global_decl

fn_decl      := "fn" ident "(" params? ")" ret_type? block
params       := param ("," param)* ","?
param        := ident ":" type
ret_type     := "->" type

struct_decl  := "struct" ident "{" field_list? "}"
field_list   := field ("," field)* ","?
field        := ident ":" type

var_decl     := ("var" | "let") ident (":" type)? ("=" expr)? ";"
const_decl   := "const" ident (":" type)? "=" expr ";"

stmt         := var_decl | return_stmt | if_stmt | while_stmt | for_stmt
              | break_stmt | continue_stmt | assign_stmt | expr_stmt | block
block        := "{" stmt* "}"

expr         := assignment
assignment   := unary (("=" | "+=" | "-=" | "*=" | "/=") assignment)?
...
primary      := literal | ident | call | struct_lit | "(" expr ")" | unsafe_block
unsafe_block := "unsafe" block
```

Grammar ini sketsa untuk memandu diskusi; belum lengkap/presisi.

## 12. Migrasi dari sintaks lama (pemetaan awal)

| Lama (Core 0.7.0) | Baru (proposal) |
|---|---|
| `fungsi nama(...) -> T {}` | `fn nama(...) -> T {}` |
| `variabel x: i64 = 1` | `var x: i64 = 1;` |
| `tetap x = 1` | `let x = 1;` / `const ...` (tergantung konsep) |
| `kembali x` | `return x;` |
| `jika ... { } selainnya { }` | `if ... { } else { }` |
| `selama ... { }` | `while ... { }` |
| `untuk ... { }` | `for ... { }` atau `while` |
| `benar/salah/kosong` | `true/false/null` (atau setara) |
| `*u8` string | `*const u8` / `str` / `[]u8` sesuai konteks |

Pemetaan final harus dihasilkan mekanis oleh translator (RFC-005).

## 13. Dampak ke compiler 0.7.0

- Lexer: keyword/operator/token baru (`fn`, `let`, `mut`, `::`/`->`/`[]` bentuk baru, `unsafe`).
- Parser: grammar baru total.
- AST: bentuk node deklarasi/tipe baru.
- Error messages: seluruh diagnostik perlu disesuaikan.
- Bootstrap: parser baru tidak bisa diparse seed lama langsung; butuh RFC-005.

## 14. Kriteria penerimaan RFC-004

- Grammar formal lengkap (EBNF) tersedia.
- Semua konstruksi 0.8 punya bentuk sintaks.
- Konflik sintaks/precedence diselesaikan.
- Pemetaan migrasi mekanis dari sintaks lama didefinisikan.
- Parser handwritten feasible (tanpa generator berat).

## 15. Open Questions

- OQ-SY1 Komentar blok bersarang?
- OQ-SY2 `;` wajib?
- OQ-SY3 `let`/`var`/`const` final.
- OQ-SY4 Unit/void implisit.
- OQ-SY5 Sintaks array `[T;N]` vs `[N]T`.
- OQ-SY6 Sintaks slice.
- OQ-SY7 `for` range masuk 0.8?
- OQ-SY8 `unsafe fn` masuk 0.8?
- OQ-SY9 Keyword `mut` posisi (`*mut T`, `&mut x`, `[]mut T`).
- OQ-SY10 Literal string/bytes/cstr.

*Dokumen ini adalah proposal desain; status implementasi irisan 0.8.0 dicatat di [svara-core.md](../../native/svara-core.md).*
