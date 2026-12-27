#!/bin/sh
# Render the 540 s feature cut in resumable chunks.
# Usage: render-feature.sh <frames_dir> [width height]
# Defaults 1920x1080. Re-running skips existing frames (the binary
# checks out_path.exists()), so interrupts and machine-hopping are
# safe: frame N is a pure function of N everywhere.
set -eu
FRAMES_DIR=${1:-titan-feature-frames}
W=${2:-1920}
H=${3:-1080}
BIN=${BIN:-./target/release/sharpedge-blackforge}
mkdir -p "$FRAMES_DIR"
for START in 0 2700 5400 8100 10800 13500; do
  echo "== chunk start=$START count=2700 ${W}x${H}"
  "$BIN" --titan-feature --frames-dir "$FRAMES_DIR" \
    --checkpoint "$FRAMES_DIR/checkpoint.json" \
    --start-frame "$START" --max-frames 2700 \
    --width "$W" --height "$H"
done
echo "done: $(ls "$FRAMES_DIR"/frame_*.png 2>/dev/null | wc -l) frames in $FRAMES_DIR"
echo "encode with: scripts/encode.sh $FRAMES_DIR titan-feature.mp4 16200 30"
