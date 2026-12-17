# RFC-001 — Language Charter

| Bidang | Isi |
|---|---|
| RFC | 001 |
| Judul | Language Charter |
| Status | **Proposal / Draft; sebagian prinsip diadopsi pada irisan 0.8.0** |
| Penulis | Tim desain Svara (draf AI-assisted untuk review) |
| Tanggal draf | 2026-12-16 |
| Bergantung pada | Baseline 4 rekomendasi awal (disetujui sebagai dasar diskusi) |
| Mempengaruhi | RFC-002, RFC-003, RFC-004, RFC-005, RFC-006, RFC-007 |

> **Catatan implementasi 0.10.0:** dokumen ini tetap proposal desain. Irisan 0.8.0/0.9.0/0.10.0 yang sudah diimplementasikan (sintaks inti, pointer mentah, mutability binding, enum C-like, cast/`unsafe` terbatas, pengetatan tipe dan diagnostik berposisi, driver multi-berkas, sumber kompilator modular, seed rotasi 0.10.0) dicatat di [svara-core.md](../../native/svara-core.md); poin lain belum final dan belum tersedia (lihat [roadmap-1.0.md](../roadmap-1.0.md)).

## 1. Ringkasan

RFC ini menetapkan identitas Svara sebagai **systems programming language** ber-sintaks internasional, statically typed, native-compiled, dengan kontrol memori/ABI yang eksplisit. RFC ini tidak memilih detail sintaks atau layout final; ia menetapkan batas keputusan untuk RFC berikutnya.

## 2. Konteks (anchor realitas)

Kondisi Svara HEAD (0.7.0, terverifikasi):
- Kompilator self-hosted: `compiler_native/utama.svr` + `compiler_native/modul/*.svr` (modular sejak 0.10.0, direct AST→x86-64, tanpa IR).
- Seed beku: `seed/svarac`; fixpoint `sha256(gen2)==sha256(gen3)`.
- Target: Linux x86-64, ELF64 statis, tanpa libc/runtime.
- Bootstrap/uji via `alat/jalankan.svr` (program Svara).
- Tanpa Rust/Cargo/assembler/linker di jalur build.

Implikasi: setiap keputusan desain harus lulus kendala bootstrap, determinisme, dan implementabilitas di compiler self-hosted kecil.

## 3. Baseline yang disepakati (proposal dasar)

| # | Keputusan awal | Status | Catatan pengikat |
|---|---|---|---|
| 1 | 0.8 = redesain bahasa + fondasi semantik, bukan semua fitur | Proposal | Harus ada cut-list masuk/tunda/non-goal |
| 2 | Memory model awal = manual + batas `unsafe` eksplisit | Proposal | Manual tidak boleh berarti “semua unsafe by default” |
| 3 | Error model awal = representasi konkret; `Result<T,E>` generik menyusul | Proposal | Bentuk konkret harus dipilih agar API/ABI tidak ad-hoc |
| 4 | Bootstrap = translator/bridge mekanis yang dapat diverifikasi; dual-parser hanya opsi pembanding | Proposal | Jalur end-to-end + bukti fixpoint wajib dirancang |

## 4. Keputusan proposal

### D1.1 — Identitas bahasa

Svara diposisikan sebagai systems programming language statically typed, native-compiled, dengan kontrol memori/ABI yang eksplisit.

Target pengguna utama:
- programmer systems/infrastructure/tooling;
- kontributor compiler/runtime;
- pengguna yang butuh biner native kecil/prediktabel di Linux.

Target non-utama (bukan prioritas 0.8): scripting dinamis, web-app framework-first, bahasa bergantung GC sebagai ergonomi utama.

**Open Question O1.1:** Apakah Svara 1.0 menargetkan “general-purpose systems language” atau “focused systems language” (CLI/OS/tooling/compiler/infrastructure) dengan non-goal lebih ketat?

### D1.2 — Prinsip desain (normatif)

Urutan prioritas saat konflik:

1. **Correctness & predictability** — semantik statis, tanpa konversi/efek tersembunyi.
2. **Bootstrap/self-hosting viability** — fitur harus bisa diimplementasikan dalam compiler Svara yang self-hosted.
3. **Determinism & auditability** — build/fixpoint dapat diverifikasi.
4. **Memory/control transparency** — biaya/layout/alokasi dapat dipahami.
5. **Ergonomics** — hanya setelah 1–4 tidak dilanggar.
6. **Feature breadth** — bukan target 0.8.

Aturan konflik: jika ergonomi bertentangan dengan prediktabilitas/bootstrap, ergonomi kalah.

**Open Question O1.2:** Apakah “zero-cost abstraction” dijadikan prinsip normatif formal (dengan definisi operasional) atau prinsip panduan?

### D1.3 — Platform anchor

