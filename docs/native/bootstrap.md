# Prosedur Bootstrap Svara

Dokumen ini menjelaskan cara membuktikan bahwa Svara benar-benar
self-hosting. Bukti utamanya bukan "berhasil compile", tetapi **gen2 dan gen3
identik secara byte**.

---

## 1. Istilah

| Nama | Dibuat oleh | Arti |
|------|-------------|------|
| `svarac-rust` | Cargo | Kompilator seed dari kode Rust |
| `gen1` | `svarac-rust` | Kompilator yang lahir dari sumber Svara Core |
| `gen2` | `gen1` | Kompilator generasi kedua |
| `gen3` | `gen2` | Kompilator generasi ketiga |

Sumber yang dikompilasi selalu sama: seluruh isi `compiler_native/`.

---

## 2. Prasyarat

- `svarac-rust` sudah mendukung seluruh fitur Svara Core yang dipakai
  `compiler_native/`.
- `compiler_native/` tidak memakai fitur di luar Core.
- Build sudah deterministik sesuai aturan di
  [svara-core.md](svara-core.md#9-determinisme).
- Tidak ada path absolut atau timestamp yang masuk ke biner.

---

## 3. Urutan perintah

```bash
# 0. Bersihkan artefak lama
rm -rf build/native
mkdir -p build/native

# 1. Seed Rust menghasilkan gen1
cargo run --release -- native compiler_native/utama.svr -o build/native/svarac-gen1

# 2. gen1 menghasilkan gen2
./build/native/svarac-gen1 compiler_native/utama.svr -o build/native/svarac-gen2

# 3. gen2 menghasilkan gen3
./build/native/svarac-gen2 compiler_native/utama.svr -o build/native/svarac-gen3

# 4. Verifikasi
./scripts/verifikasi-bootstrap.sh \
  build/native/svarac-gen2 \
  build/native/svarac-gen3
```

Perintah `native` sudah tersedia sejak 0.5.0 untuk subset integer, tetapi langkah
bootstrap di atas belum bisa dijalankan penuh: `compiler_native/utama.svr` belum
ada, dan backend belum mendukung pointer, struct, array, arena, serta syscall
yang dibutuhkan kompilator. Langkah 1 baru akan berhasil setelah F2 dan F3
selesai.

---

## 4. Verifikasi yang wajib

### 4.1 Hash identik

```bash
sha256sum build/native/svarac-gen2 build/native/svarac-gen3
```

Kedua hash harus sama. Script `scripts/verifikasi-bootstrap.sh` melakukan
pemeriksaan ini dan keluar dengan kode `0` hanya bila identik.

### 4.2 Perilaku identik

Hash sama saja tidak cukup. Jalankan corpus uji dengan gen2 dan gen3:

```bash
./build/native/svarac-gen2 uji tests/native/
./build/native/svarac-gen3 uji tests/native/
```

Bandingkan keluaran dan kode keluar. Keduanya harus sama.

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

- [ ] gen1, gen2, dan gen3 dihasilkan tanpa error.
- [ ] `sha256(gen2) == sha256(gen3)`.
- [ ] Corpus uji lulus pada gen2 dan gen3 dengan keluaran identik.
- [ ] `file` menyatakan biner statis x86-64.
- [ ] `ldd` menyatakan bukan dynamic executable.
- [ ] Tidak ada string path/toolchain Rust di biner.
- [ ] Proses build tidak memanggil Cargo setelah gen1 ada.

Setelah semua terpenuhi, Rust boleh diarsipkan pada F5. Sebelum itu, Rust tetap
menjadi sumber kebenaran dan alat perbaikan.
