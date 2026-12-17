#!/bin/sh
# Svara installer — bootstrap dari seed, build, uji, lalu pasang.
#
# Penggunaan:
#   ./install.sh [--prefix DIR] [--no-test] [--no-build] [--uninstall] [--help]
#   curl -fsSL https://raw.githubusercontent.com/nasyuwaikrima/svara/main/install.sh | sh
#
# Default:
#   PREFIX=$HOME/.local  ->  $PREFIX/bin/svarac dan $PREFIX/bin/svara
#
# Catatan:
#   - Compiler tetap 100% Svara native (seed -> gen2 -> gen3).
#   - install.sh adalah satu-satunya skrip shell bootstrap yang diizinkan;
#     CI menolak .sh lain di repo.
set -u

INSTALLER_VERSION="0.10.0"
DEFAULT_PREFIX="${SVARA_PREFIX:-$HOME/.local}"
PREFIX="$DEFAULT_PREFIX"
DO_TEST=1
DO_BUILD=1
DO_UNINSTALL=0
REPO_URL="${SVARA_REPO_URL:-https://github.com/nasyuwaikrima/svara.git}"
REF="${SVARA_VERSION:-main}"

usage() {
    cat <<EOF
Svara installer $INSTALLER_VERSION

Penggunaan:
  ./install.sh [opsi]

Opsi:
  --prefix DIR     folder instalasi (default: \$HOME/.local)
                   biner dipasang ke DIR/bin/svarac dan DIR/bin/svara
  --no-test        lewati corpus uji (lebih cepat)
  --no-build       pakai build/native/svarac-gen2 yang sudah ada
  --uninstall      hapus svarac dan svara dari DIR/bin
  -h, --help       tampilkan bantuan ini
  --version        tampilkan versi installer

Contoh:
  ./install.sh
  ./install.sh --prefix "\$HOME/.svara"
  ./install.sh --no-test
  ./install.sh --uninstall

Instalasi remote (butuh git):
  curl -fsSL https://raw.githubusercontent.com/nasyuwaikrima/svara/main/install.sh | sh
  curl -fsSL .../install.sh | sh -s -- --prefix "\$HOME/.svara"
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix)
            [ $# -ge 2 ] || { echo "install.sh: --prefix butuh argumen" >&2; exit 2; }
            PREFIX="$2"
            shift 2
            ;;
        --prefix=*)
            PREFIX="${1#--prefix=}"
            shift
            ;;
        --no-test)
            DO_TEST=0
            shift
            ;;
        --no-build)
            DO_BUILD=0
            shift
            ;;
        --uninstall)
            DO_UNINSTALL=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --version)
            echo "svara-installer $INSTALLER_VERSION"
            exit 0
            ;;
        *)
            echo "install.sh: opsi tidak dikenal: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

BIN_DIR="$PREFIX/bin"

if [ "$DO_UNINSTALL" = 1 ]; then
    removed=0
    for f in "$BIN_DIR/svarac" "$BIN_DIR/svara" "$BIN_DIR/svara-fmt"; do
        if [ -e "$f" ]; then
            rm -f "$f" && removed=1
        fi
    done
    if [ "$removed" = 1 ]; then
        echo "OK: Svara dihapus dari $BIN_DIR"
    else
        echo "Tidak ada instalasi Svara di $BIN_DIR"
    fi
    exit 0
fi

# --- 1. Temukan repo ---------------------------------------------------------
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" 2>/dev/null && pwd || pwd)

if [ -f "$SCRIPT_DIR/seed/svarac" ] && [ -f "$SCRIPT_DIR/compiler_native/utama.svr" ] && [ -f "$SCRIPT_DIR/compiler_native/modul/inti.svr" ]; then
    ROOT="$SCRIPT_DIR"
else
    # Mode remote: clone repo (installer dijalankan lewat curl | sh).
    if ! command -v git >/dev/null 2>&1; then
        echo "install.sh: git dibutuhkan untuk instalasi remote." >&2
        echo "Clone repo secara manual lalu jalankan ./install.sh dari dalam repo." >&2
        exit 1
    fi
    SRC="${SVARA_SRC:-$HOME/.svara/src}"
    echo "Mengambil sumber Svara ($REF) ke $SRC ..."
    if [ -d "$SRC/.git" ]; then
        git -C "$SRC" fetch --depth 1 origin "$REF" || exit 1
        git -C "$SRC" checkout -q FETCH_HEAD || exit 1
    else
        mkdir -p "$(dirname -- "$SRC")" || exit 1
        git clone --depth 1 --branch "$REF" "$REPO_URL" "$SRC" || exit 1
    fi
    ROOT="$SRC"
fi

cd "$ROOT" || exit 1

