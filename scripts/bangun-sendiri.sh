#!/usr/bin/env bash
# Bangun kompilator Svara yang self-hosted, tanpa Rust dan tanpa Cargo.
#
# Alur:
#   seed/svarac (biner seed yang diawetkan) -> svarac-gen2
#   svarac-gen2 -> svarac-gen3
#   sha256(svarac-gen2) harus sama dengan sha256(svarac-gen3)
#
# Penggunaan:
#   ./scripts/bangun-sendiri.sh
#
# Kode keluar:
#   0  berhasil dan gen2/gen3 identik
#   1  seed tidak valid, kompilasi gagal, atau gen2/gen3 berbeda
#   2  argumen tidak valid

set -euo pipefail

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    cat <<'BANTUAN'
Penggunaan: scripts/bangun-sendiri.sh

Membangun svarac-gen2 dan svarac-gen3 dari compiler_native/utama.svr
pakai biner seed di seed/svarac, lalu memverifikasi hash keduanya.
BANTUAN
    exit 0
fi

if [[ "$#" -ne 0 ]]; then
    echo "Penggunaan: $0" >&2
    exit 2
fi

akar="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
seed="$akar/seed/svarac"
sumber="$akar/compiler_native/utama.svr"
keluaran="$akar/build/native"
gen2="$keluaran/svarac-gen2"
gen3="$keluaran/svarac-gen3"

# Hash seed yang diawetkan. Bila berubah, seed tidak lagi biner yang
# dihasilkan dari sumber utama.svr saat ini dan build harus dihentikan.
hash_seed_diharapkan="531962150066d554e50ca8dc5dbcb94f5f403d7787a1c8588ebf4fafa25a652c"

if [[ ! -f "$sumber" ]]; then
    echo "Galat: sumber kompilator tidak ditemukan: $sumber" >&2
    exit 1
fi

if [[ ! -x "$seed" ]]; then
    echo "Galat: biner seed tidak ditemukan atau tidak bisa dijalankan: $seed" >&2
    exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
    hash_seed="$(sha256sum "$seed" | awk '{print $1}')"
    if [[ "$hash_seed" != "$hash_seed_diharapkan" ]]; then
        echo "Galat: hash seed/svarac tidak cocok dengan yang diawetkan" >&2
        echo "  tercatat : $hash_seed_diharapkan" >&2
        echo "  ditemukan: $hash_seed" >&2
        exit 1
    fi
fi

mkdir -p "$keluaran"

echo "Seed: $seed"
echo "gen2: seed mengompilasi compiler_native/utama.svr"
"$seed" "$sumber" -o "$gen2"
chmod +x "$gen2"

echo "gen3: gen2 mengompilasi compiler_native/utama.svr"
"$gen2" "$sumber" -o "$gen3"
chmod +x "$gen3"

"$akar/scripts/verifikasi-bootstrap.sh" "$gen2" "$gen3"

echo "OK: kompilator self-hosted dibangun tanpa Rust/Cargo."
echo "  $gen2"
echo "  $gen3"
