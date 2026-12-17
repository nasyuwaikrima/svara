# RFC-002 — Value and Memory Model

| Bidang | Isi |
|---|---|
| RFC | 002 |
| Judul | Value and Memory Model |
| Status | **Proposal / Draft; sebagian kecil diadopsi pada irisan 0.8.0** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Revisi | Draf awal + addendum review (pointer/string-bytes/ABI/copy/const) |
| Bergantung pada | RFC-001 (Language Charter, proposal) |
| Mempengaruhi | RFC-003, RFC-004, RFC-005, RFC-006, RFC-007 |

> **Catatan implementasi 0.10.0:** dokumen ini tetap proposal desain. Yang sudah diimplementasikan baru irisan pointer mentah, `let`/`let mut`/`const`, penolakan tulis `*const`, `&mut`, `unsafe` terbatas (cast/panggilan `unsafe fn`), bounds check array, layout natural, pengetatan tipe dan diagnostik berposisi, driver multi-berkas (`svarac a.svr b.svr ... -o out`, tanpa impor/modul bahasa), sumber kompilator modular, dan seed rotasi 0.10.0 yang tercatat di [svara-core.md](../../native/svara-core.md); gating `unsafe` untuk deref/indeks/field pointer, slice/`str`, copy-by-value/sret, dan ABI proposal lain belum tersedia.

## 1. Ringkasan

RFC ini mengusulkan model nilai dan memori Svara 0.8 yang **manual, statically typed, dan explicit**:

- Nilai punya tipe dan layout yang dapat dijelaskan.
- Raw pointer ada sebagai primitive systems, dengan dereference `unsafe`.
- Safe-by-default berarti operasi memory-unsafe tidak boleh dilakukan tanpa batas `unsafe` yang eksplisit; **bukan** berarti compiler 0.8 membuktikan absence of dangling/lifetime bugs.
- Bytes, text UTF-8, dan C-string interop dipisah.
- ABI dibagi menjadi Svara internal ABI, C ABI, dan Syscall ABI.
- Tanpa GC, tanpa RC, tanpa ownership/borrow checker di 0.8.

## 2. Tujuan dan non-goal

### Tujuan
- Mendefinisikan nilai, objek, lokasi, alamat, lifetime, dan validity.
- Menetapkan aturan safe/unsafe yang bisa diaudit.
- Memberi model data dasar untuk `struct`, array, slice, bytes, string, pointer.
- Menjaga implementabilitas di compiler self-hosted monolitik (direct codegen AST→x86-64).

### Non-goal 0.8
- Ownership/borrow checker.
- GC/RC otomatis.
- Safety memori penuh otomatis.
- Generics, trait, closures, async, modules.
- Multi-target ABI.
- Katalog UB lengkap ala bahasa lain (tetap perlu daftar kontrak unsafe minimum).

## 3. Istilah normatif

| Istilah | Definisi kerja |
|---|---|
| **Nilai** | Isi bertipe yang dapat disimpan, disalin, dipassing, atau dikembalikan. |
| **Lokasi** | Tempat penyimpanan bertipe (local/global/field/elemen/alokasi). |
| **Objek** | Daerah memori yang menyimpan representasi nilai bertipe sesuai lifetime-nya. |
| **Valid** | Pointer/lokasi menunjuk objek hidup, selaras, terinisialisasi, dan dalam batas tipe. |
| **Safe operation** | Operasi yang tidak memerlukan kontrak unsafe manual untuk menjamin memory validity. |
| **Unsafe operation** | Operasi yang boleh dilakukan hanya dalam konteks `unsafe`; programmer bertanggung jawab atas kontraknya. |
| **Contract violation** | Pelanggaran kontrak unsafe; perilaku program dianggap salah oleh spec (mekanisme diagnosis runtime bisa trap, tapi bukan jaminan safety). |

Kata **MUST/SHOULD/MAY** dalam draf ini bersifat usulan normatif untuk spesifikasi final.

## 4. Model nilai

### 4.1 Kategori nilai (proposal)

| Kategori | Contoh | Semantik proposal |
|---|---|---|
| Scalar | integer fixed-width, `bool`, raw pointer | Copy-by-value (bitwise). |
| Aggregate | `[N]T`, `struct` | Copy-by-value menurut field/elemen (logis); implementasi boleh memcpy/register. |
| View/fat pointer | `[]u8`, `[]T`, `str` | Nilai kecil `{ptr, len}` yang memandang memori lain; tidak memiliki objek yang dipandang. |

