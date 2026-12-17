# Roadmap 1.0 — Sisa Pekerjaan Menuju `svarac 1.0.0`

Dokumen ini mencatat secara jujur apa yang **sudah selesai pada 0.9.0** dan
apa yang **masih harus dikerjakan sebelum klaim 1.0.0 boleh dibuat**.
0.9.0 adalah rilis pematangan menuju 1.0, bukan 1.0 itu sendiri.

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
- [x] Corpus 38 berkas (24 positif + 14 negatif); dokumentasi diselaraskan.

## Syarat 1.0.0 (belum dikerjakan)

Urutan ini adalah usulan, bukan janji tanggal. Setiap butir wajib datang
dengan corpus gen2/gen3 dan pembaruan `svara-core.md` pada rilis yang
memuatnya.

### A. Model nilai aggregate (keputusan desain terbesar)

1. **Copy-by-value/sret penuh** untuk struct/array: variabel aggregate
   saat ini adalah penunjuk ke data frame dan assignment meng-alias.
   1.0 harus memutuskan dan mengimplementasikan semantik nilai yang
   sebenarnya (salin isi saat assignment, passing, dan return), atau
   secara eksplisit mengabadikan model penunjuk sebagai kontrak final.
   Mengabadikan tanpa keputusan tertulis tidak cukup untuk 1.0.
2. **Slice/`str` fat pointer** (`[]T`, `[]mut T`, tipe `str`) atau
   keputusan final untuk menolaknya secara permanen. Saat ini literal
   teks adalah `*const u8` dan tidak ada slice.

### B. Bahasa

3. **Tagged union** (enum berpayload dengan diskriminan terperiksa) atau
   penolakan final. Enum 0.9.0 hanya C-like tanpa payload.
4. **Gating `unsafe` untuk dereference/indeks/field pointer** bila desain
   final menuntutnya; saat ini deref pointer biasa tidak digating.
5. Keputusan final untuk fitur yang saat ini absen: **generics**,
   **closure**, **`defer`**, **float** (termasuk representasi dan operasi),
   dan **switch/match**. Masing-masing boleh berakhir "tidak akan
   diimplementasikan" — tetapi keputusannya harus tertulis di RFC, bukan
   dibiarkan menggantung.
6. **Type checker umum** di atas pemeriksaan per-konteks 0.9.0 (inferensi
   dan kompatibilitas menyeluruh), atau pembatasan kontrak yang terdokumentasi
   bahwa pemeriksaan per-konteks adalah desain finalnya.

### C. Kompilasi banyak berkas

7. **Dukungan multi-berkas/modul** pada driver: saat ini satu `.svr` =
   satu unit kompilasi. Ini juga prasyarat untuk memecah
   `compiler_native/utama.svr` (monolit ~150 KB) menjadi modul — pekerjaan
   pemeliharaan, bukan fitur pengguna, tetapi terkait langsung.

### D. Kematangan rilis

8. **Rotasi seed dan prosedur rilis** yang terdokumentasi untuk 1.0.0
   (hash, penandaan versi, catatan migrasi dari 0.9.x), termasuk keputusan
   eksplisit tentang alias transisi lama (`fungsi`, `[N]T`, `utama`):
   dipertahankan, didepresiasi dengan jadwal, atau dihapus.
9. **Stabilitas antarmuka**: format diagnostik (kode galat + posisi) dan
   kode keluar (0/10/11/12/13, bounds 134) dinyatakan stabil atau
   berversi eksplisit.
10. Benchmark yang dapat direproduksi lintas mesin:
    [benchmark.md](benchmark.md) mencatat angka lokal dan langkah CI;
    untuk 1.0, tambahkan baseline yang tercatat di CI dan ambang regresi
    yang disepakati.
11. Pengujian tambahan di luar corpus: program yang lebih besar dari
    `utama.svr` sendiri (misalnya alat kedua yang ditulis dalam subset
    baru), uji tekanan batas frame/arena, dan kasus negatif untuk setiap
    kode galat publik di §10 `svara-core.md`.

## Yang secara eksplisit bukan syarat 1.0

- Target ARM64 dan optimizer: boleh menyusul setelah 1.0 selama kontrak
  `svara-core.md` tidak mengklaimnya.
- Formatter indentasi penuh: `svara-fmt` konservatif saat ini cukup;
  indentasi ulang adalah peningkatan terpisah.
- Dokumentasi interaktif/pembangkit dokumentasi dari komentar: belum ada
  dan tidak diklaim ada.
