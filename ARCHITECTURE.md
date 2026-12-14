# Arsitektur Svara

Dokumen ini menjelaskan pembagian lapisan internal Svara. Tujuannya bukan
membuat kode sulit dibaca, melainkan menempatkan kompleksitas di tempat yang
tepat: pengguna bahasa melihat sintaks dan CLI yang sederhana, sementara
kontributor melihat batas modul yang tegas.

## Prinsip

1. **Front-end tidak tahu runtime.** Lexer, parser, AST, dan token tidak boleh
   mengimpor evaluator atau pustaka bawaan.
2. **Runtime tidak tahu CLI.** Evaluator tidak membaca argumen proses atau
   mencetak bantuan. Semua I/O masuk lewat modul bawaan.
3. **Satu lapisan, satu tanggung jawab.** Setiap modul punya alasan yang jelas
   untuk berubah.
4. **API publik kecil, implementasi dalam.** Pemakai library cukup memakai
   `Mesin`; kontributor tetap bisa masuk ke lapisan mana pun bila perlu.

## Peta Lapisan

```text
main.rs
  └── cli
        └── mesin
              ├── bahasa
              │     ├── token
              │     ├── lexer
              │     ├── ast
              │     └── parser
              └── runtime
                    ├── nilai
                    ├── fungsi
                    ├── lingkungan
                    ├── evaluator
                    └── bawaan
                          ├── inti
                          ├── koleksi
                          ├── teks
                          ├── matematika
                          ├── json
                          ├── kode
                          ├── sistem
                          ├── berkas
                          ├── http
                          ├── io
                          └── util
```

## Backend Natif (F2)

Sejak 0.5.0 tersedia pipeline natif terpisah dari evaluator. F2 menutup
kebutuhan Svara Core untuk pointer, struct, array tetap, arena, syscall, dan
emitter ELF internal:

```text
sumber .svr
   │
   ▼
Lexer ──► Parser ──► Vec<Pernyataan>
                          │
                          ▼
                  natif::inferensi  (tipe & tanda tangan)
                          │
                          ▼
                    natif::codegen  (Svara Core)
                          │
                          ▼
                    assembly x86-64
                          │
                          ▼
              natif::perakit ──► ELF64 statis
```

F2 belum memakai IR terpisah: AST Core langsung diterjemahkan ke assembly, dan
pemeriksaan tipe dilakukan oleh inferensi serta codegen secara inline. IR masih
menjadi target opsional di jalur Rust; emitter ELF internal sudah menjadi
perakit resmi sehingga `as`/`ld` tidak dibutuhkan.

Interpreter tetap jalur skrip dinamis. Svara Core adalah subset statis yang
lebih kecil; backend F2 sudah menyediakan pointer, array tetap, struct, arena
umum, serta syscall berkas dan `mmap` yang dibutuhkan untuk memulai F3.
Spesifikasi dan gerbang penerimaannya ada di
[`docs/native/`](docs/native/README.md).

Aturan penting: `natif` hanya bergantung pada `bahasa::ast`, `diagnostik`, dan
`mesin` (untuk parsing), bukan pada `runtime::nilai`, `runtime::evaluator`,
atau `Rc<RefCell<...>>`. Sebaliknya, evaluator tidak boleh bergantung pada code
generator.

## Tanggung Jawab Modul

| Modul | Tanggung jawab |
|-------|----------------|
| `cli` | Parsing argumen, mode berkas/stdin/REPL, `eval`, `check`, `run`, `native`, `init`, `uji`, `install`, dan diagnostik |
| `mesin` | Fasad pipeline: tokenisasi, parsing, eksekusi, state persisten, argumen program, mode uji |
| `bahasa::token` | Enum token dan posisi baris/kolom |
| `bahasa::lexer` | Sumber teks menjadi token |
| `bahasa::ast` | Bentuk pohon sintaks |
| `bahasa::parser` | Token menjadi AST dengan recursive descent |
| `runtime::nilai` | Representasi nilai, indeks, koleksi, fungsi, dan representasi teks |
| `runtime::fungsi` | Definisi fungsi, parameter (termasuk nilai bawaan), blok, dan lingkungan tangkapan closure |
| `runtime::lingkungan` | Tumpukan scope berbasis `Rc`, deklarasi, pencarian, mutasi |
| `runtime::evaluator` | Eksekusi AST, kontrol alur, pemanggilan fungsi, impor, fungsi tingkat tinggi, mode uji |
| `runtime::bawaan` | Registri fungsi bawaan dan modul `svara:*` |
| `natif` | Kompilasi Svara Core ke assembly x86-64, perakitan internal, dan ELF64 statis tanpa `as`/`ld` |
| `diagnostik` | Galat berposisi, galat kompilasi, dan format cuplikan sumber |

## Alur Data

```text
sumber .svr
   │
   ▼
Lexer ──► Vec<Token> ──► Parser ──► Vec<Pernyataan>
                                        │
                                        ▼
                                   Evaluator
                                   │       │
                                   ▼       ▼
                              Lingkungan  Bawaan
```

`Mesin` memegang satu `Evaluator`, sehingga pemanggilan `jalankan` berikutnya
masih melihat variabel dan fungsi dari pemanggilan sebelumnya. Ini yang dipakai
oleh REPL.

## Invariant Penting

- Scope global tidak pernah dibuang; `Lingkungan::buang_scope` menjaga invariant
  ini.
- Setiap scope dibungkus `Rc<RefCell<...>>`. Salinan `Lingkungan` berbagi scope,
  sehingga closure menangkap variabel secara leksikal dan melihat mutasinya.
- Pemanggilan fungsi menyimpan lingkungan pemanggil, memasang lingkungan
  tangkapan fungsi plus scope parameter, lalu memulihkan lingkungan pemanggil
  bahkan ketika terjadi galat.
