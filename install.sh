#!/bin/sh
# Svara installer — bootstrap from seed, build, test, then install.
#
# Usage:
#   ./install.sh [--prefix DIR] [--no-test] [--no-build] [--uninstall] [--help]
#   curl -fsSL https://raw.githubusercontent.com/nasyuwaikrima/svara/main/install.sh | sh
#
# Defaults:
#   PREFIX=$HOME/.local  ->  $PREFIX/bin/svarac, svara, and svara-fmt
#
# Notes:
#   - The compiler remains 100% native Svara (seed -> gen2 -> gen3).
#   - install.sh is the only bootstrap shell script allowed in the repo;
#     CI rejects other .sh files.
set -u

INSTALLER_VERSION="0.12.0"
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

Usage:
  ./install.sh [options]

Options:
  --prefix DIR     install directory (default: \$HOME/.local)
                   binaries are installed to DIR/bin/svarac and DIR/bin/svara
  --no-test        skip the test corpus (faster)
  --no-build       use an existing build/native/svarac-gen2
  --uninstall      remove svarac, svara, and svara-fmt from DIR/bin
  -h, --help       show this help
  --version        show installer version

Examples:
  ./install.sh
  ./install.sh --prefix "\$HOME/.svara"
  ./install.sh --no-test
  ./install.sh --uninstall

