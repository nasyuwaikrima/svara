# Instalasi Svara

Svara adalah compiler native Linux x86-64. Instalasi default bersifat
per-user (tanpa `sudo`) dan memasang dua perintah:

- `svarac` — compiler Svara native (ELF64 statis).
- `svara` — wrapper CLI tipis (`init`, `build`, `run`, `check`, `fmt`, `test`, `version`).
- `svara-fmt` — formatter konservatif (tab, spasi akhir baris, CRLF, baris
  kosong berlebih, newline akhir), dikompilasi installer dari
  `alat/format.svr`.

## Persyaratan

- Linux x86-64.
- `sh` POSIX.
- `git` (hanya untuk instalasi remote `curl | sh`).
- Tidak perlu Rust, Cargo, assembler, linker, atau libc untuk biner hasil.
- Seed `seed/svarac` sudah disertakan di repo.

## Instalasi cepat

Dari folder repo:

```bash
./install.sh
```

Atau sekali jalan (butuh `git`):

```bash
curl -fsSL https://raw.githubusercontent.com/nasyuwaikrima/svara/main/install.sh | sh
```

Installer melakukan:

1. mengompilasi `alat/jalankan.svr` dengan seed,
2. `seed → gen2 → gen3` dari sembilan berkas sumber di `compiler_native/`
   (modul + driver) dan verifikasi `sha256(gen2) == sha256(gen3)`,
3. corpus uji `tests/native/` (49 berkas) dan uji multi-berkas
   `tests/multiberkas/` (kecuali `--no-test`),
4. memasang `svarac`, `svara-fmt`, dan wrapper `svara` ke `$HOME/.local/bin`,
5. smoke test `svara init`, `svara run`, dan `svara fmt --check`.

## Opsi

```bash
./install.sh --prefix "$HOME/.svara"   # lokasi lain
./install.sh --no-test                 # lewati corpus (lebih cepat)
./install.sh --no-build                # pakai build/native/svarac-gen2 yang ada
./install.sh --uninstall               # hapus svarac, svara, dan svara-fmt
./install.sh --help
./install.sh --version
```

Untuk instalasi remote dengan prefix khusus:

```bash
curl -fsSL https://raw.githubusercontent.com/nasyuwaikrima/svara/main/install.sh \
  | sh -s -- --prefix "$HOME/.svara"
```

## Layout instalasi

```text
$PREFIX/bin/svarac    compiler Svara native
$PREFIX/bin/svara     wrapper CLI
$PREFIX/bin/svara-fmt formatter konservatif
```

Default `$PREFIX` adalah `$HOME/.local` (dapat dioverride dengan
`SVARA_PREFIX` atau `--prefix`).

## PATH

Jika `$PREFIX/bin` belum ada di `PATH`:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

Tambahkan baris tersebut ke `~/.profile`, `~/.bashrc`, atau `~/.zshrc` agar
permanen.

## Verifikasi

```bash
svarac --version     # svarac 0.10.0
svara version        # svarac 0.10.0
svara fmt --check utama.svr
```

Installer juga mencetak `sha256(svarac)` bila `sha256sum` tersedia.

## Menjalankan

```bash
svara init proyek-saya
cd proyek-saya
svara run utama.svr
svara build utama.svr
svara check utama.svr
```

`svara` adalah wrapper; semua opsi compiler dapat diteruskan ke `svarac`:

```bash
svarac utama.svr -o utama
./utama
```

Driver juga menerima beberapa berkas sumber sekaligus (digabung menjadi satu
unit kompilasi; bukan `import`/modul bahasa):

```bash
svarac bantu.svr utama.svr -o utama
```

## Uninstall

```bash
./install.sh --uninstall
```

atau:

```bash
./jalankan hapus "$HOME/.local/bin"
rm -f "$HOME/.local/bin/svara" "$HOME/.local/bin/svara-fmt"
```

## Keamanan dan kepercayaan

- Seed `seed/svarac` adalah trust anchor; hash-nya dicatat dan diverifikasi
  oleh `alat/jalankan.svr`.
- Installer memverifikasi fixpoint `gen2 == gen3` sebelum memasang.
- Mode remote mengambil source dari branch/tag `main` (dapat diubah dengan
  `SVARA_VERSION`) dan menyalinnya ke `$HOME/.svara/src`.
- Tidak ada `sudo`, tidak ada instalasi sistem, dan tidak ada download
  biner prakompilasi di mode lokal.

## Catatan CI

Repo ini secara prinsip tidak menyimpan skrip shell. `install.sh` adalah
**satu-satunya pengecualian** yang diizinkan: ia hanya bootstrap instalasi,
bukan bagian implementasi bahasa/compiler. CI menolak `.sh` lain.

## Troubleshooting

- `seed/svarac: not found` — pastikan berada di root repo dan seed ada.
- `git dibutuhkan` — instal `git` atau clone repo manual lalu jalankan
  `./install.sh`.
- `Permission denied` saat memasang — gunakan prefix per-user
  (`$HOME/.local` atau `$HOME/.svara`), bukan `/usr/local` tanpa izin.
- `gen2 != gen3` — build tidak deterministik; jangan pasang, laporkan hash
  dan langkah reproduksi.
- `svara: command not found` — tambahkan `$PREFIX/bin` ke `PATH`.