- Konstanta hanya bisa diperiksa saat mutasi, sehingga `Lingkungan::ubah`
  adalah satu-satunya pintu perubahan nilai.
- `panggil_bawaan` mengembalikan `Ok(None)` untuk nama yang tidak dikenal;
  evaluator lalu mencoba modul dan fungsi pengguna.
- Fungsi tingkat tinggi yang butuh memanggil kembali nilai Svara ditangani di
  `Evaluator::panggil_khusus` sebelum registri bawaan, karena hanya evaluator
  yang bisa mengeksekusi `Nilai::Fungsi`.
- Argumen baris perintah disimpan di evaluator dan hanya dibaca lewat builtin
  `argumen()`; runtime tidak pernah menyentuh `std::env::args` secara langsung.
- Parser mengizinkan baris baru di dalam `[...]`, `{...}`, dan daftar argumen
  `(...)`, termasuk trailing comma, tanpa mengubah aturan akhir pernyataan.
- Modul `svara:*` diaktifkan lewat `modul_aktif`; impor berkas pengguna dicatat
  di `berkas_dimuat` agar tidak dieksekusi dua kali.
- Blok `uji` dilewati pada eksekusi normal dan hanya dijalankan oleh
  `Evaluator::jalankan_uji`. Kegagalan satu uji dicatat tanpa menghentikan uji
  berikutnya.
- Koleksi bersiklus dibatasi saat representasi dan penyalinan untuk mencegah
  rekursi tak terbatas.
- Backend natif hanya menerima AST dari `bahasa::ast`; ia tidak boleh menyentuh
  `runtime::nilai` atau `runtime::evaluator`.
- Setiap fungsi natif menjaga `%rsp` selaras 16 byte sebelum `call` dan
  menyimpan nilai sementara di stack, bukan di register kalang.
- Biner natif F2 memakai syscall Linux langsung untuk `write`, `exit`, `read`,
  `open`, `close`, dan `mmap`; tidak ada libc, alokator, atau runtime bersama
  yang ditautkan.
- Teks, daftar, struct, array, dan hasil `alok` dialokasikan dari arena bump
  1 MiB di `.bss`. Arena tidak memiliki `bebas`, sehingga konsumsi memori
  bertambah monoton selama proses.
- Emitter ELF internal menulis header dan segmen tanpa timestamp, path
  sementara, simbol, atau build ID. Dengan begitu biner tetap deterministik dan
  tidak membutuhkan `as`, `ld`, atau tabel simbol.
- Konstruksi di luar subset Core/F2 harus ditolak dengan `Galat::kompilasi`,
  bukan diterjemahkan diam-diam dengan semantik berbeda.
- Pembagian atau modulo dengan nol menghentikan biner hasil dengan pesan galat
  dan kode keluar `1`.

## Fungsi dan Closure

Deklarasi `fungsi` tidak lagi hanya mendaftarkan nama di tabel global. Evaluator
membuat `Nilai::Fungsi` yang menyimpan parameter, blok, dan salinan
`Lingkungan` saat deklarasi. Karena scope memakai `Rc`, salinan itu berbagi isi
dengan lingkungan asal.

Saat fungsi dipanggil:

1. Lingkungan pemanggil disimpan sementara.
2. Lingkungan tangkapan fungsi dipasang, lalu scope parameter didorong.
3. Blok fungsi dieksekusi.
4. Lingkungan pemanggil dipulihkan, termasuk bila eksekusi menghasilkan galat.

Fungsi anonim memakai jalur yang sama dengan `nama: None`. Pemanggilan seperti
`f(1)` mencari `Nilai::Fungsi` pada variabel lebih dulu, baru mencoba fungsi
khusus (`panggil`, `peta`, `saring`, `lipat`), pustaka bawaan, dan modul.

## Mode Uji

`Pernyataan::Uji` adalah node AST tersendiri. `Evaluator::jalankan_uji`
menjalankan pernyataan persiapan seperti biasa, lalu mengeksekusi setiap blok
uji dalam scope sendiri. Assertion `tegaskan` sengaja memakai jalur galat
runtime yang sama dengan `lempar`, sehingga `coba`/`tangkap` di dalam uji tetap
bekerja.

## Resep Ekstensi

### Menambah kata kunci

1. Tambah varian di `bahasa::token::JenisToken`.
2. Petakan kata di `bahasa::lexer`.
3. Tambah cabang parsing di `bahasa::parser`.
4. Tambah varian AST bila perlu.
5. Tangani di `runtime::evaluator`.
6. Tambah tes integrasi.

### Menambah fungsi bawaan

1. Pilih modul yang sesuai di `runtime::bawaan`.
2. Tambah arm di `panggil` modul tersebut.
3. Bila perlu, tambah helper di `util`.
4. Daftarkan modul baru di array registri `mod.rs` bila membuat berkas baru.
5. Bila fungsi perlu memanggil kembali nilai Svara (fungsi tingkat tinggi),
   tangani di `Evaluator::panggil_khusus`, bukan di registri bawaan.
6. Tambah tes dan dokumentasi tabel bawaan.

### Menambah modul `svara:*`

1. Tambah penangan di `runtime::bawaan`.
2. Daftarkan nama modul di cabang `Pernyataan::Impor` pada evaluator.
3. Dokumentasikan di README.

## Catatan Gaya

Kode internal memang berlapis dan kadang terasa "berat" dibanding skrip
sederhana. Itu disengaja: batas lapisan membuat perubahan parser tidak merusak
runtime, dan perubahan pustaka bawaan tidak menyentuh CLI. Yang tidak boleh
dilakukan adalah menyamarkan kode dengan nama cryptic atau logika tersembunyi
tanpa alasan—kompleksitas harus bisa dilacak.