Remote install (requires git):
  curl -fsSL https://raw.githubusercontent.com/nasyuwaikrima/svara/main/install.sh | sh
  curl -fsSL .../install.sh | sh -s -- --prefix "\$HOME/.svara"
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix)
            [ $# -ge 2 ] || { echo "install.sh: --prefix requires an argument" >&2; exit 2; }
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
            echo "install.sh: unknown option: $1" >&2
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
        echo "OK: Svara removed from $BIN_DIR"
    else
        echo "No Svara installation found in $BIN_DIR"
    fi
    exit 0
fi

# --- 1. Locate the repo ------------------------------------------------------
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" 2>/dev/null && pwd || pwd)

if [ -f "$SCRIPT_DIR/seed/svarac" ] && [ -f "$SCRIPT_DIR/compiler/main.svr" ] && [ -f "$SCRIPT_DIR/compiler/modules/core.svr" ]; then
    ROOT="$SCRIPT_DIR"
else
    # Remote mode: clone the repo (installer is run via curl | sh).
    if ! command -v git >/dev/null 2>&1; then
        echo "install.sh: git is required for remote installation." >&2
        echo "Clone the repo manually and run ./install.sh from inside it." >&2
        exit 1
    fi
    SRC="${SVARA_SRC:-$HOME/.svara/src}"
    echo "Fetching Svara source ($REF) to $SRC ..."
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
    echo "install.sh: seed/svarac was not found or is not executable." >&2
    exit 1
fi

echo "Svara installer $INSTALLER_VERSION"
echo "  repo   : $ROOT"
echo "  prefix : $PREFIX"
echo ""

# --- 2. Build the bootstrap tool ---------------------------------------------
if [ ! -x ./bootstrap ] || [ tools/bootstrap.svr -nt ./bootstrap ]; then
    echo "[1/4] Compiling bootstrap tool with seed ..."
    ./seed/svarac tools/bootstrap.svr -o bootstrap || exit 1
    chmod 755 bootstrap || exit 1
else
    echo "[1/4] Bootstrap tool is ready."
fi

# --- 3. Build gen2/gen3 ------------------------------------------------------
if [ "$DO_BUILD" = 1 ]; then
    echo "[2/4] Bootstrap seed -> gen2 -> gen3 ..."
    ./bootstrap build || exit 1
else
    echo "[2/4] Skipping build (--no-build)."
    if [ ! -f build/native/svarac-gen2 ]; then
        echo "install.sh: build/native/svarac-gen2 does not exist; run without --no-build." >&2
        exit 1
    fi
    if [ -f build/native/svarac-gen3 ]; then
        if cmp -s build/native/svarac-gen2 build/native/svarac-gen3; then
            echo "      fixpoint OK: gen2 == gen3"
        else
            echo "install.sh: gen2 != gen3 (fixpoint failed)." >&2
            exit 1
        fi
    fi
fi

# --- 4. Test corpus ----------------------------------------------------------
if [ "$DO_TEST" = 1 ]; then
    echo "[3/4] Running test corpus ..."
    ./bootstrap test || exit 1
else
    echo "[3/4] Skipping tests (--no-test)."
fi

# --- 5. Install --------------------------------------------------------------
echo "[4/4] Installing svarac to $BIN_DIR ..."
./bootstrap install "$BIN_DIR" || exit 1

# Conservative formatter (tools/format.svr), compiled with gen2.
mkdir -p "$BIN_DIR" || exit 1
if [ -f tools/format.svr ] && [ -x build/native/svarac-gen2 ]; then
    echo "Installing svara-fmt to $BIN_DIR ..."
    ./build/native/svarac-gen2 tools/format.svr -o "$BIN_DIR/svara-fmt" || exit 1
    chmod 755 "$BIN_DIR/svara-fmt" || exit 1
fi

# `svara` CLI wrapper (convenience; the actual compiler is svarac).
mkdir -p "$BIN_DIR" || exit 1
cat > "$BIN_DIR/svara" <<'WRAPPER'
#!/bin/sh
# Svara CLI wrapper (generated from install.sh).
# The actual compiler is: svarac (native Svara).
set -u

SELF_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
SVARAC="$SELF_DIR/svarac"

if [ ! -x "$SVARAC" ]; then
    echo "svara: svarac was not found in $SELF_DIR" >&2
    exit 1
fi

usage() {
    cat <<EOF
Svara CLI

Usage:
  svara <file.svr> [args...]        compile and run
  svara run <file.svr> [args...]    compile and run
  svara build <file.svr> [-o <out>]
  svara check <file.svr>            compile without keeping the binary
  svara fmt [--check] <file.svr...> conservative format (whitespace outside literals/comments)
  svara test                        run the repo test corpus (needs source tree: ./bootstrap test)
  svara init <name>                 create a new project
  svara new <name>                  alias for init
  svara version                     compiler version
  svara help                        show this help

Note: the current compiler is Svara Core 0.12.0 (implemented native subset).
This wrapper is thin; other compiler options are forwarded to svarac.
EOF
}

run_file() {
    src="$1"
    shift
    if [ ! -f "$src" ]; then
        echo "svara: file not found: $src" >&2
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
            echo "svara: svara-fmt was not found in $SELF_DIR (reinstall Svara to get it)" >&2
            exit 1
        fi
        check=0
        if [ "$1" = "--check" ]; then
            check=1
            shift
            [ $# -ge 1 ] || { usage >&2; exit 2; }
        fi
        rc=0
        for f in "$@"; do
            if [ "$check" = 1 ]; then
                "$SELF_DIR/svara-fmt" --check "$f" || rc=$?
            else
                "$SELF_DIR/svara-fmt" "$f" || rc=$?
            fi
        done
        exit $rc
        ;;
    test)
        if [ -x ./bootstrap ] && [ -f ./tools/bootstrap.svr ]; then
            exec ./bootstrap test
        fi
        echo "svara: test mode needs the Svara source tree (./bootstrap test); for a single file use svara check/run" >&2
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
        if [ -e "$name/main.svr" ]; then
            echo "svara: $name/main.svr already exists" >&2
            exit 1
        fi
        cat > "$name/main.svr" <<'PROG'
fn main() -> i64 {
    print("Hello, Svara\n")
    return 0
}
PROG
        echo "Project created: $name/main.svr"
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

# --- 6. Verify ---------------------------------------------------------------
echo ""
if ! "$BIN_DIR/svarac" --version; then
    echo "install.sh: svarac verification failed." >&2
    exit 1
fi
if ! "$BIN_DIR/svara" version >/dev/null 2>&1; then
    echo "install.sh: svara wrapper verification failed." >&2
    exit 1
fi
if [ ! -x "$BIN_DIR/svara-fmt" ]; then
    echo "install.sh: svara-fmt verification failed." >&2
    exit 1
fi

if [ "$DO_TEST" = 1 ]; then
    TMPD="${TMPDIR:-/tmp}/svara-install-$$"
    rm -rf "$TMPD"
    if "$BIN_DIR/svara" init "$TMPD" >/dev/null 2>&1 && "$BIN_DIR/svara" run "$TMPD/main.svr" >/dev/null 2>&1 && "$BIN_DIR/svara" fmt --check "$TMPD/main.svr" >/dev/null 2>&1; then
        echo "OK: svara init/run/fmt smoke test"
    else
        rm -rf "$TMPD"
        echo "install.sh: wrapper smoke test failed." >&2
        exit 1
    fi
    rm -rf "$TMPD"
fi

if command -v sha256sum >/dev/null 2>&1; then
    echo "sha256(svarac): $(sha256sum "$BIN_DIR/svarac" | cut -d' ' -f1)"
fi

case ":$PATH:" in
    *":$BIN_DIR:"*)
        echo "PATH already includes $BIN_DIR"
        ;;
    *)
        echo ""
        echo "Add to PATH:"
        echo "  export PATH=\"$BIN_DIR:\$PATH\""
        echo "To make it permanent, add that line to ~/.profile, ~/.bashrc, or ~/.zshrc."
        ;;
esac

echo ""
echo "Done. Try:"
echo "  svara version"
echo "  svara init my-project"
echo "  svara run my-project/main.svr"