Tidak ada nilai GC-managed, RC-managed, atau implicitly borrowed.

### 4.2 Copy/move (proposal)

- Assignment/passing/return default: **copy-by-value**.
- 0.8 tidak memiliki destructor, drop, atau ownership move khas Rust; tidak ada double-drop.
- Compiler MAY mengelide copy fisik bila perilaku teramati tidak berubah.

**OQ-V1:** Apakah aggregate besar tetap copy-by-value secara bahasa, dengan peringatan performa oleh tooling? (rekomendasi awal: ya.)

### 4.3 Equality/ordering (awal)

- Scalar equality: didefinisikan untuk tipe yang sama.
- Pointer equality: membandingkan alamat.
- Pointer ordering: **MAY** hanya didefinisikan dalam domain objek/array yang sama; lintas objek diperlakukan sebagai OQ.
- Aggregate equality: bukan otomatis di 0.8 kecuali diputuskan RFC-003.

**OQ-V2:** Apakah perbandingan ordering pointer lintas objek dilarang/unsafe/unspecified?

## 5. Binding, mutability, dan `const`

### 5.1 Pemisahan konsep

| Konsep | Makna | Status 0.8 |
|---|---|---|
| **Immutable binding** | Binding tidak bisa di-assign ulang setelah inisialisasi | Masuk proposal 0.8 |
| **Compile-time constant** | Nilai harus diketahui saat kompilasi | Diperlukan minimal untuk literal/array length; sistem penuh ditunda |

`const` **MUST NOT** dipakai untuk mencampur dua konsep ini tanpa definisi eksplisit.

### 5.2 Aturan binding (proposal)

- `var`-like binding: mutable, bisa di-assign ulang dengan tipe yang sama/kompatibel sesuai aturan konversi.
- immutable binding: tidak bisa di-assign ulang; inisialisasi bisa runtime (kecuali konteks yang mensyaratkan compile-time constant).
- Compile-time constant expression: subset ekspresi yang dievaluasi compiler (minimal integer/bool/byte literal dan ekspresi sederhana yang dibutuhkan `[N]T`).

```text
// Ilustratif (sintaks bukan final)
var x: i64 = 10
x = 11                 // OK

let y: i64 = runtime() // immutable binding (nama keyword final RFC-004)
y = 1                  // Error

const N: usize = 4     // compile-time constant (jika keyword/fitur dipilih)
var a: [N]u8 = ...
```

**OQ-B1:** Nama keyword final (`var/let/const`, atau kombinasi lain).
**OQ-B2:** Apakah immutable binding default (`let` default, `mut` eksplisit) atau bentuk lain?
**OQ-B3:** Cakupan minimal compile-time constant expression untuk 0.8.

## 6. Pointer model

### 6.1 Tipe pointer (proposal)

- `*mut T` — raw pointer mutable ke `T`.
- `*const T` — raw pointer read-only melalui pointer tersebut.
- Pointer adalah scalar, copy-by-value, dapat `null`, dapat dibandingkan.

Tidak ada reference aman/borrowed reference di 0.8.

**OQ-PTR1:** Sintaks final pointer (`*mut T`/`*const T` dipertahankan sebagai rekomendasi awal).

### 6.2 Address-of, escape, passing (menutup celah review)

Contoh masalah:

```text
// Ilustratif
fn get_pointer() -> *const i64 {
    var x: i64 = 10
    return &x
}
```

Aturan proposal:

1. **Address-of** (mengambil alamat lokasi) adalah operasi safe secara mekanis (tidak melakukan dereference). Hasilnya adalah raw pointer.
2. Raw pointer **MAY** disalin, disimpan di field/local/global, dipassing ke fungsi safe, dan dikembalikan dari fungsi safe.
3. Nilai pointer yang keluar dari scope objek yang ditunjuk dapat menjadi **dangling**. Compiler 0.8 **TIDAK** menjamin deteksi dangling otomatis.
4. **Dereference raw pointer** (`read/write` melalui `*mut T`/`*const T`) **MUST** `unsafe`.
5. Fungsi safe **MUST NOT** melakukan dereference raw pointer atau aksi memory-unsafe lain tanpa boundary `unsafe` yang eksplisit.
6. Pembuatan slice/view dari raw pointer + length **MUST** `unsafe`.

**Konsekuensi jujur:** dangling pointer bisa *ada* di safe code; penggunaan berbahayanya dibatasi ke `unsafe`. Ini bukan jaminan memory safety penuh.

