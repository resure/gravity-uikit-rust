#!/usr/bin/env bash
# Screenshot the gallery window.
#
# Usage:
#   scripts/capture.sh OUT.png [--section <id>] [--theme light|dark] [--size 1200x820] [--bare]
#
# The script starts the gallery with a unique window title, waits for its window, and captures
# it with macOS `screencapture`. Requires Screen Recording permission for the terminal.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: capture.sh OUT.png [gallery args...]}"
shift || true

BIN="$ROOT/target/debug/gallery"
(cd "$ROOT" && cargo build --bin gallery -q)

TOOL=/tmp/gravity-window-id
if [ ! -x "$TOOL" ] || [ "$ROOT/scripts/window_id.swift" -nt "$TOOL" ]; then
    swiftc -O "$ROOT/scripts/window_id.swift" -o "$TOOL"
fi

TITLE="GRAVITY_CAPTURE_$$_${RANDOM}"
"$BIN" --title "$TITLE" "$@" >/tmp/gravity-capture.log 2>&1 &
PID=$!
trap 'kill "$PID" 2>/dev/null || true' EXIT

WID=""
for _ in $(seq 1 120); do
    if ! kill -0 "$PID" 2>/dev/null; then
        echo "gallery exited early; log:" >&2
        tail -20 /tmp/gravity-capture.log >&2
        exit 1
    fi
    WID="$("$TOOL" "$TITLE" 2>/dev/null || true)"
    [ -n "$WID" ] && break
    sleep 0.1
done

if [ -z "$WID" ]; then
    echo "window '$TITLE' not found" >&2
    exit 1
fi

# Give the first frame time to paint.
sleep 0.8
screencapture -x -o -l "$WID" "$OUT"
kill "$PID" 2>/dev/null || true
echo "captured $OUT"
