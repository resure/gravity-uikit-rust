#!/usr/bin/env bash
# Capture our gallery section and the matching Gravity Storybook story, then compose a
# side-by-side comparison image for review.
#
# Usage:
#   scripts/compare_component.sh <component> <light|dark> <storybook-story-id>
#
# Example:
#   scripts/compare_component.sh checkbox light components-inputs-checkbox--default
#
# Outputs:
#   reference/<component>/<story-id>--<theme>.png   (reference; reused if already captured)
#   /tmp/<component>--<theme>--ours.png             (our gallery section)
#   reference/compare/<component>--<theme>.png      (side-by-side montage)
#
# Requires the Gravity Storybook on http://localhost:7007 for the reference capture.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
COMPONENT="${1:?usage: compare_component.sh <component> <light|dark> <storybook-story-id>}"
THEME="${2:-light}"
STORY="${3:?missing storybook story id (see http://localhost:7007/index.json)}"

REF_DIR="$ROOT/reference/$COMPONENT"
REF="$REF_DIR/$STORY--$THEME.png"
OURS="/tmp/$COMPONENT--$THEME--ours.png"
OUT_DIR="$ROOT/reference/compare"
OUT="$OUT_DIR/$COMPONENT--$THEME.png"
mkdir -p "$REF_DIR" "$OUT_DIR"

if [ ! -f "$REF" ]; then
    (cd "$ROOT" && NODE_PATH=../uikit/node_modules node scripts/reference_shots.cjs "$REF_DIR" "$THEME" "$STORY")
fi

"$ROOT/scripts/capture.sh" "$OURS" --section "$COMPONENT" --theme "$THEME" --bare

PYTHON="${GRAVITY_PYTHON:-python3}"
"$PYTHON" "$ROOT/scripts/montage.py" "$OUT" "$REF" "$OURS" \
    --labels "Gravity UI (web, $THEME), $STORY" "GPUI port, section $COMPONENT"
echo "comparison: $OUT"