**OQ-PTR2:** Apakah compiler SHOULD memberi warning best-effort untuk kasus dangling trivial?
**OQ-PTR3:** Apakah field pointer di struct public bisa dianggap “safe API” tanpa membatasi konstruksi?

### 6.3 Mutability dan konversi pointer

| Operasi | Kelas | Catatan |
|---|---:|---|
| `&x` dari immutable location menghasilkan `*const T` | Safe | ilustratif |
| `&mut x` dari mutable location menghasilkan `*mut T` | Safe | ilustratif |
| `*mut T` -> `*const T` | Safe | weakening |
| `*const T` -> `*mut T` | Unsafe | strengthening |
| Pointer <-> `usize`/`isize` | Unsafe | pointer-sized integer |
| Cast pointer tipe A ke B | Unsafe | kecuali pengecualian eksplisit yang disetujui spec |
| Pointer arithmetic | Unsafe | berbasis elemen (`sizeof(T)`) |
| Dereference read | Unsafe | |
| Dereference write via `*const T` | Ditolak tipe / unsafe | write butuh `*mut T` dan unsafe |
| Membuat slice dari raw pointer | Unsafe | |

**OQ-PTR4:** Sintaks address-of final (`&`, `&mut`, atau lain).
**OQ-PTR5:** Apakah arithmetic pointer hanya pada `*mut T`/`*const T` keduanya, atau dibatasi?

### 6.4 Null

- `null` adalah nilai pointer yang valid sebagai nilai.
- Null check adalah safe.
- Dereference null adalah contract violation (unsafe context tetap salah).
- Tidak ada `NonNull<T>` di 0.8.

**OQ-PTR6:** Representasi/sintaks `null` keyword.

## 7. Safe / Unsafe boundary

### 7.1 Prinsip

- Bahasa **safe by default**: operasi memory-unsafe MUST NOT dapat dilakukan di safe code.
- `unsafe` adalah boundary audit, bukan “disable all checks”.
- Compiler MAY tetap memeriksa aturan tipe dasar di dalam `unsafe`.

### 7.2 Operasi safe (proposal)

- Aritmetika/logika/perbandingan atas nilai bertipe valid.
- Assignment ke binding mutable yang valid.
- Akses field/elemen melalui nilai/objek yang valid dengan indexing safe.
- Pemanggilan fungsi safe.
- Address-of lokasi (mekanis).
- Copy/passing/return nilai.
- Cast numerik eksplisit yang didefinisikan spec.
- Konversi `*mut T` ke `*const T`.

### 7.3 Operasi unsafe (proposal minimum)

- Dereference raw pointer (read/write).
- Pointer arithmetic.
- Pointer-to-pointer cast yang tidak terbukti aman.
- Pointer-to-integer / integer-to-pointer cast.
- Membuat slice/`str` dari raw pointer + len tanpa validasi aman.
- Memanggil `unsafe fn` / intrinsic syscall / FFI.
- Membaca/menulis union-like raw representation (jika ada).
- Akses memory-mapped I/O/raw bytes sebagai tipe bertipe.
- Inline asm (jika nanti ada; non-goal 0.8).

### 7.4 Kontrak unsafe (programmer MUST menjamin)

- Pointer non-null saat dideref (kecuali spec menyatakan lain).
- Pointer menunjuk objek hidup.
- Alignment sesuai tipe.
- Nilai terinisialisasi.
- Akses dalam bounds.
- Tidak melanggar aturan mutability/aliasing yang ditetapkan spec.
- ABI/syscall call contract benar.

**OQ-U1:** Granularitas `unsafe` (`unsafe {}` / `unsafe fn` / keduanya).
**OQ-U2:** Apakah `unsafe fn` berarti seluruh body unsafe, atau hanya call-site butuh unsafe?
**OQ-U3:** Aliasing model 0.8: “no formal aliasing guarantee” vs aturan terbatas.

## 8. Array, slice, bytes, `str`, literal string

### 8.1 Array tetap `[N]T`

- `[N]T` adalah aggregate berisi `N` elemen `T` berurutan.
- `N` MUST adalah compile-time constant expression.
- Layout contiguous, alignment mengikuti `T`.
- Index `i` yang valid adalah `0 <= i < N`.

### 8.2 Slice/view

Proposal bentuk konseptual:
- `[]T` / bytes view / mutable view adalah fat pointer `{ ptr, len }`.
- `len` bertipe `usize`, jumlah elemen.
- View tidak memiliki memori.