if [ ! -x seed/svarac ]; then
    echo "install.sh: seed/svarac tidak ditemukan atau tidak executable." >&2
    exit 1
fi

echo "Svara installer $INSTALLER_VERSION"
echo "  repo   : $ROOT"
echo "  prefix : $PREFIX"
echo ""

# --- 2. Bangun alat bootstrap ------------------------------------------------
if [ ! -x ./jalankan ] || [ ./alat/jalankan.svr -nt ./jalankan ]; then
    echo "[1/4] Mengompilasi alat bootstrap dengan seed ..."
    ./seed/svarac alat/jalankan.svr -o jalankan || exit 1
else
    echo "[1/4] Alat bootstrap sudah ada."
fi

# --- 3. Bangun gen2/gen3 -----------------------------------------------------
if [ "$DO_BUILD" = 1 ]; then
    echo "[2/4] Bootstrap seed -> gen2 -> gen3 ..."
    ./jalankan bangun || exit 1
else
    echo "[2/4] Lewati build (--no-build)."
    if [ ! -f build/native/svarac-gen2 ]; then
        echo "install.sh: build/native/svarac-gen2 tidak ada; jalankan tanpa --no-build." >&2
        exit 1
    fi
    if [ -f build/native/svarac-gen3 ]; then
        if cmp -s build/native/svarac-gen2 build/native/svarac-gen3; then
            echo "      fixpoint OK: gen2 == gen3"
        else
            echo "install.sh: gen2 != gen3 (fixpoint gagal)." >&2
            exit 1
        fi
    fi
fi

# --- 4. Uji corpus -----------------------------------------------------------
if [ "$DO_TEST" = 1 ]; then
    echo "[3/4] Menjalankan corpus uji ..."
    ./jalankan uji || exit 1
else
    echo "[3/4] Lewati uji (--no-test)."
fi

# --- 5. Pasang ---------------------------------------------------------------
echo "[4/4] Memasang svarac ke $BIN_DIR ..."
./jalankan pasang "$BIN_DIR" || exit 1

# Alat format konservatif (alat/format.svr), dikompilasi gen2 dari sumber.
mkdir -p "$BIN_DIR" || exit 1
if [ -f alat/format.svr ] && [ -x build/native/svarac-gen2 ]; then
    echo "Memasang svara-fmt ke $BIN_DIR ..."
    ./build/native/svarac-gen2 alat/format.svr -o "$BIN_DIR/svara-fmt" || exit 1
    chmod 755 "$BIN_DIR/svara-fmt" || exit 1
fi

# Wrapper CLI `svara` (kenyamanan; compiler tetap svarac).
mkdir -p "$BIN_DIR" || exit 1
cat > "$BIN_DIR/svara" <<'WRAPPER'
#!/bin/sh
# Svara CLI wrapper (dihasilkan oleh install.sh).
# Compiler sebenarnya: svarac (Svara native).
set -u

SELF_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
SVARAC="$SELF_DIR/svarac"

if [ ! -x "$SVARAC" ]; then
    echo "svara: svarac tidak ditemukan di $SELF_DIR" >&2
    exit 1
fi

usage() {
    cat <<EOF
Svara CLI

Penggunaan:
  svara <berkas.svr> [arg...]      kompilasi lalu jalankan
  svara run <berkas.svr> [arg...]  kompilasi lalu jalankan
  svara build <berkas.svr> [-o <keluaran>]
  svara check <berkas.svr>         kompilasi tanpa menyimpan biner
  svara fmt [--check] <berkas.svr...>  format konservatif (tab->spasi, spasi akhir baris, newline akhir)
  svara test                       jalankan corpus repo (butuh pohon sumber: ./jalankan uji)
  svara init <nama>                buat proyek baru
  svara new <nama>                 alias init
  svara version                    versi compiler
  svara help                       bantuan ini

Catatan: compiler saat ini adalah Svara Core 0.10.0 (subset native yang diimplementasikan).
Wrapper ini tipis; opsi compiler lain diteruskan ke svarac.
EOF
}

run_file() {
    src="$1"
    shift
    if [ ! -f "$src" ]; then
        echo "svara: berkas tidak ditemukan: $src" >&2
        exit 2
    fi
    out="${TMPDIR:-/tmp}/svara-run-$$"
    "$SVARAC" "$src" -o "$out" || exit $?
    "$out" "$@"
    rc=$?
    rm -f "$out"
    exit $rc
}