| Item | Keputusan proposal |
|---|---|
| Anchor 0.8 | Linux x86-64, System V AMD64 ABI, ELF64, static executable |
| Toolchain/runtime output | Tanpa ketergantungan libc untuk output yang dihasilkan (sesuai kemampuan saat ini) |
| Host build | Lingkungan yang dapat menjalankan seed ELF64 Linux x86-64 |
| Target lain | Riset/eksperimen saja, bukan janji 0.8 |

Implikasi: semua contoh semantik/layout/ABI di RFC 0.8 harus memiliki definisi Linux x86-64; target lain butuh RFC terpisah.

**Open Question O1.3:** Apakah 0.8 harus sekaligus mendefinisikan abstraction layer syscall/OS agar porting ARM64 nanti tidak membongkar stdlib, meskipun backend ARM64 belum ada?

### D1.4 — Kebijakan versi & breaking change

Pemisahan versi:
- **Versi bahasa**: `Svara Language 0.8` (spesifikasi).
- **Versi compiler**: `svarac 0.8.x` (implementasi).

Kebijakan 0.x:
- Breaking change **boleh**, hanya melalui RFC yang diterima.
- Setiap breaking change wajib punya: spesifikasi, migration guide, tes lama/baru (atau tes migrasi), bukti bootstrap/fixpoint, dan catatan dampak seed.
- Tidak ada breaking change “diam-diam” di patch release compiler.

Pra-syarat menuju 1.0 (gate, bukan janji jadwal):
- grammar stabil terdokumentasi;
- model memori/tipe stabil;
- bootstrap deterministik terdokumentasi;
- core library minimum stabil;
- suite konformansi;
- kebijakan kompatibilitas pasca-1.0 tertulis.

**Open Question O1.4:** Skema nomor versi compiler saat fase bridge (mis. 0.8.0-bridge?) dan kapan angka “bahasa 0.8” resmi dipakai.

### D1.5 — Kebijakan `unsafe`

Proposal batas:
- **Safe by default**: kode normal tidak boleh melakukan operasi yang definisinya mengizinkan memory corruption tanpa penanda `unsafe`.
- **`unsafe` adalah kemampuan terbatas dan eksplisit**, bukan mode “matikan semua aturan”.
- Operasi kandidat unsafe (daftar awal, dirinci RFC-002/003): dereference raw pointer, pointer arithmetic, cast pointer/integer yang tidak terbukti aman, akses representasi raw/union, pemanggilan syscall/FFI/ABI raw, pembuatan view dari raw pointer+len.
- Operasi aman tetap bisa salah logika, tetapi tidak boleh melanggar kontrak memori safe yang didefinisikan bahasa.

**Open Question O1.5:** Granularitas unsafe: `unsafe { ... }` block, `unsafe fn`, `unsafe` per operasi, atau kombinasi?
**Open Question O1.6:** Apakah `syscall` langsung exposed sebagai intrinsic unsafe di 0.8, atau dibungkus API core library?

### D1.6 — Kebijakan bootstrap & seed

Invarian yang tidak boleh hilang:
- Self-hosting: compiler Svara membangun dirinya.
- Determinism: `sha256(gen2)==sha256(gen3)` untuk source yang sama.
- Seed dapat diverifikasi (hash tercatat, prosedur rotasi terdokumentasi).
- Build utama tidak bergantung toolchain bahasa lain.

Kebijakan perubahan sintaks/bahasa:
- Seed lama **tidak** diasumsikan memahami sintaks baru.
- Migrasi bootstrap harus memakai artefak transisi mekanis yang dapat diverifikasi (default proposal: translator/bridge; dual-parser hanya pembanding).
- Setiap rotasi seed adalah peristiwa terkontrol: commit teridentifikasi, hash diperbarui, alasan (perubahan emisi/format/bootstrap) dicatat.

**Open Question O1.7:** Bentuk artefak transisi default: source-to-source translator, compiler bridge biner, atau compiler yang membaca subset lama+baru sementara? (diputuskan di RFC-005.)

## 5. Cakupan 0.8 (cut-list proposal)

### Masuk 0.8 (target desain)

| Area | Cakupan proposal |
|---|---|
| Sintaks | Sintaks internasional baru (keyword Inggris, grammar formal), menggantikan sintaks lama |
| Semantik nilai | Model nilai copy/aggregate, mutability binding, aturan assignment |
| Tipe fundamental | Integer fixed-width bertanda/tak-bertanda, `bool`, `u8`, pointer, array tetap, struct, `usize/isize` (atau keputusan eksplisit) |
| String/bytes | Model bytes/string yang jelas (byte view + UTF-8 `str` + raw pointer interop) |
| Memori | Manual memory, raw pointer, aturan `unsafe`, layout/alignment dasar |
| Error konkret | Representasi error konkret (kode/struct/tagged union konkret; dipilih RFC-003) |
| Control flow | `if/while/for`, `return`, `break/continue` (bentuk final RFC-004) |
| Fungsi | Signature eksplisit, ABI internal terdokumentasi (Linux x86-64) |
| Bootstrap | RFC-005 + prosedur migrasi seed/source/tests/docs |
| Tooling minimum | `svarac` compile/check dasar + jalur build deterministik |
| Docs/spec | Grammar + spec semantik inti + migration guide |