```text
// Konseptual
[]u8  ~ { ptr: *const u8, len: usize }  // atau mutability-variant
str   ~ { ptr: *const u8, len: usize }  // invariant UTF-8
```

**OQ-SL1:** Sintaks mutability slice (`[]T`/`[]mut T`/lain).
**OQ-SL2:** Apakah slice bisa multi-dimensi atau hanya 1D di 0.8.

### 8.3 Tiga konsep data teks/bytes

| Tipe | Makna | UTF-8 | NUL | Penggunaan |
|---|---|---:|---:|---|
| `[]u8` | view bytes | tidak dijamin | tidak | binary data, buffer, I/O bytes |
| `str` | view teks | ya (invariant) | tidak | teks UTF-8 |
| `*const u8` / `*mut u8` | raw byte pointer | tidak | kontrak eksternal | C interop, NUL-terminated string, low-level |

Aturan:
- `[]u8` MUST NOT diperlakukan sebagai teks UTF-8 secara implisit.
- `str` MUST menjamin UTF-8 valid.
- Konversi `[]u8` -> `str` memerlukan validasi (safe, bisa gagal) atau asersi unsafe.
- `str` MAY expose `.ptr` dan `.len` secara read-only semantik (detail API RFC-007).

### 8.4 Literal string

Proposal:
- Literal string disimpan di data read-only dengan terminator `NUL` untuk interop.
- Panjang `str`/slice literal **tidak menghitung** NUL.
- Literal `"hello"`: bytes memori `h e l l o \0`, view `len == 5`.

```text
// Ilustratif
const msg: str = "hello"      // len 5
// msg.ptr menunjuk data NUL-terminated; NUL bukan bagian dari str
```

**OQ-SL3:** Tipe default literal: `str` (jika UTF-8 valid) dengan coercion terbatas ke `[]u8` / `*const u8` interop.
**OQ-SL4:** Apakah literal dengan escape byte non-UTF-8 ditolak sebagai `str`?
**OQ-SL5:** Apakah ada literal bytes terpisah (`b"..."`) di 0.8? (tunda kecuali dibutuhkan.)

### 8.5 Bounds checking

- Indexing safe pada `[N]T`, `[]T`, dan akses byte yang diizinkan pada `str` MUST bounds-checked.
- Out-of-bounds pada jalur safe MUST menghasilkan trap/panic/abort yang terdefinisi (mekanisme final RFC-003/006).
- Unchecked indexing MAY ada hanya melalui API `unsafe` eksplisit.

**OQ-SL6:** Mekanisme kegagalan bounds: abort proses (sederhana) vs panic non-recoverable.

## 9. Struct dan layout

### 9.1 Struct

- Struct adalah aggregate dengan field bernama dan bertipe statis.
- Field access pada nilai valid adalah safe.
- Akses field melalui raw pointer adalah unsafe.

### 9.2 Layout (proposal)

- Default: **sequential, natural alignment** (field disusun sesuai deklarasi, padding disisipkan untuk alignment).
- Layout default MUST deterministik untuk target+compiler version yang sama.
- `packed`/repr khusus ditunda dari 0.8.

**OQ-L1:** Apakah layout default dinormatifkan penuh (C-like ABI-relevant) atau “deterministic but compiler-defined except repr(C)”?
**OQ-L2:** Dukungan `repr(C)`/FFI layout di 0.8? (tergantung OQ-A4.)

## 10. Inisialisasi dan validity

- Nilai yang dibaca MUST terinisialisasi.
- Compiler MUST menolak penggunaan lokal yang jelas belum diinisialisasi (analisis linear sederhana; konservatif).
- Memori alokasi mentah dianggap uninitialized.
- Membaca uninitialized memory, memanfaatkan padding bytes sebagai nilai bertipe, atau type-punning invalid adalah contract violation (unsafe domain).

**OQ-I1:** Cakupan pasti-assign analysis (linear CFG sederhana vs lebih kuat).
**OQ-I2:** Apakah field-by-field initialization bertahap diizinkan untuk struct?

## 11. Alokasi dan lifetime

### 11.1 Lifetime

- Static/global/literal: lifetime program (sesuai aturan mutability/data section).
- Stack/local: lexical scope runtime; compiler 0.8 tidak membuktikan escape safety.
- Heap/arena: manual, ditentukan allocator.

Tidak ada borrow checker; dangling/use-after-free/double-free/leak adalah bug manual.

