#!/usr/bin/env bash
# Capture every gallery section in light and dark themes.
#
# Usage:
#   scripts/capture_all.sh OUTDIR [--render] [--themes light,dark] [--sections a,b,c]
#
# Default capture requires macOS Screen Recording permission. --render uses GPUI directly.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: capture_all.sh OUTDIR [--render] [--themes light,dark] [--sections a,b]}"
shift || true

THEMES="light,dark"
SECTIONS=""
RENDER=0
while [ $# -gt 0 ]; do
    case "$1" in
        --render) RENDER=1; shift ;;
        --themes) THEMES="$2"; shift 2 ;;
        --sections) SECTIONS="$2"; shift 2 ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done

mkdir -p "$OUT"
BIN="$ROOT/target/debug/gallery"
if [ "$RENDER" = 1 ]; then
    (cd "$ROOT" && cargo build --bin gallery --features native-capture -q)
else
    (cd "$ROOT" && cargo build --bin gallery -q)
fi

if [ -n "$SECTIONS" ]; then
    IDS=$(printf '%s' "$SECTIONS" | tr ',' ' ')
else
    IDS=$("$BIN" --list)
fi

for theme in $(printf '%s' "$THEMES" | tr ',' ' '); do
    for section in $IDS; do
        out="$OUT/$section--$theme.png"
        if [ -f "$out" ]; then
            continue
        fi
        args=(--section "$section" --theme "$theme" --bare)
        if [ "$RENDER" = 1 ]; then
            GRAVITY_NO_FOCUS=1 "$BIN" --render "$out" "${args[@]}"
        else
            "$ROOT/scripts/capture.sh" "$out" "${args[@]}"
        fi
    done
done

echo "screenshots in $OUT"
