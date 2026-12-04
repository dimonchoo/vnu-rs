#!/usr/bin/env bash
# Build target/release/vnu with profile-guided optimization (PGO).
#
#   1. build an instrumented vnu (-Cprofile-generate) in target/pgo-gen
#   2. run it over the training corpora to collect .profraw files
#   3. merge them with llvm-profdata into target/pgo-data/merged.profdata
#   4. rebuild target/release/vnu with -Cprofile-use
#
# Training corpora: the in-repo oracle corpus, the upstream W3C tests
# (VNU_UPSTREAM_TESTS) and any extra directories in PGO_TRAIN_DIRS
# (space-separated, e.g. a folder of real pages). Profiles are build output,
# kept under target/ and never committed.
#
# Needs llvm-profdata: `rustup component add llvm-tools-preview`, or set
# LLVM_PROFDATA. A plain `cargo build --release` does not use any of this.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

CARGO="${CARGO:-cargo}"
HOST="$(rustc -vV | sed -n 's/^host: //p')"
GEN_DIR="$ROOT/target/pgo-gen"
DATA_DIR="$ROOT/target/pgo-data"
PROFDATA="$DATA_DIR/merged.profdata"

LLVM_PROFDATA="${LLVM_PROFDATA:-$(rustc --print sysroot)/lib/rustlib/$HOST/bin/llvm-profdata}"
if [ ! -x "$LLVM_PROFDATA" ]; then
    echo "llvm-profdata not found at $LLVM_PROFDATA" >&2
    echo "Run 'rustup component add llvm-tools-preview' or set LLVM_PROFDATA." >&2
    exit 1
fi

TRAIN_DIRS=("$ROOT/crates/vnu-oracle/corpus" "$ROOT/crates/vnu-oracle/corpus-css")
if [ -n "${VNU_UPSTREAM_TESTS:-}" ]; then
    if [ ! -d "$VNU_UPSTREAM_TESTS" ]; then
        echo "VNU_UPSTREAM_TESTS is not a directory: $VNU_UPSTREAM_TESTS" >&2
        exit 1
    fi
    TRAIN_DIRS+=("$VNU_UPSTREAM_TESTS")
else
    echo "warning: VNU_UPSTREAM_TESTS not set; training without the upstream tests" >&2
fi
for dir in ${PGO_TRAIN_DIRS:-}; do
    if [ ! -d "$dir" ]; then
        echo "PGO_TRAIN_DIRS entry is not a directory: $dir" >&2
        exit 1
    fi
    TRAIN_DIRS+=("$dir")
done

# --config appends to the rustflags in .cargo/config.toml; RUSTFLAGS would
# replace them.
build() {
    "$CARGO" build --release -p vnu-cli --bin vnu --config "target.$HOST.rustflags=['$1']" "${@:2}"
}

echo "==> instrumented build"
rm -rf "$DATA_DIR"
mkdir -p "$DATA_DIR"
build "-Cprofile-generate=$DATA_DIR" --target-dir "$GEN_DIR"

echo "==> training on: ${TRAIN_DIRS[*]}"
VNU_GEN="$GEN_DIR/release/vnu"
for dir in "${TRAIN_DIRS[@]}"; do
    # One process per kind of input: HTML/XHTML, SVG and CSS take different
    # checker paths. Output is discarded; only the profile counters matter.
    for kind in --skip-non-html --skip-non-svg --skip-non-css; do
        "$VNU_GEN" --exit-zero-always --format json "$kind" "$dir" >/dev/null 2>&1
    done
done
# Per-process start-up work (option parsing, schema and table set-up) also
# runs once for every page in CLI use; profile it as a single-page run.
for _ in 1 2 3 4 5; do
    echo '<!doctype html><html lang=en><title>t</title>' |
        "$VNU_GEN" --exit-zero-always --format json - >/dev/null 2>&1
done

echo "==> merging profiles"
"$LLVM_PROFDATA" merge -o "$PROFDATA" "$DATA_DIR"/*.profraw

echo "==> optimized build"
build "-Cprofile-use=$PROFDATA"
echo "built $ROOT/target/release/vnu with $PROFDATA"
