#!/bin/sh
# Encode rendered Titan frames -> MP4 (H.264 / yuv420p / faststart).
# Usage: encode.sh <frames_dir> <output.mp4> [max_frames] [fps]
#   frames are frame_000000.png .. at fixed dt (30 fps short/feature,
#   60 fps hall tour — pass fps accordingly).
set -eu
FRAMES_DIR=${1:?frames_dir required}
OUT=${2:?output required}
MAXF=${3:-2250}
FPS=${4:-30}
mkdir -p "$(dirname "$OUT")"
ffmpeg -hide_banner -loglevel warning -stats \
  -framerate "$FPS" -i "$FRAMES_DIR/frame_%06d.png" \
  -frames:v "$MAXF" \
  -c:v libx264 -preset medium -crf 17 \
  -pix_fmt yuv420p -r "$FPS" \
  -movflags +faststart \
  -y "$OUT"
ffprobe -hide_banner "$OUT" 2>&1 | grep -E "Duration|Stream" || true
ls -lh "$OUT"
