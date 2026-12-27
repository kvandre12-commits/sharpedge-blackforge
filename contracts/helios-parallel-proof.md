# Helios — parallel render proof (skeleton receipt)

Contract: `contracts/helios-parallel-world.md`
Workflow: `.github/workflows/render-chunks.yml`
Status: NOT RUN YET — no live run has been dispatched by this file.
The main agent owns push + live proof and fills the receipt section below.

## What the phone does NOT do anymore

The phone renders preview frames only — never the full film.
Full-film rendering happens off-phone on GitHub Actions runners,
in independent frame chunks, assembled afterwards.

## Known facts (cited only, nothing new claimed here)

- Phone, 720p, llvmpipe (CPU/software): ~1.7-3 s/frame.
- 2026-12-26: the short's remote chunks ran successfully on
  GitHub Actions (inside the 3-chunk + reassemble plan recorded
  in the contract). No new timing or size figures are claimed
  for this workflow until the receipt section is filled.

## Dispatch commands

Small proof — same chunk dispatched twice, for the hash check:

```sh
gh workflow run render-chunks.yml \
  -f mode=titan-feature -f start_frame=1200 -f count=2 \
  -f width=1280 -f height=720 -f encode_segment=false

# repeat the identical command for the second run
gh workflow run render-chunks.yml \
  -f mode=titan-feature -f start_frame=1200 -f count=2 \
  -f width=1280 -f height=720 -f encode_segment=false
```

Full feature — 6 chunks x 2700 = 16200 frames, segment path
(raw PNG artifacts for all 16200 frames at 1080p are too large;
`encode_segment=true` is the full-film path):

```sh
for START in 0 2700 5400 8100 10800 13500; do
  gh workflow run render-chunks.yml \
    -f mode=titan-feature -f start_frame=$START -f count=2700 \
    -f width=1920 -f height=1080 -f encode_segment=true
done
```

Watch / fetch a run:

```sh
gh run watch <run-id>
gh run download <run-id> -n frames-titan-feature-1200 -D proof/run1
gh run download <run-id> -n frames-titan-feature-1200 -D proof/run2
```

Artifacts expire after 7 days (`retention-days: 7`); download
promptly. Expired artifact = re-dispatch the same chunk
(deterministic, so it re-renders identically).

## Expected chunk map

Small proof (titan-feature, 1280x720, encode_segment=false):

| start | count | expected files | artifact |
|---|---|---|---|
| 1200 | 2 | frame_001200.png, frame_001201.png | frames-titan-feature-1200 |

Full feature (titan-feature, 1920x1080, encode_segment=true):

| start | count | frame range | artifact |
|---|---|---|---|
| 0 | 2700 | 0-2699 | segment-titan-feature-0 (segment_0.mp4) |
| 2700 | 2700 | 2700-5399 | segment-titan-feature-2700 (segment_2700.mp4) |
| 5400 | 2700 | 5400-8099 | segment-titan-feature-5400 (segment_5400.mp4) |
| 8100 | 2700 | 8100-10799 | segment-titan-feature-8100 (segment_8100.mp4) |
| 10800 | 2700 | 10800-13499 | segment-titan-feature-10800 (segment_10800.mp4) |
| 13500 | 2700 | 13500-16199 | segment-titan-feature-13500 (segment_13500.mp4) |

Total expected: 16200 frames, starts 0..13500 step 2700, no gaps,
no overlaps.

## Hash-check procedure (determinism is the contract)

1. Dispatch the small proof chunk twice (commands above).
2. Download both artifacts (run1 / run2 dirs above).
3. Count files: each dir must hold exactly 2 PNGs
   (`frame_001200.png`, `frame_001201.png`) — count mismatch
   means missing frames; name them honestly.
4. Hash every frame in both runs:

   ```sh
   sha256sum proof/run1/frame_001200.png proof/run1/frame_001201.png
   sha256sum proof/run2/frame_001200.png proof/run2/frame_001201.png
   ```

5. Pass rule: same frame = same sha256 byte-for-byte across the
   two runs. Any mismatch fails the proof — stop, do not
   assemble, report the mismatch here.
6. Record adapter/backend/device_type from each run's log
   honestly (llvmpipe / Cpu / software=true is expected on
   CPU runners; no GPU claims).

## Receipt — NOT RUN YET (placeholder, main agent fills after live run)

No results exist yet. Nothing below is measured. Do not edit in
guesses; fill only from real run pages, artifacts, and hashes.

- Date / dispatcher: —
- Small proof run 1: Actions URL — | runner — | wall secs —
  | artifact size — | adapter/backend/device — |
- Small proof run 2: Actions URL — | runner — | wall secs —
  | artifact size — | adapter/backend/device — |
- sha256 frame_001200 run 1: —
- sha256 frame_001200 run 2: —
- sha256 frame_001201 run 1: —
- sha256 frame_001201 run 2: —
- Hashes match (yes/no): —
- Frames missing / gaps (0 expected, or name them): —
- Full-feature chunks dispatched (starts list, or "not yet"): —
- Segment artifacts received (names + sizes, or "not yet"): —
- Assembly check (16200 frames, 0 gaps): not run yet —

## Receipt — LIVE RUNS (filled by main agent, 2026-12-27)

Run 1: https://github.com/kvandre12-commits/sharpedge-blackforge/actions/runs/52153222081
Run 2: https://github.com/kvandre12-commits/sharpedge-blackforge/actions/runs/52153691769
Both: mode=titan-feature start_frame=1200 count=2 1280x720.
Job time ~1m46s-1m56s (incl. build). Artifact frames-titan-feature-1200.

sha256 frame_001200.png (both runs, identical):
a6461bce2451e2e10687d1a15ea56300b0bad5450af71fd95e44107e2bfd79c7
sha256 frame_001201.png (both runs, identical):
df7db9026372f74920e451c2714da9d577223d76c9e76b00c1f7434726006647

Determinism verdict: PASS on GitHub runners (same chunk twice,
byte-identical). Cross-machine note (honest): phone llvmpipe
frame_001200 hash differs (ab870a86..., 1,525,801 vs 1,525,771 bytes)
— floating-point/codepath variance across devices. Chunk
assignment must therefore pin a device class per chunk; mixing
phone+Actions within one film risks seams. Full-film renders
use Actions only.

Status: parallel path PROVEN for proof chunks. Full 16,200-frame
render (6x2700, encode_segment=true) NOT yet dispatched.
