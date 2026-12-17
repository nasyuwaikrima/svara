# Benchmark Bootstrap

Angka di dokumen ini adalah **diagnostik informasional**, bukan klaim
performa. Kompilator Svara adalah kompilator kecil yang ditulis untuk
dapat diaudit dan direproduksi byte-per-byte; kecepatan bukan tujuan
utamanya, tetapi regresi yang sangat besar harus terlihat.

## Cara mengukur

Dari root repo, setelah `jalankan` dibangun:

```bash
./seed/svarac alat/jalankan.svr -o jalankan
time ./jalankan bangun     # seed -> gen2 -> gen3 + perbandingan byte
time ./jalankan uji        # 38 corpus pada gen2 dan gen3
time ./jalankan contoh     # 4 contoh pada gen2 dan gen3
wc -c seed/svarac build/native/svarac-gen2 compiler_native/utama.svr
sha256sum seed/svarac build/native/svarac-gen2 build/native/svarac-gen3
```

`bangun` mengompilasi `compiler_native/utama.svr` dua kali (seed → gen2,
gen2 → gen3) dan `alat/jalankan.svr` dua kali (gen2/gen3), lalu membandingkan
byte. `uji` mengompilasi 38 berkas corpus dengan gen2 dan gen3, membandingkan
binernya, dan menjalankannya. CI menjalankan langkah yang sama pada
`ubuntu-latest` di bawah nama langkah "Benchmark bootstrap (informasional)";
angka CI bergantung pada mesin runner dan tidak dibandingkan antar-commit
secara ketat.

## Angka lokal 0.9.0

Diukur 2026-12-17 pada host Linux x86-64 lokal (tiga kali jalan, median
dituliskan; nilai absolut bergantung mesin):

| Langkah | Waktu lokal |
|---------|-------------|
| `./jalankan bangun` | ~0,09 dtk |
| `./jalankan uji` | ~0,06 dtk |

Ukuran (byte):

| Artefak | Ukuran |
|---------|--------|
| `seed/svarac` (= gen2 = gen3) | 180768 |
| `jalankan` (alat bootstrap) | 71808 |
| `svara-fmt` (dari `alat/format.svr`) | 6418 |
| `compiler_native/utama.svr` (sumber) | 149973 |
| `alat/jalankan.svr` (sumber) | 57972 |
| `alat/format.svr` (sumber) | 6395 |

Hash 0.9.0: `sha256(seed) == sha256(gen2) == sha256(gen3)` =
`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`.

## Interpretasi

- Bootstrap penuh (empat kompilasi + fixpoint) selesai dalam sepersepuluh
  detik di mesin pengukur karena sumbernya kecil (~150 KB) dan tidak ada
  proses toolchain eksternal di jalur build.
- Biner kompilator 180768 byte adalah ELF64 statis tanpa section header;
  seluruh kompilator (lexer, parser, type checker terbatas, codegen,
  emitter ELF) muat di dalamnya.
- Angka ini **bukan** throughput bahasa umum: tidak ada benchmark program
  pengguna, tidak ada pengukuran kompilasi program besar di luar
  `utama.svr` sendiri, dan tidak ada perbandingan dengan kompiler lain.
  Klaim seperti itu sengaja tidak dibuat.
