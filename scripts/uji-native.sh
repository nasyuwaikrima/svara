#!/usr/bin/env bash
# Uji corpus Svara Core memakai kompilator hasil bootstrap (gen2/gen3).
#
# Setiap program di tests/native/ dikompilasi oleh gen2 dan oleh gen3.
# Biner kedua harus identik byte demi byte, dan kode keluarnya harus
# sama dengan nilai harap di tabel HARAP dan sama satu sama lain.
#
# Penggunaan:
#   ./scripts/bangun-sendiri.sh   # bila gen2/gen3 belum ada
#   ./scripts/uji-native.sh
#
# Kode keluar:
#   0  semua corpus lulus
#   1  ada corpus yang gagal

set -euo pipefail

akar="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
gen2="$akar/build/native/svarac-gen2"
gen3="$akar/build/native/svarac-gen3"
folder_uji="$akar/build/native/uji"
folder_sumber="$akar/tests/native"

if [[ ! -x "$gen2" || ! -x "$gen3" ]]; then
    "$akar/scripts/bangun-sendiri.sh"
fi

# Urutan daftar menentukan urutan laporan. Nilai adalah kode keluar harap.
daftar="besar bit fib kembali_penunjuk lompat loop2 pendek tunjuk"
declare -A harap=(
    [besar]=113
    [bit]=172
    [fib]=55
    [kembali_penunjuk]=9
    [lompat]=49
    [loop2]=36
    [pendek]=3
    [tunjuk]=71
)

mkdir -p "$folder_uji"
gagal=0
lulus=0

for nama in $daftar; do
    sumber="$folder_sumber/$nama.svr"
    prog2="$folder_uji/$nama-gen2"
    prog3="$folder_uji/$nama-gen3"
    kode_harap="${harap[$nama]}"

    if [[ ! -f "$sumber" ]]; then
        echo "GAGAL: $nama: sumber tidak ditemukan: $sumber" >&2
        gagal=$((gagal + 1))
        continue
    fi

    if ! "$gen2" "$sumber" -o "$prog2" 2>/dev/null; then
        echo "GAGAL: $nama: gen2 gagal mengompilasi" >&2
        gagal=$((gagal + 1))
        continue
    fi
    chmod +x "$prog2"

    if ! "$gen3" "$sumber" -o "$prog3" 2>/dev/null; then
        echo "GAGAL: $nama: gen3 gagal mengompilasi" >&2
        gagal=$((gagal + 1))
        continue
    fi
    chmod +x "$prog3"

    if ! cmp -s "$prog2" "$prog3"; then
        echo "GAGAL: $nama: biner gen2 dan gen3 berbeda" >&2
        gagal=$((gagal + 1))
        continue
    fi

    kode2=0
    "$prog2" || kode2=$?
    kode3=0
    "$prog3" || kode3=$?

    if [[ "$kode2" != "$kode_harap" || "$kode3" != "$kode_harap" ]]; then
        echo "GAGAL: $nama: kode keluar gen2=$kode2 gen3=$kode3, harap $kode_harap" >&2
        gagal=$((gagal + 1))
        continue
    fi

    echo "OK: $nama (kode keluar $kode_harap, gen2 == gen3)"
    lulus=$((lulus + 1))
done

echo "Uji native: $lulus lulus, $gagal gagal."

if [[ "$gagal" -ne 0 ]]; then
    exit 1
fi
