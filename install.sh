#!/usr/bin/env bash
#
# Installer Svara.
#
# Contoh:
#   ./install.sh
#   ./install.sh --prefix "$HOME/.local"
#   ./install.sh --prefix /usr/local
#   ./install.sh --uninstall
#
set -euo pipefail

readonly NAMA="svarac"
readonly ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

PREFIX="${PREFIX:-$HOME/.local}"
BIN_DIR=""
MODE="install"
UBAH_PATH=1
PAKSA_BUILD=0
SENYAP=0

if [[ -t 1 ]]; then
    BOLD=$'\033[1m'
    DIM=$'\033[2m'
    HIJAU=$'\033[32m'
    KUNING=$'\033[33m'
    MERAH=$'\033[31m'
    RESET=$'\033[0m'
else
    BOLD=""
    DIM=""
    HIJAU=""
    KUNING=""
    MERAH=""
    RESET=""
fi

info() {
    if [[ $SENYAP -eq 0 ]]; then
        printf '%s\n' "$*"
    fi
}

sukses() {
    if [[ $SENYAP -eq 0 ]]; then
        printf '%s✓%s %s\n' "$HIJAU" "$RESET" "$*"
    fi
}

peringatan() {
    printf '%s!%s %s\n' "$KUNING" "$RESET" "$*" >&2
}

gagal() {
    printf '%sGalat:%s %s\n' "$MERAH" "$RESET" "$*" >&2
    exit 1
}

bantuan() {
    cat <<'EOF'
Svara installer

Penggunaan:
  ./install.sh [opsi]

Opsi:
  --prefix <folder>    Folder instalasi; biner masuk ke <folder>/bin
                       (default: ~/.local)
  --bin-dir <folder>   Tentukan folder biner langsung
  --build              Bangun ulang lewat scripts/bangun-sendiri.sh
  --no-path            Jangan ubah profil shell
  --uninstall          Hapus biner dan blok PATH milik Svara
  --quiet, -q          Output ringkas
  -h, --help           Tampilkan bantuan ini

Contoh:
  ./install.sh
  ./install.sh --prefix "$HOME/.local"
  ./install.sh --prefix /usr/local
  make install
  make install PREFIX=/usr/local

Setelah terpasang, `svarac` bisa dipanggil dari folder mana pun.
EOF
}

perluas_tilde() {
    case "$1" in
        "~") printf '%s' "$HOME" ;;
        "~/"*) printf '%s/%s' "$HOME" "${1#\~/}" ;;
        *) printf '%s' "$1" ;;
    esac
}

tentukan_profil() {
    case "${SHELL:-}" in
        */zsh) printf '%s' "$HOME/.zshrc" ;;
        */bash) printf '%s' "$HOME/.bashrc" ;;
        *) printf '%s' "$HOME/.profile" ;;
    esac
}

tambah_blok_path() {
    local profil="$1"
    local folder="$2"
    local folder_aman="${folder//\"/\\\"}"

    [[ -f "$profil" ]] || touch "$profil"
    if grep -q '^# >>> svara >>>$' "$profil"; then
        return 0
    fi

    {
        printf '\n# >>> svara >>>\n'
        printf 'export PATH="%s:$PATH"\n' "$folder_aman"
        printf '# <<< svara <<<\n'
    } >>"$profil"
}

hapus_blok_path() {
    local profil="$1"

    [[ -f "$profil" ]] || return 0
    grep -q '^# >>> svara >>>$' "$profil" || return 0

    local sementara
    sementara="$(mktemp "${profil}.svara.XXXXXX")"
    awk '
        /^# >>> svara >>>$/ { lewati = 1; next }
        /^# <<< svara <<<$/ { lewati = 0; next }
        !lewati { print }
    ' "$profil" >"$sementara"
    mv "$sementara" "$profil"
}

pasang_biner() {
    local sumber="$1"
    local tujuan="$2"

    if [[ -w "$BIN_DIR" ]]; then
        if command -v install >/dev/null 2>&1; then
            install -m 0755 "$sumber" "$tujuan"
        else
            cp -f "$sumber" "$tujuan"
            chmod 0755 "$tujuan"
        fi
        return 0
    fi

    command -v sudo >/dev/null 2>&1 ||
        gagal "folder '$BIN_DIR' tidak bisa ditulis dan sudo tidak tersedia"

    if command -v install >/dev/null 2>&1; then
        sudo install -m 0755 "$sumber" "$tujuan"
    else
        sudo cp -f "$sumber" "$tujuan"
        sudo chmod 0755 "$tujuan"
    fi
}

sementara_hapus_biner() {
    local tujuan="$1"

    if [[ -w "$tujuan" || -w "$(dirname "$tujuan")" ]]; then
        rm -f "$tujuan"
    else
        command -v sudo >/dev/null 2>&1 ||
            gagal "tidak bisa menghapus '$tujuan' dan sudo tidak tersedia"
        sudo rm -f "$tujuan"
    fi
}

# ---------------------------------------------------------------------------
# Argumen
# ---------------------------------------------------------------------------

