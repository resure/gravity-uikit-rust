#!/usr/bin/env bash
# Screenshot the gallery window.
#
# Usage:
#   scripts/capture.sh OUT.png [--render] [--section <id>] [--theme light|dark] [--size 1200x820] [--bare]
#
# Default capture requires macOS Screen Recording permission. --render uses GPUI directly.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${1:?usage: capture.sh OUT.png [--render] [gallery args...]}"
shift || true

BIN="$ROOT/target/debug/gallery"
if [ "${1:-}" = "--render" ]; then
    shift
    (cd "$ROOT" && cargo build --bin gallery --features native-capture -q)
    GRAVITY_NO_FOCUS=1 "$BIN" --render "$OUT" "$@"
    exit 0
fi

# Only rebuild when the binary is missing or older than the newest source/manifest file; agents
# capture many sections per minute and a full `cargo build` check is surprisingly expensive.
needs_build=0
if [ ! -x "$BIN" ]; then
    needs_build=1
elif [ -n "$(find "$ROOT/crates" "$ROOT/Cargo.toml" "$ROOT/Cargo.lock" -newer "$BIN" \( -name '*.rs' -o -name 'Cargo.toml' -o -name 'Cargo.lock' \) 2>/dev/null | head -1)" ]; then
    needs_build=1
fi
if [ "$needs_build" = "1" ]; then
    (cd "$ROOT" && cargo build --bin gallery -q)
fi

TOOL=/tmp/gravity-window-id
if [ ! -x "$TOOL" ] || [ "$ROOT/scripts/window_id.swift" -nt "$TOOL" ]; then
    swiftc -O "$ROOT/scripts/window_id.swift" -o "$TOOL"
fi

TITLE="GRAVITY_CAPTURE_$$_${RANDOM}"
# Never steal focus from the user's editor while capturing.
GRAVITY_NO_FOCUS="${GRAVITY_NO_FOCUS:-1}" "$BIN" --title "$TITLE" "$@" >/tmp/gravity-capture.log 2>&1 &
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
