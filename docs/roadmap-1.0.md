# Roadmap 1.0 — Sisa Pekerjaan Menuju `svarac 1.0.0`

Dokumen ini mencatat secara jujur apa yang **sudah selesai sampai 0.10.0**
dan apa yang **masih harus dikerjakan sebelum klaim 1.0.0 boleh dibuat**.
0.9.0 dan 0.10.0 adalah rilis pematangan menuju 1.0, bukan 1.0 itu sendiri.

Kontrak fitur yang berlaku hari ini ada di
[native/svara-core.md](native/svara-core.md). Proposal desain yang lebih
luas ada di [rfc/](rfc/README.md); statusnya per RFC dicatat di indeksnya.

## Sudah selesai pada 0.9.0

Semantik dan kompilator:

- [x] Enum C-like tanpa payload dengan nilai eksplisit/turunan dan akses
      `Nama.Varian`.
- [x] `const` global compile-time (literal, identitas `const`, varian enum,
      aritmetika, cast skalar); penolakan ekspresi konstan tak valid.
- [x] Cast eksplisit `as` untuk skalar; cast pointer yang berbahaya digating
      `unsafe`.
- [x] `&x` → `*const T`, `&mut x` → `*mut T`.
- [x] `unsafe {}` dan `unsafe fn` (wajib untuk cast pointer↔integer,
      antar-pointer berbeda, dan pemanggilan `unsafe fn`).
- [x] Bounds check indeks array tetap termasuk negatif (berhenti, kode
      keluar 134).
- [x] Layout struct natural dengan padding penyelarasan field.
- [x] Pemeriksaan tipe untuk `let`/penugasan/argumen/`return`/kondisi/
      elemen array literal/literal struct dan seluruh builtin; penolakan
      deklarasi ganda lintas jenis dan parameter ganda; galat codegen
      berposisi (baris, kolom).
- [x] `let` tanpa initializer → zero-init untuk skalar dan aggregate
      bertipe jelas.

Stdlib minimal (builtin, terverifikasi corpus):

- [x] `salin_memori`, `isi_memori`, `panjang_teks`, `teks_sama`,
      `tulis_semua`, `baca_semua` di samping builtin syscall/file yang ada.

Tooling dan rilis:

- [x] `jalankan contoh` (compile + run `examples/` pada gen2/gen3).
- [x] `alat/format.svr` (`svara-fmt`, format konservatif + `--check` CI) dan
      wrapper `svara fmt`/`svara test`.
- [x] CI: contoh, cek format semua `.svr`, smoke installer, benchmark
      bootstrap informasional, penolakan `.rs`/`.sh` lain/`Makefile`.
- [x] Rotasi seed ketiga: seed 0.9.0, `sha256(seed) == sha256(gen2) ==
      sha256(gen3)`.
- [x] Corpus 38 berkas (24 positif + 14 negatif) pada rilis 0.9.0;
      dokumentasi diselaraskan saat itu.

## Sudah selesai pada 0.10.0

Semantik, tipe, dan pengalaman galat:

- [x] Pengetatan kompatibilitas tipe: pelebaran aman `u8`→`i64` dan
      enum→`i64`; narrowing implisit `i64`→`u8`, `i64`→enum, campuran enum
      berbeda, dan pointer tipe elemen berbeda ditolak; cast `as` eksplisit
      wajib untuk narrowing.
- [x] Validasi literal: `u8` harus 0..255; literal enum harus cocok dengan
      varian terdaftar; jumlah elemen array literal diperiksa.
- [x] Validasi operator dan penugasan majemuk: logika/`not` wajib `bool`,
      unary `-`/`~` wajib bilangan, perbandingan pointer sejenis (kecuali
      wildcard `*void`), ekspresi pernyataan diperiksa, dan tipe kanan
      penugasan majemuk harus kompatibel.
- [x] Penolakan pembagian/modulo dengan nol konstan (galat 122), termasuk
      `/=`, `%=`.
- [x] Diagnostik berposisi per berkas: `GAGAL: <pesan> (galat N)`,
      `--> berkas:baris:kolom`, potongan baris + caret, `= diharapkan`/
      `= didapat`, dan `= petunjuk`; berlaku untuk galat lexer, parser,
      tipe, codegen, dan `main` hilang; validasi argumen builtin menunjuk
      argumen yang salah.

Kompilasi multi-berkas dan struktur sumber:

- [x] Driver multi-berkas tahap awal: `svarac a.svr b.svr ... -o out`
      membaca maksimal 1 MiB per berkas, menggabungkan isi dengan newline
      menjadi satu unit kompilasi, mempertahankan posisi berkas asal untuk
      diagnostik, dan menolak deklarasi ganda lintas berkas (galat 118).
- [x] Sumber kompilator dipecah menjadi `compiler_native/utama.svr` dan
      delapan modul logis di `compiler_native/modul/` (inti, lekser, urai,
      tipe, emitor, kode, elf, diagnostik) yang dikompilasi bersama oleh
      driver multi-berkas; `alat/jalankan.svr` memanggil daftar berkas
      berurutan.

Tooling, corpus, dan rilis:

- [x] Corpus bertambah menjadi 49 berkas di `tests/native/` (27 positif +
      22 negatif) plus uji driver multi-berkas di `tests/multiberkas/`
      (pasangan sukses kode 42 dan pasangan duplikat lintas berkas kode 11).
