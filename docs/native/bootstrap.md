# Prosedur Bootstrap Svara

Dokumen ini menjelaskan cara membuktikan bahwa Svara benar-benar
self-hosting. Bukti utamanya bukan "berhasil compile", tetapi **gen2 dan gen3
identik secara byte**.

---

## 1. Istilah

| Nama | Dibuat oleh | Arti |
|------|-------------|------|
| `seed/svarac` | Arsip F5 | Biner seed gen1 yang diawetkan (dibangun kompilator Rust terakhir sebelum pengarsipan) |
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
`gen2` dan `gen3` secara langsung. Biner seed adalah `gen1` yang dibangun oleh
kompilator Rust terakhir sesaat sebelum arsip F5; sumber Rust-nya tetap
tersimpan di histori Git, tetapi tidak ada berkas `.rs` di HEAD dan tidak
ada langkah build yang memanggil Cargo.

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
