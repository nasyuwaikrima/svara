# Prosedur Bootstrap Svara

Dokumen ini menjelaskan cara membuktikan bahwa Svara benar-benar
self-hosting. Bukti utamanya bukan "berhasil compile", tetapi **gen2 dan gen3
identik secara byte**.

---

## 1. Istilah

| Nama | Dibuat oleh | Arti |
|------|-------------|------|
| `seed/svarac` | Arsip F5, dirotasi 0.8.0 lalu 0.9.0 | Biner seed yang diawetkan. Awalnya gen1 dari kompilator Rust terakhir; kini `gen2` hasil rotasi 0.9.0 (lihat §7) |
| `gen1` | `seed/svarac` | Kompilator yang lahir dari sumber Svara Core |
| `gen2` | `gen1` | Kompilator generasi kedua |
| `gen3` | `gen2` | Kompilator generasi ketiga |

Sumber yang dikompilasi selalu sama: `compiler_native/utama.svr`.

---

## 2. Prasyarat

- `seed/svarac` sudah mendukung seluruh fitur Svara Core yang dipakai
  `compiler_native/utama.svr`.
- `compiler_native/utama.svr` tidak memakai fitur di luar Core.
- Build sudah deterministik sesuai aturan di
  [svara-core.md](svara-core.md#9-determinisme).
- Tidak ada path absolut atau timestamp yang masuk ke biner.
- Tidak ada Rust, Cargo, assembler, atau linker eksternal yang dipanggil.

---

## 3. Urutan perintah

```bash
# 0. Bersihkan artefak lama
rm -rf build/native
mkdir -p build/native

# 1. Seed yang diawetkan menghasilkan gen2
./seed/svarac compiler_native/utama.svr -o build/native/svarac-gen2

# 2. gen2 menghasilkan gen3
./build/native/svarac-gen2 compiler_native/utama.svr -o build/native/svarac-gen3

# 3. Verifikasi hash
sha256sum build/native/svarac-gen2 build/native/svarac-gen3
```

Seluruh urutan di atas juga dijalankan oleh alat Svara:

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan bangun
```

Alat itu memeriksa hash `seed/svarac` terhadap catatan di dalam
`alat/jalankan.svr` sebelum kompilasi apa pun, lalu membandingkan byte
`gen2` dan `gen3` secara langsung. Biner seed awal adalah `gen1` yang
dibangun oleh kompilator Rust terakhir sesaat sebelum arsip F5 (sumbernya
tetap tersimpan di histori Git; tidak ada berkas `.rs` di HEAD dan tidak ada
langkah build yang memanggil Cargo). Pada pematangan 0.7.0 seed dirotasi ke
`gen2` yang dibangun seed lama dari sumber Svara yang sama (§7). Pada
redesain 0.8.0 seed dirotasi sekali lagi setelah sumber dimigrasikan ke
sintaks baru, sehingga seed saat itu juga lahir dari
`compiler_native/utama.svr` dan hash-nya
`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`.
Pada 0.9.0 dilakukan rotasi ketiga yang disengaja (§7): `gen2` 0.9.0
dipromosikan menjadi `seed/svarac` dan hash yang tercatat di
`alat/jalankan.svr` (`isi_hash_seed`) diperbarui menjadi
`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`;
dari keadaan bersih kini `sha256(seed) == sha256(gen2) == sha256(gen3)`.

---

## 4. Verifikasi yang wajib

### 4.1 Hash identik

```bash
sha256sum build/native/svarac-gen2 build/native/svarac-gen3
```

Kedua hash harus sama. Mode `bangun` pada `alat/jalankan.svr`
melakukan pemeriksaan yang sama lewat perbandingan byte dan hanya
mengembalikan kode `0` bila identik.

### 4.2 Perilaku identik

Hash sama saja tidak cukup. Jalankan corpus uji dengan gen2 dan gen3:

```bash
./seed/svarac alat/jalankan.svr -o jalankan
./jalankan uji
```

Mode `uji` itu mengompilasi setiap berkas di `tests/native/` dengan gen2 dan
gen3, memeriksa binernya identik byte demi byte, lalu menjalankan keduanya
dan membandingkan kode keluarnya dengan nilai harap.

### 4.3 Biner hasil tidak bergantung pada Rust

```bash
file program
ldd program
```

Harapan:

```text
program: ELF 64-bit LSB executable, x86-64, statically linked
not a dynamic executable
```

Jika `ldd` menampilkan `libc`, target "standalone single binary" belum tercapai.

### 4.4 Tanpa jejak toolchain lama

```bash
strings svarac-gen2 | grep -iE 'rustc|cargo|/home/|/target/'
```

Tidak boleh ada path build atau nama toolchain Rust yang ikut tertanam.

---

## 5. Penyebab umum gen2 != gen3

| Penyebab | Gejala | Perbaikan |
|----------|--------|-----------|
| Timestamp build | Hash berubah setiap detik | Hapus field waktu dari ELF |
| Iterasi HashMap | Urutan simbol berubah | Urutkan semua map sebelum emit |
| Path absolut | Hash beda antar mesin | Gunakan path relatif/normalisasi |
| Build ID acak | Section `.note.gnu.build-id` berbeda | Hapus atau isi deterministik |
| Alamat alokasi | Pointer ikut tercetak | Jangan pernah menulis alamat heap ke biner |
| Debug info | Nama file/temp ikut | Strip debug pada rilis |
| Parallel codegen | Urutan output tidak stabil | Kumpulkan lalu urutkan |

---

## 6. Kriteria selesai F4

F4 dinyatakan selesai hanya jika semua kondisi berikut benar:

- [x] gen1 (seed), gen2, dan gen3 dihasilkan tanpa error.
- [x] `sha256(gen2) == sha256(gen3)`.
- [x] Corpus uji lulus pada gen2 dan gen3 dengan keluaran identik.
- [x] `file` menyatakan biner statis x86-64.
- [x] `ldd` menyatakan bukan dynamic executable.
- [x] Tidak ada string path/toolchain Rust di biner.
- [x] Proses build tidak memanggil Cargo setelah gen1 ada.

Semua kondisi di atas terpenuhi, dan F5 sudah dijalankan: Rust diarsipkan
pada commit `refactor!: archive the Rust implementation`. Tidak ada berkas
`.rs`, `Cargo.toml`, atau langkah Cargo di HEAD; yang tersisa adalah biner
seed `seed/svarac`, sumber Svara Core di `compiler_native/`, alat bootstrap
di `alat/jalankan.svr`, dan corpus di `tests/native/`.

---

## 7. Rotasi seed (bila algoritma emisi berubah)

Perubahan biasa pada sumber kompilator (logika, fitur baru yang jalurnya
tidak mengubah emisi untuk konstruksi yang dipakai sumber itu sendiri)
tetap melewati gerbang `gen2 == gen3` secara langsung. Tetapi perubahan
*algoritma emisi* — misalnya immediate 32-bit dan pintasan push/pop pada
pematangan 0.7.0 — membuat seed lama dan `gen2` menghasilkan byte berbeda
untuk sumber yang sama (`gen2 != gen3`, tetapi `gen3 == gen4`, karena
logikanya identik; corpus tetap lulus pada kedua generasi). Satu-satunya
jalan keluar yang sah adalah rotasi seed yang disengaja:

1. Bangun `gen2` dengan seed lama dari sumber baru dan pastikan corpus
   lulus pada `gen2` dan `gen3`.
2. Promosikan `gen2` tersebut menjadi `seed/svarac` baru.
3. Perbarui hash SHA-256 seed yang tercatat di `alat/jalankan.svr`
   (`isi_hash_seed`) pada commit yang sama.
4. Dari keadaan bersih, pastikan mode `bangun` kembali membuktikan
   `sha256(gen2) == sha256(gen3)` dengan seed baru.

Rotasi pertama dilakukan pada commit optimasi codegen 0.7.0: seed baru
adalah `gen2` lama (hash `1a87bcec…`), dan generasi berikutnya konvergen
pada hash yang dicatat di `compiler_native/README.md`.

Rotasi kedua dilakukan pada redesain 0.8.0 karena seed 0.7.0 hanya memahami
sintaks lama dan tidak dapat mengompilasi sumber yang sudah dimigrasikan ke
sintaks internasional. Sumber dimigrasikan dengan jembatan transisi,
`gen2` hasil kompilasi sumber baru diverifikasi dengan corpus 0.8, lalu
biner tersebut dipromosikan menjadi `seed/svarac`. Seed dan generasi
berikutnya konvergen pada hash
`e2936647e3cfea373e4b188576fefb7bf4f0ff5db7b1c1c4feaee179d50deb3b`.
Tanpa langkah rotasi ini, perubahan sintaks/emisi tidak bisa melewati
gerbang generasi kedua.

Rotasi ketiga dilakukan pada 0.9.0 sebagai langkah rilis yang disengaja,
bukan karena terpaksa oleh perubahan emisi: setelah hardening tipe,
`unsafe`/cast/enum/`const`, bounds check, layout struct, dan builtin stdlib
selesai dan `sha256(gen2) == sha256(gen3)` terbukti dari seed 0.8.0, `gen2`
0.9.0 dipromosikan menjadi `seed/svarac`, hash di `isi_hash_seed`
diperbarui, lalu seluruh urutan diverifikasi ulang dari keadaan bersih:
`sha256(seed) == sha256(gen2) == sha256(gen3)` =
`3da7edb9859a6b4c1346ff79a5950f74c624e027041ebd6a67dcb894a40be354`.
Seed 0.8.0 yang lama tetap dapat dipulihkan dari histori Git bila perlu.