while [[ $# -gt 0 ]]; do
    case "$1" in
        --prefix)
            [[ $# -ge 2 && -n "$2" ]] || gagal "opsi --prefix membutuhkan folder"
            PREFIX="$2"
            shift 2
            ;;
        --prefix=*)
            PREFIX="${1#*=}"
            [[ -n "$PREFIX" ]] || gagal "opsi --prefix membutuhkan folder"
            shift
            ;;
        --bin-dir)
            [[ $# -ge 2 && -n "$2" ]] || gagal "opsi --bin-dir membutuhkan folder"
            BIN_DIR="$2"
            shift 2
            ;;
        --bin-dir=*)
            BIN_DIR="${1#*=}"
            [[ -n "$BIN_DIR" ]] || gagal "opsi --bin-dir membutuhkan folder"
            shift
            ;;
        --build)
            PAKSA_BUILD=1
            shift
            ;;
        --no-path)
            UBAH_PATH=0
            shift
            ;;
        --uninstall | --hapus)
            MODE="uninstall"
            shift
            ;;
        --quiet | -q)
            SENYAP=1
            shift
            ;;
        -h | --help)
            bantuan
            exit 0
            ;;
        *)
            gagal "opsi tidak dikenal: $1 (coba ./install.sh --help)"
            ;;
    esac
done

PREFIX="$(perluas_tilde "$PREFIX")"
[[ -n "$BIN_DIR" ]] && BIN_DIR="$(perluas_tilde "$BIN_DIR")"

if [[ -z "$BIN_DIR" ]]; then
    BIN_DIR="$PREFIX/bin"
fi

if [[ "$PREFIX" != "/" ]]; then
    PREFIX="${PREFIX%/}"
    BIN_DIR="${BIN_DIR%/}"
fi

TARGET="$BIN_DIR/$NAMA"
PROFIL="$(tentukan_profil)"

# ---------------------------------------------------------------------------
# Uninstall
# ---------------------------------------------------------------------------

if [[ "$MODE" == "uninstall" ]]; then
    if [[ -e "$TARGET" ]]; then
        sementara_hapus_biner "$TARGET"
        sukses "Biner dihapus: $TARGET"
    else
        peringatan "Tidak ada biner di $TARGET"
    fi

    if [[ $UBAH_PATH -eq 1 ]]; then
        hapus_blok_path "$PROFIL"
        info "Blok PATH dibersihkan dari $PROFIL (jika ada)."
    fi

    info ""
    info "Svara sudah dihapus dari folder tersebut."
    exit 0
fi

# ---------------------------------------------------------------------------
# Build
# ---------------------------------------------------------------------------

[[ -f "$ROOT/compiler_native/utama.svr" && -x "$ROOT/seed/svarac" ]] ||
    gagal "install.sh harus dijalankan dari dalam repo Svara (seed/svarac atau compiler_native/utama.svr tidak ditemukan)"

SUMBER="$ROOT/build/native/svarac-gen2"

if [[ $PAKSA_BUILD -eq 1 || ! -x "$SUMBER" ]]; then
    info "${BOLD}Membangun Svara (bootstrap dari seed)...${RESET}"
    if [[ $SENYAP -eq 1 ]]; then
        (cd "$ROOT" && ./scripts/bangun-sendiri.sh >/dev/null)
    else
        (cd "$ROOT" && ./scripts/bangun-sendiri.sh)
    fi
fi

[[ -x "$SUMBER" ]] || gagal "biner hasil build tidak ditemukan di $SUMBER"
if "$SUMBER" >/dev/null 2>&1; then
    gagal "biner hasil build tidak bisa dijalankan"
fi
VERSI_BINER="svarac self-hosted"

# ---------------------------------------------------------------------------
# Install
# ---------------------------------------------------------------------------

info "${BOLD}Svara installer${RESET}"
info "  ${DIM}versi   :${RESET} $VERSI_BINER"
info "  ${DIM}sumber  :${RESET} $SUMBER"
info "  ${DIM}tujuan  :${RESET} $TARGET"
info "  ${DIM}shell   :${RESET} ${SHELL:-tidak diketahui}"
info ""

info "Memasang biner..."
mkdir -p "$BIN_DIR" 2>/dev/null || {
    command -v sudo >/dev/null 2>&1 ||
        gagal "tidak bisa membuat folder '$BIN_DIR' dan sudo tidak tersedia"
    sudo mkdir -p "$BIN_DIR"
}
pasang_biner "$SUMBER" "$TARGET"
sukses "Biner dipasang"

# ---------------------------------------------------------------------------
# PATH
# ---------------------------------------------------------------------------

SUDAH_DI_PATH=0
case ":$PATH:" in
    *":$BIN_DIR:"*) SUDAH_DI_PATH=1 ;;
esac

if [[ $SUDAH_DI_PATH -eq 0 ]]; then
    if [[ $UBAH_PATH -eq 1 ]]; then
        tambah_blok_path "$PROFIL" "$BIN_DIR"
        sukses "PATH ditambahkan ke $PROFIL"
        info "  Jalankan: ${BOLD}source \"$PROFIL\"${RESET}"
        info "  atau buka terminal baru."
    else
        peringatan "Folder $BIN_DIR belum ada di PATH."
        info "  Tambahkan manual:"
        info "    export PATH=\"$BIN_DIR:\$PATH\""
    fi
else
    sukses "Folder sudah ada di PATH"
fi

# ---------------------------------------------------------------------------
# Verifikasi
# ---------------------------------------------------------------------------

kode_terpasang=0
"$TARGET" >/dev/null 2>&1 || kode_terpasang=$?
if [[ $kode_terpasang -eq 2 ]]; then
    sukses "Verifikasi berhasil: biner terpasang bisa dijalankan"
else
    gagal "biner terpasang tidak memberi kode galat yang diharapkan (didapat $kode_terpasang)"
fi

info ""
info "${BOLD}Selesai.${RESET} Coba:"
info "  svarac tests/native/fib.svr -o fib"
info "  ./fib"