- [x] Rotasi seed keempat: seed 0.10.0
      (`9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`),
      `sha256(seed) == sha256(gen2) == sha256(gen3)`.
- [x] Versi `svarac 0.10.0`, `INSTALLER_VERSION` 0.10.0, dokumentasi Core/
      bootstrap/benchmark/arsitektur/peta file diperbarui.

## Syarat 1.0.0 (masih terbuka)

Urutan ini adalah usulan, bukan janji tanggal. Setiap butir wajib datang
dengan corpus gen2/gen3 dan pembaruan `svara-core.md` pada rilis yang
memuatnya.

### A. Model nilai aggregate (keputusan desain terbesar)

1. **Copy-by-value/sret penuh** untuk struct/array: variabel aggregate saat
   ini adalah penunjuk ke data frame dan assignment meng-alias. 1.0 harus
   memutuskan dan mengimplementasikan semantik nilai yang sebenarnya (salin
   isi saat assignment, passing, dan return), atau secara eksplisit
   mengabadikan model penunjuk sebagai kontrak final. Mengabadikan tanpa
   keputusan tertulis tidak cukup untuk 1.0.
2. **Slice/`str` fat pointer** (`[]T`, `[]mut T`, tipe `str`) atau keputusan
   final untuk menolaknya secara permanen. Saat ini literal teks adalah
   `*const u8` dan tidak ada slice.

### B. Bahasa dan keamanan

3. **Tagged union** (enum berpayload dengan diskriminan terperiksa) atau
   penolakan final. Enum 0.10.0 hanya C-like tanpa payload.
4. **Gating `unsafe` untuk dereference/indeks/field pointer dan konversi
   implisit `*void`**: saat ini `unsafe` hanya diwajibkan untuk cast pointer
   berbahaya dan pemanggilan `unsafe fn`. Ini celah keamanan yang diketahui
   dan harus diputuskan/ditutup sebelum klaim keamanan penuh 1.0.
5. Keputusan final untuk fitur yang saat ini absen: **generics**,
   **closure**, **`defer`**, **float** (termasuk representasi dan operasi),
   dan **switch/match**. Masing-masing boleh berakhir "tidak akan
   diimplementasikan" — tetapi keputusannya harus tertulis di RFC, bukan
   dibiarkan menggantung.
6. **Type checker umum** di atas pemeriksaan per-konteks 0.10.0 (inferensi
   dan kompatibilitas menyeluruh), atau pembatasan kontrak yang terdokumentasi
   bahwa pemeriksaan per-konteks adalah desain finalnya.

### C. Kompilasi banyak berkas dan modul bahasa

7. **Sistem modul/impor bahasa** (nama modul, `import`/visibilitas,
   kompilasi terpisah atau tetap satu unit dengan namespace) atau keputusan
   final untuk tidak menyediakannya. Driver multi-berkas 0.10.0 sudah
   tersedia sebagai penggabungan satu unit, tetapi belum memiliki `import`,
   namespace terpisah, atau isolasi deklarasi; ini harus diputuskan sebelum
   1.0. Pemecahan sumber kompilator menjadi `compiler_native/modul/` sudah
   selesai sebagai organisasi internal.

### D. Kematangan rilis

8. **Rotasi seed dan prosedur rilis** yang terdokumentasi untuk 1.0.0
   (hash, penandaan versi, catatan migrasi dari 0.9.x/0.10.x), termasuk
   keputusan eksplisit tentang alias transisi lama (`fungsi`, `[N]T`,
   `utama`): dipertahankan, didepresiasi dengan jadwal, atau dihapus.
9. **Stabilitas antarmuka**: format diagnostik (kode galat + posisi +
   `diharapkan`/`didapat`/`petunjuk`) dan kode keluar (0/2/3/4/10/11/12/13,
   bounds 134) dinyatakan stabil atau berversi eksplisit. Catatan: format
   diagnostik berubah pada 0.10.0, jadi stabilitas 1.0 belum diklaim.
10. Benchmark yang dapat direproduksi lintas mesin:
    [benchmark.md](benchmark.md) mencatat angka lokal dan langkah CI;
    untuk 1.0, tambahkan baseline yang tercatat di CI dan ambang regresi
    yang disepakati.
11. Pengujian tambahan di luar corpus: program yang lebih besar dari sumber
    kompilator sendiri (misalnya alat kedua yang ditulis dalam subset baru),
    uji tekanan batas frame/arena, dan kasus negatif untuk setiap kode galat
    publik di §10 `svara-core.md`. Corpus 0.10.0 sudah menambah kasus
    narrowing/literal/operator/div-nol/multi-berkas, tetapi cakupan untuk
    semua kode galat dan batas sumber belum lengkap.

## Yang secara eksplisit bukan syarat 1.0

- Target ARM64 dan optimizer: boleh menyusul setelah 1.0 selama kontrak
  `svara-core.md` tidak mengklaimnya.
- Formatter indentasi penuh: `svara-fmt` konservatif saat ini cukup;
  indentasi ulang adalah peningkatan terpisah.
- Dokumentasi interaktif/pembangkit dokumentasi dari komentar: belum ada
  dan tidak diklaim ada.
