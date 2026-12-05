#!/usr/bin/env bash
# Full repository verification: formatting, build, tests, docs, and the gallery screenshot matrix.
#
# Usage:
#   scripts/verify.sh            # format + check + tests + docs + capture every section (light+dark)
#   scripts/verify.sh --fast     # skip the screenshot matrix
#
# Screenshots land in /tmp/gravity-uikit-shots/<section>--<theme>.png by default; override with
# GRAVITY_SHOTS_DIR.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FAST=0
for argument in "$@"; do
    case "$argument" in
        --fast) FAST=1 ;;
        *) echo "unknown argument: $argument" >&2; exit 2 ;;
    esac
done

step() { printf '\n\033[1m== %s ==\033[0m\n' "$1"; }

cd "$ROOT"

step "cargo fmt --check"
cargo fmt --all -- --check

step "cargo check (library + gallery, all targets)"
cargo check -p gravity-uikit --all-targets
cargo check -p gravity-uikit-gallery

step "cargo test"
cargo test -p gravity-uikit

step "cargo doc"
cargo doc -p gravity-uikit --no-deps

step "theme generator is reproducible"
python3 scripts/generate_theme.py >/dev/null
git diff --exit-code -- crates/uikit/src/theme/tokens.rs

step "build the gallery"
cargo build --bin gallery

if [ "$FAST" = "0" ]; then
    SHOTS="${GRAVITY_SHOTS_DIR:-/tmp/gravity-uikit-shots}"
    step "capture every gallery section (light + dark) into $SHOTS"
    rm -rf "$SHOTS"
    mkdir -p "$SHOTS"
    scripts/capture_all.sh "$SHOTS"
    count=$(find "$SHOTS" -name '*.png' | wc -l | tr -d ' ')
    echo "captured $count screenshots"
fi

step "OK"