### 11.2 Alokasi awal 0.8 (proposal)

| Mekanisme | Status | Catatan |
|---|---|---|
| Stack | Masuk | default local |
| Static storage | Masuk | literal/global; mutability dibatasi |
| Arena/bump allocator | Masuk proposal | cocok untuk compiler/self-hosted, sederhana |
| General `alloc/free` | OQ | butuh kontrak API/align/size/ownership manual |

**OQ-M1:** Apakah 0.8 menyediakan `alloc/free` umum atau arena-only.
**OQ-M2:** Apakah `defer` masuk 0.8 untuk cleanup ergonomis? (syntax RFC-004.)
**OQ-M3:** Kebijakan global mutable (diizinkan/unsafe access/dibatasi).

## 12. ABI

### 12.1 Pemisahan ABI

ABI MUST dipisah secara konsep:

| ABI | Cakupan | Aturan |
|---|---|---|
| **Svara internal ABI** | Call antar fungsi Svara | Ditentukan spec Svara; stabil per target+versi bahasa; boleh kebetulan mirip C ABI tapi tidak dijanjikan identik |
| **C ABI** | Interop simbol/fungsi C | System V AMD64 pada anchor Linux x86-64 |
| **Syscall ABI** | Pemanggilan kernel Linux x86-64 | Linux syscall convention (`rax` nomor, `rdi,rsi,rdx,r10,r8,r9` arg, `rax` ret, `rcx/r11` clobbered) |

### 12.2 Svara internal ABI (proposal awal Linux x86-64)

- Scalar (integer/pointer/bool) dipassing via register integer lalu stack, mengikuti kelas sederhana yang terdokumentasi.
- Return scalar via `rax` (dan register tambahan bila tipe lebar ditetapkan).
- `str`/`[]T` adalah fat value `{ptr,len}` (2 scalar pointer-sized).
- Struct/array passing: harus dinormatifkan (register/hidden pointer/stack). **OQ-A1.**
- Stack alignment 16-byte sebelum call MUST dipertahankan.

### 12.3 C ABI

- Hanya fungsi bertanda extern C (sintaks ilustratif) yang memakai C ABI.
- Parameter/return MUST bertipe C-compatible.
- `str`/`[]T` bukan tipe C ABI; gunakan `*const u8` + `usize`/`size_t`-equivalent eksplisit.
- `extern "C"` support 0.8 adalah OQ.

**OQ-A4:** Apakah `extern "C"` masuk 0.8 atau tunda (syscall-only interop).

### 12.4 Syscall ABI

- Syscall adalah boundary `unsafe`.
- Intrinsic/compiler builtin vs core library wrapper: OQ, tapi boundary tetap unsafe.

**OQ-A5:** Syscall exposed sebagai intrinsic atau fungsi unsafe core.

## 13. Copy-by-value: semantik, implementasi, ABI

| Aspek | Definisi proposal |
|---|---|
| **Semantik bahasa** | Assignment/passing/return memindahkan nilai ekuivalen secara tipe. Tidak ada alias tersembunyi akibat “copy” semantik. |
| **Implementasi compiler** | MAY menggunakan register, stack slot, atau copy memori internal. Optimasi legal hanya jika observably equivalent. |
| **ABI** | MUST mendefinisikan mekanisme passing/return per kelas tipe. ABI bukan kebebasan backend yang diam-diam mengubah semantik. |

## 14. Batasan untuk RFC-003 (Error Representation)

RFC-002 tidak memilih error model final, tetapi menetapkan batasan:

- 0.8 MUST NOT bergantung pada `Result<T,E>` generik.
- Error representation harus konkret dan representable tanpa generics.
- Layout/ABI error value harus deterministik.
- Kandidat yang wajib dibandingkan di RFC-003:
  1. integer error code tetap (`u32`/`i32`/`usize`, dipilih);
  2. struct error konkret (`code` + metadata terbatas);
  3. tagged union konkret terbatas (jika enum konkret diterima).

Kriteria pilihan: sederhana untuk bootstrap, ABI jelas, mudah dipetakan dari syscall errno, tidak memaksa generics.

**OQ-E1:** Apakah enum konkret terbatas masuk 0.8 (O1.8 terkait).

## 15. Dampak ke compiler 0.7.0 dan bootstrap