### Tunda (pasca-0.8, butuh RFC sendiri)

| Area | Alasan tunda |
|---|---|
| Generics penuh | Kompleksitas type checker/codegen/monomorphization tinggi |
| `Result<T,E>` generik | Bergantung representasi generik/enum/ABI |
| Ownership/borrowing | Kompleksitas compiler dan spesifikasi besar |
| Traits/interfaces | Butuh desain dispatch/generics |
| Modules/packages | Butuh desain namespace, build graph, determinisme |
| Concurrency/async | Butuh runtime/ABI/memory model lanjutan |
| Multi-target backend | Anchor 0.8 tetap Linux x86-64 |
| IR/optimizer pipeline besar | Compiler sekarang direct codegen |
| Formatter/LSP/package manager penuh | Tooling lanjutan setelah bahasa stabil |
| Floating point | Butuh keputusan ABI/semantik numerik; bukan blocker compiler systems awal |

### Non-goal (bukan arah 0.8)

- Kompatibilitas source dengan sintaks Svara lama.
- Kompatibilitas dengan perilaku interpreter dinamis 0.6.0.
- GC/RC sebagai model memori utama.
- Semantik dinamis/tipe runtime bertag.
- Menyamai semua fitur Rust/Zig/C sekaligus.

**Open Question O1.8:** Apakah `enum` (tagged union) konkret masuk 0.8 atau tunda?
**Open Question O1.9:** Apakah `usize/isize` wajib 0.8 atau cukup `u64/i64` di anchor Linux x86-64?
**Open Question O1.10:** Apakah floating point (`f32/f64`) benar-benar tunda 0.8?

## 6. Dampak ke kondisi compiler 0.7.0

| Komponen saat ini | Dampak |
|---|---|
| `compiler_native/` (`utama.svr` + `modul/*.svr`) | Migrasi sintaks/semantik besar; tetap harus bisa dibangun lewat jalur bootstrap transisi (sumber modular sejak 0.10.0) |
| Lexer/parser | Diganti total sesuai grammar baru; token/kata kunci lama tidak dipertahankan |
| Type checker/inferensi | Diperluas untuk model tipe/memori baru, bertahap sesuai cut-list |
| Codegen x86-64 langsung | Dipertahankan sebagai strategi awal; perubahan harus menjaga determinisme output |
| Emitter ELF | Dipertahankan |
| `seed/svarac` | Tidak diubah sampai ada prosedur RFC-005 + bukti fixpoint |
| `alat/jalankan.svr` | Ikut dimigrasikan (source Svara) dan tetap memverifikasi hash/fixpoint |
| `tests/native/*.svr` | Dimigrasikan ke sintaks/semantik baru; kasus negatif/positif dipetakan ulang |
| README/docs/examples | Dipisahkan antara arsip lama dan spesifikasi 0.8; contoh lama tidak boleh dipresentasikan sebagai HEAD baru |

## 7. Kriteria penerimaan RFC-001

RFC-001 dianggap siap diadopsi sebagai proposal dasar bila:
- Semua istilah normatif (`safe`, `unsafe`, `anchor platform`, `breaking change`, `bootstrap fixpoint`) punya definisi kerja.
- Cut-list 0.8/tunda/non-goal eksplisit.
- Ada peta dependensi RFC-002 s.d. RFC-007.
- Ada kebijakan migrasi seed/source/docs/CLI yang tidak melanggar invarian determinisme.
- Open Question kritis diberi pemilik keputusan.

## 8. Alternatif yang ditolak (sementara)

| Alternatif | Alasan ditolak sementara |
|---|---|
| Pertahankan sintaks Indonesia + tambah fitur systems | Tidak sesuai target internasional; membebani dua arah desain |
| Langsung desain “bahasa ideal” penuh (generics/ownership/modules/async) | Tidak lolos kendala bootstrap/kompleksitas compiler monolitik |
| Ganti compiler jadi implementasi Rust/LLVM baru | Menghilangkan keunggulan self-hosted/deterministik yang sudah terbukti |
| Pecah compiler jadi multi-file dulu sebelum redesain bahasa | Diinginkan jangka panjang, tapi bukan prasyarat D1; butuh kemampuan modul/import compiler |

## 9. Open Questions (indeks)

- O1.1 Posisi 1.0: general-purpose vs focused systems.
- O1.2 “Zero-cost abstraction” normatif atau panduan.
- O1.3 Abstraksi OS/syscall sejak 0.8?
- O1.4 Skema versi bridge/compiler/bahasa.
- O1.5 Granularitas `unsafe`.
- O1.6 `syscall` sebagai intrinsic unsafe vs API.
- O1.7 Bentuk artefak transisi bootstrap.
- O1.8 Enum konkret masuk 0.8?
- O1.9 `usize/isize` wajib 0.8?
- O1.10 Float tunda 0.8?
