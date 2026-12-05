#!/usr/bin/env bash
# Capture every gallery section in light and dark themes.
#
# Usage:
#   scripts/capture_all.sh OUTDIR [--themes light,dark] [--sections a,b,c]
#
# Sections are taken from `cargo run -p gravity-uikit-gallery -- --list`. Each capture launches
# the gallery, waits for its window and screenshots it (macOS `screencapture`).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: capture_all.sh OUTDIR [--themes light,dark] [--sections a,b]}"
shift || true

THEMES="light,dark"
SECTIONS=""
while [ $# -gt 0 ]; do
    case "$1" in
        --themes) THEMES="$2"; shift 2 ;;
        --sections) SECTIONS="$2"; shift 2 ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done

mkdir -p "$OUT"
(cd "$ROOT" && cargo build --bin gallery -q)

if [ -n "$SECTIONS" ]; then
    IDS=$(printf '%s' "$SECTIONS" | tr ',' ' ')
else
    IDS=$("$ROOT/target/debug/gallery" --list)
fi

for theme in $(printf '%s' "$THEMES" | tr ',' ' '); do
    for section in $IDS; do
        out="$OUT/$section--$theme.png"
        if [ -f "$out" ]; then
            continue
        fi
        "$ROOT/scripts/capture.sh" "$out" --section "$section" --theme "$theme" --bare
    done
done

echo "screenshots in $OUT"