| Area | Dampak |
|---|---|
| Representasi tipe | Tambah `*mut/*const`, `[]T`, `str`, `usize/isize`, metadata layout |
| Parser/AST | Tipe pointer/slice baru; `unsafe`; bentuk deklarasi baru (RFC-004) |
| Type checker | Mutability, safe/unsafe gating, cast rules, init sederhana, pointer conversions |
| Codegen | Fat pointer `{ptr,len}`, bounds checks, string literal data+NUL, pointer arithmetic elemen, ABI passing |
| Alat | `alat/jalankan.svr` ikut migrasi sintaks/semantik |
| Tes | Migrasi semua `tests/native/*.svr`; tambah tes negatif unsafe/cast/OOB/null/dangling-use-via-unsafe |
| Bootstrap | Tidak bisa lompat langsung: butuh RFC-005 (translator/bridge, verifikasi, rotasi seed) |
| Determinisme | Layout/ABI/data literal harus deterministik; tidak ada path/alamat runtime bocor |

## 16. Kriteria penerimaan RFC-002

RFC-002 dianggap siap menjadi dasar RFC-003/004 bila:

- [ ] Aturan pointer escape/deref/slice-from-raw disetujui.
- [ ] Model `[]u8` / `str` / `*const u8` interop disetujui.
- [ ] Pemisahan Svara internal ABI / C ABI / Syscall ABI disetujui.
- [ ] `const` (immutable binding) dipisah dari compile-time constant.
- [ ] Copy-by-value (semantik/implementasi/ABI) disetujui.
- [ ] Bounds checking safe wajib disetujui.
- [ ] Daftar OQ prioritas diberi keputusan/owner.
- [ ] Ada peta migrasi dampak ke compiler/tes/alat/bootstrap.

## 17. Daftar Open Questions (prioritas)

### Prioritas A — blokir RFC-003
- OQ-A1: Layout/passing aggregate & fat pointer di Svara internal ABI.
- OQ-SL1: Mutability slice (`[]T`/`[]mut T`/lain).
- OQ-SL3: Tipe default literal string (`str` + coercion apa).
- OQ-E1/O1.8: Enum konkret terbatas masuk 0.8?

### Prioritas B — blokir RFC-004
- OQ-U1: Granularitas `unsafe`.
- OQ-PTR4: Sintaks address-of.
- OQ-B2: Mutability default.
- OQ-M2: `defer`.

### Prioritas C — bisa ditunda dengan default konservatif
- OQ-PTR2: Warning dangling best-effort.
- OQ-V2: Ordering pointer lintas objek.
- OQ-L1/L2: Normativitas layout penuh / `repr(C)`.
- OQ-M1: `alloc/free` umum vs arena-only.
- OQ-A4/A5: `extern "C"` / syscall intrinsic vs wrapper.
- OQ-SL6: Abort vs panic non-recoverable.
- OQ-I1/I2: Kekuatan analisis inisialisasi / field-by-field init.
- OQ-M3: Global mutable policy.

## 18. Alternatif ditolak/ditunda

| Alternatif | Status | Alasan |
|---|---|---|
| Ownership/borrow checker 0.8 | Ditunda | Kompleksitas tinggi; bukan jalur bootstrap termurah |
| GC/RC default | Ditolak | Bertentangan transparansi/kontrol |
| Raw pointer dereference safe | Ditolak | Memaksa janji safety yang tidak dibuktikan |
| Satu tipe `*u8` untuk semua string/bytes | Ditolak | Mengaburkan bytes vs UTF-8 vs C interop |
| ABI internal = C ABI secara implisit | Ditolak | Mengunci evolusi bahasa dan menyembunyikan aturan aggregate |
| `const` sebagai satu konsep campuran | Ditolak | Membuat compile-time semantics ambigu |
| `packed` di 0.8 | Ditunda | Menambah risiko unsafe/layout |
| Bounds check opsional default | Ditolak | Tidak sesuai safe-by-default |
| `Result<T,E>` generik 0.8 | Ditunda | Butuh generics/layout/ABI matang |

## 19. Langkah berikutnya

1. Kunci Prioritas A (pointer/string/slice/ABI/enum-yes-no) sebagai keputusan review.
2. Tulis **RFC-003 (Type System & Error Representation konkret)** di atas batasan RFC-002.
3. Tulis **RFC-004 (Syntax & Grammar)** setelah semantik A/B stabil.
4. Tulis **RFC-005 (Bootstrap & Migration)** sebelum implementasi apa pun.

*Dokumen ini adalah proposal desain; status implementasi irisan 0.8.0 dicatat di [svara-core.md](../../native/svara-core.md).*
