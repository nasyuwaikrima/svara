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
time ./jalankan uji        # 49 corpus native + uji multi-berkas pada gen2/gen3
time ./jalankan contoh     # 4 contoh pada gen2 dan gen3
wc -c seed/svarac build/native/svarac-gen2 compiler_native/utama.svr compiler_native/modul/*.svr
sha256sum seed/svarac build/native/svarac-gen2 build/native/svarac-gen3
```

`bangun` mengompilasi sembilan berkas sumber kompilator
(`compiler_native/modul/*.svr` lalu `compiler_native/utama.svr`) dua kali
(seed → gen2, gen2 → gen3) dan `alat/jalankan.svr` dua kali (gen2/gen3),
lalu membandingkan byte. `uji` mengompilasi 49 berkas corpus dengan gen2 dan
gen3, membandingkan binernya, menjalankannya, lalu menjalankan uji driver
multi-berkas di `tests/multiberkas/`. CI menjalankan langkah yang sama pada
`ubuntu-latest` di bawah nama langkah "Benchmark bootstrap (informasional)";
angka CI bergantung pada mesin runner dan tidak dibandingkan antar-commit
secara ketat.

## Angka lokal 0.10.0

Diukur 2026-12-17 pada host Linux x86-64 lokal (tiga kali jalan, median
dituliskan; nilai absolut bergantung mesin):

| Langkah | Waktu lokal |
|---------|-------------|
| `./jalankan bangun` | ~0,10 dtk |
| `./jalankan uji` | ~0,07 dtk |

Ukuran (byte):

| Artefak | Ukuran |
|---------|--------|
| `seed/svarac` (= gen2 = gen3) | 200978 |
| `jalankan` (alat bootstrap) | 75765 |
| `svara-fmt` (dari `alat/format.svr`) | 6466 |
| `compiler_native/utama.svr` + `compiler_native/modul/*.svr` (sumber) | 167733 |
| `alat/jalankan.svr` (sumber) | 62486 |
| `alat/format.svr` (sumber) | 6437 |

Rincian sumber kompilator per modul (byte):

| Berkas | Ukuran |
|--------|--------|
| `compiler_native/utama.svr` | 8731 |
| `compiler_native/modul/inti.svr` | 4291 |
| `compiler_native/modul/lekser.svr` | 10781 |
| `compiler_native/modul/urai.svr` | 46083 |
| `compiler_native/modul/tipe.svr` | 23775 |
| `compiler_native/modul/emitor.svr` | 6042 |
| `compiler_native/modul/kode.svr` | 51971 |
| `compiler_native/modul/elf.svr` | 1904 |
| `compiler_native/modul/diagnostik.svr` | 14155 |

Hash 0.10.0: `sha256(seed) == sha256(gen2) == sha256(gen3)` =
`9cd65ea02f2872d35ee0c644843380189388c4c1d66beda6a900923b4c4fc815`.

## Perbandingan singkat dengan 0.9.0

- 0.9.0: biner kompilator 180768 byte, sumber 149973 byte, `bangun` ~0,09 dtk,
  `uji` ~0,06 dtk, hash seed/gen2/gen3
  `3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`.
- 0.10.0: biner kompilator 200978 byte (+20 KB, +11%) dan sumber 167733 byte
  (+18 KB, +12%) karena pengetatan tipe, tabel diagnostik berposisi,
  driver multi-berkas, dan dukungan literal teks/cast di sumber modular.
  `bangun` ~0,10 dtk dan `uji` ~0,07 dtk — pertumbuhan kecil dan tetap di
  bawah sepersepuluh detik pada mesin pengukur. Pemecahan modul tidak
  mengubah biner hasil (tetap deterministik dan gen2 == gen3), tetapi membuat
  sumber lebih mudah dirawat dan diaudit.

## Interpretasi

- Bootstrap penuh (empat kompilasi + fixpoint) selesai dalam sekitar
  sepersepuluh detik di mesin pengukur karena sumbernya kecil (~168 KB) dan
  tidak ada proses toolchain eksternal di jalur build.
- Biner kompilator 200978 byte adalah ELF64 statis tanpa section header;
  seluruh kompilator (lexer, parser, type checker terbatas, codegen, emitter
  ELF, diagnostik) muat di dalamnya.
- Angka ini **bukan** throughput bahasa umum: tidak ada benchmark program
  pengguna, tidak ada pengukuran kompilasi program besar di luar sumber
  kompilator sendiri, dan tidak ada perbandingan dengan kompiler lain.
  Klaim seperti itu sengaja tidak dibuat.
