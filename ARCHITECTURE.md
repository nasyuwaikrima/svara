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
                    ├── lingkungan
                    ├── evaluator
                    └── bawaan
                          ├── inti
                          ├── koleksi
                          ├── teks
                          ├── matematika
                          ├── berkas
                          ├── http
                          ├── io
                          └── util
```

## Tanggung Jawab Modul

| Modul | Tanggung jawab |
|-------|----------------|
| `cli` | Parsing argumen, mode berkas/stdin/REPL, pencetakan diagnostik |
| `mesin` | Fasad pipeline: tokenisasi, parsing, eksekusi, state persisten |
| `bahasa::token` | Enum token dan posisi baris/kolom |
| `bahasa::lexer` | Sumber teks menjadi token |
| `bahasa::ast` | Bentuk pohon sintaks |
| `bahasa::parser` | Token menjadi AST dengan recursive descent |
| `runtime::nilai` | Representasi nilai, indeks, koleksi, dan representasi teks |
| `runtime::lingkungan` | Tumpukan scope, deklarasi, pencarian, dan mutasi variabel |
| `runtime::evaluator` | Eksekusi AST, kontrol alur, pemanggilan fungsi, impor modul |
| `runtime::bawaan` | Registri fungsi bawaan dan modul `svara:*` |
| `diagnostik` | Galat berposisi dan format cuplikan sumber |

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
- Konstanta hanya bisa diperiksa saat mutasi, sehingga `Lingkungan::ubah`
  adalah satu-satunya pintu perubahan nilai.
- `panggil_bawaan` mengembalikan `Ok(None)` untuk nama yang tidak dikenal;
  evaluator lalu mencoba modul dan fungsi pengguna.
- Modul `svara:*` diaktifkan lewat `modul_aktif`; impor berkas pengguna dicatat
  di `berkas_dimuat` agar tidak dieksekusi dua kali.
- Koleksi bersiklus dibatasi saat representasi dan penyalinan untuk mencegah
  rekursi tak terbatas.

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
4. Daftarkan otomatis lewat registri modul—tidak perlu mengubah `mod.rs`.
5. Tambah tes dan dokumentasi tabel bawaan.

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
