#!/usr/bin/env bash
# Verifikasi bahwa dua biner bootstrap Svara identik secara byte.
#
# Penggunaan:
#   scripts/verifikasi-bootstrap.sh <gen2> <gen3>
#
# Keluar dengan kode 0 hanya bila SHA-256 kedua berkas sama.

set -euo pipefail

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    cat <<'BANTUAN'
Penggunaan: scripts/verifikasi-bootstrap.sh <gen2> <gen3>

Membandingkan SHA-256 dua biner hasil bootstrap. Keluaran:
  OK: ...   bila identik
  GAGAL: ... bila berbeda

Kode keluar:
  0  identik
  1  berbeda
  2  argumen/file tidak valid
BANTUAN
    exit 0
fi

if [[ "$#" -ne 2 ]]; then
    echo "Penggunaan: $0 <gen2> <gen3>" >&2
    exit 2
fi

for berkas in "$1" "$2"; do
    if [[ ! -f "$berkas" ]]; then
        echo "Galat: berkas '$berkas' tidak ditemukan" >&2
        exit 2
    fi
done

if ! command -v sha256sum >/dev/null 2>&1; then
    echo "Galat: 'sha256sum' tidak tersedia" >&2
    exit 2
fi

hash2="$(sha256sum "$1" | awk '{print $1}')"
hash3="$(sha256sum "$2" | awk '{print $1}')"

echo "gen2: $hash2  $1"
echo "gen3: $hash3  $2"

if [[ "$hash2" == "$hash3" ]]; then
    echo "OK: gen2 dan gen3 identik; bootstrap deterministik."
    exit 0
fi

echo "GAGAL: gen2 dan gen3 berbeda; bootstrap belum deterministik." >&2
exit 1