cmd="${1:-help}"
case "$cmd" in
    help|-h|--help)
        usage
        ;;
    version|--version|-V)
        exec "$SVARAC" --version
        ;;
    run)
        shift
        [ $# -ge 1 ] || { usage >&2; exit 2; }
        run_file "$@"
        ;;
    build)
        shift
        [ $# -ge 1 ] || { usage >&2; exit 2; }
        src="$1"
        shift
        has_o=0
        for a in "$@"; do
            [ "$a" = "-o" ] && has_o=1
        done
        if [ "$has_o" = 1 ]; then
            exec "$SVARAC" "$src" "$@"
        fi
        base="${src%.svr}"
        if [ "$base" = "$src" ]; then
            base="$src.out"
        fi
        exec "$SVARAC" "$src" -o "$base" "$@"
        ;;
    check)
        shift
        [ $# -ge 1 ] || { usage >&2; exit 2; }
        src="$1"
        out="${TMPDIR:-/tmp}/svara-check-$$"
        if "$SVARAC" "$src" -o "$out"; then
            rm -f "$out"
            echo "OK: $src"
        else
            rc=$?
            rm -f "$out"
            exit $rc
        fi
        ;;
    fmt)
        shift
        [ $# -ge 1 ] || { usage >&2; exit 2; }
        if [ ! -x "$SELF_DIR/svara-fmt" ]; then
            echo "svara: svara-fmt tidak ditemukan di $SELF_DIR (pasang ulang Svara untuk mendapatkannya)" >&2
            exit 1
        fi
        cek=0
        if [ "$1" = "--check" ]; then
            cek=1
            shift
            [ $# -ge 1 ] || { usage >&2; exit 2; }
        fi
        rc=0
        for f in "$@"; do
            if [ "$cek" = 1 ]; then
                "$SELF_DIR/svara-fmt" --check "$f" || rc=$?
            else
                "$SELF_DIR/svara-fmt" "$f" || rc=$?
            fi
        done
        exit $rc
        ;;
    test)
        if [ -x ./jalankan ] && [ -f ./alat/jalankan.svr ]; then
            exec ./jalankan uji
        fi
        echo "svara: mode test butuh pohon sumber Svara (./jalankan uji); untuk satu berkas pakai svara check/run" >&2
        exit 1
        ;;
    init|new)
        shift
        name="${1:-}"
        if [ -z "$name" ]; then
            usage >&2
            exit 2
        fi
        mkdir -p "$name" || exit $?
        if [ -e "$name/utama.svr" ]; then
            echo "svara: $name/utama.svr sudah ada" >&2
            exit 1
        fi
        cat > "$name/utama.svr" <<'PROG'
fn main() -> i64 {
    cetak("Halo, Svara\n")
    return 0
}
PROG
        echo "Proyek dibuat: $name/utama.svr"
        ;;
    *)
        if [ -f "$cmd" ]; then
            run_file "$@"
        else
            usage >&2
            exit 2
        fi
        ;;
esac
WRAPPER
chmod 755 "$BIN_DIR/svara"

# --- 6. Verifikasi -----------------------------------------------------------
echo ""
if ! "$BIN_DIR/svarac" --version; then
    echo "install.sh: verifikasi svarac gagal." >&2
    exit 1
fi
if ! "$BIN_DIR/svara" version >/dev/null 2>&1; then
    echo "install.sh: verifikasi wrapper svara gagal." >&2
    exit 1
fi
if [ ! -x "$BIN_DIR/svara-fmt" ]; then
    echo "install.sh: verifikasi svara-fmt gagal." >&2
    exit 1
fi

if [ "$DO_TEST" = 1 ]; then
    TMPD="${TMPDIR:-/tmp}/svara-install-$$"
    rm -rf "$TMPD"
    if "$BIN_DIR/svara" init "$TMPD" >/dev/null 2>&1 && "$BIN_DIR/svara" run "$TMPD/utama.svr" >/dev/null 2>&1 && "$BIN_DIR/svara" fmt --check "$TMPD/utama.svr" >/dev/null 2>&1; then
        echo "OK: smoke test svara init/run/fmt"
    else
        rm -rf "$TMPD"
        echo "install.sh: smoke test wrapper gagal." >&2
        exit 1
    fi
    rm -rf "$TMPD"
fi

if command -v sha256sum >/dev/null 2>&1; then
    echo "sha256(svarac): $(sha256sum "$BIN_DIR/svarac" | cut -d' ' -f1)"
fi

case ":$PATH:" in
    *":$BIN_DIR:"*)
        echo "PATH sudah mencakup $BIN_DIR"
        ;;
    *)
        echo ""
        echo "Tambahkan ke PATH:"
        echo "  export PATH=\"$BIN_DIR:\$PATH\""
        echo "Untuk permanen, tambahkan baris itu ke ~/.profile, ~/.bashrc, atau ~/.zshrc."
        ;;
esac

echo ""
echo "Selesai. Coba:"
echo "  svara version"
echo "  svara init proyek-saya"
echo "  svara run proyek-saya/utama.svr"
