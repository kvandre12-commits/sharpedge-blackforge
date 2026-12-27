# Verifier integrity audit v4
Repo: sharpedge-blackforge-clean
Date (UTC): 2026-12-27T22:27:37Z
Method: ffprobe (header + counted frames), sha256sum, git, gh api.
No dispatch. No commit. No push. No deletes.

## Summary
1. Media probe: PASS (path note below)
2. Hashes: PASS
3. Git + remote: PASS
4. Storage + recovery: PASS
5. Determinism: PASS (pin device class)
Overall: PASS with notes.

## 1. ffprobe animatic + segments - PASS
Animatic: animatic/titan-feature-animatic-480p.mp4
- 854x480, h264 High, yuv420p, 30 fps
- duration 540.000000 s (00:09:00.00)
- header nb_frames 16200, counted nb_read_frames 16200
- size 285025345 bytes (271.8 MiB), bitrate 4222597 b/s

Segments (expect 2700 each, 16200 total: met):
Path note: brief glob animatic/segments/*/segment_*.mp4 matches 0.
Actual files sit one level deeper:
animatic/segments/<run-id>/segment-titan-feature-<start>/segment_<start>.mp4
- segment_0.mp4: 854x480, 30 fps, 90.0 s, counted 2700
- segment_2700.mp4: 854x480, 30 fps, 90.0 s, counted 2700
- segment_5400.mp4: 854x480, 30 fps, 90.0 s, counted 2700
- segment_8100.mp4: 854x480, 30 fps, 90.0 s, counted 2700
- segment_10800.mp4: 854x480, 30 fps, 90.0 s, counted 2700
- segment_13500.mp4: 854x480, 30 fps, 90.0 s, counted 2700
Total counted: 6 x 2700 = 16200. Matches animatic.
Segments bytes sum: 285026863 (271.8 MiB).

## 2. sha256sum - PASS
5a29195a33c174a9efe939f0ceb1a41afa0c165f6496c60cd9302362bd66c15c  animatic/titan-feature-animatic-480p.mp4
a19240a32ae89150c61a544a7926c01b80056ab2fa33e08dff80a336542d8d22  animatic/contact-sheet.png
2fc5df8cb6315de7d229d341255ddfeebed5cec3f77c624ff3b9e658d35450d7  animatic/segments/52174517941/segment-titan-feature-0/segment_0.mp4
57b574c3a97a19c4ebdb0befd5dd7d2cdfee3b71c5e67ad8e6621af75465c051  animatic/segments/52174521840/segment-titan-feature-2700/segment_2700.mp4
fc1ebe7f1d2aadb8e1eb34d1c1584b9f6db6da61db33f4be6f6390fea378bf52  animatic/segments/52174525450/segment-titan-feature-5400/segment_5400.mp4
b599173e0093d27a2694b51ee298dcd0ca721c2b760b340cf65294cd1bee3d78  animatic/segments/52174528580/segment-titan-feature-8100/segment_8100.mp4
934becebc4ca2c94af290ad78c9313eb0eb4b859e205a7a940c5d2f8d95e67b9  animatic/segments/52174532317/segment-titan-feature-10800/segment_10800.mp4
5f3a46c9b61985f58132e49b71d6a11d6d9a840ce0ae601a0d2b2cc60f4a8a16  animatic/segments/52174535816/segment-titan-feature-13500/segment_13500.mp4
Contact sheet image size: 1456x826 RGB.

## 3. Git HEAD + remote - PASS
Local: git log --oneline -1 = 52e6666 OP BLACKFORGE preprod v4: cameras, gait sync, CC0 props, NC lights
Local HEAD: 52e66667d5c502031f9410f7088c6dde94365a0c
Remote: gh api repos/kvandre12-commits/sharpedge-blackforge/commits/main sha
= 52e66667d5c502031f9410f7088c6dde94365a0c (identical)

Workflow remote: .github/workflows/render-chunks.yml exists.
Remote blob sha 57f7b18ff5ab08d5afc5bffa84cf8cb43e710138, size 4206.
Local git hash-object = same blob sha. Match.

Assets remote: gh api contents/assets/models = 14 entries
(13 files + textures/ dir). Textures dir = 20 files. Total 33 files.
Local assets/models listing identical.

6 used ids present (gltf+bin+textures, remote and local):
Shelf_01, Barrel_01, hanging_industrial_lamp,
cardboard_box_01, drill_press_01, propane_tank.
Loader src/blackforge.rs:604-606 lists exactly these 6.
LICENSES-CC0.md present local + remote (432 bytes,
remote blob 52b8284e29575beec29c0aea72060d3c2132b346).
Note: LICENSES text names catalog assets incl plastic_crate_01
and overhead_crane. Those files are absent; SKIP per plan.
BoxTextured: absent local, absent remote listing,
code search total_count 0. Confirmed absent.

Notes (not fails):
- Untracked locally: animatic/concat.txt,
  contracts/art-director-v4-verdict.md
- *.mp4 gitignored; animatic/contact-sheet.png tracked.
- HEAD equals remote main, so untracked items are not pushed loss.

## 4. Storage headroom + chunk recovery - PASS
df -h ($HOME / repo fs /data/user/0):
220G total, 182G used, 38G avail, 83% used. Free = 38 GB.

du -sh:
repo . = 2.5G
target/ = 1.9G (debug 1.2G, release 723M)
animatic/ = 546M
animatic/segments = 273M (271.8 MiB exact)
evidence-v4 = 13M
evidence = 6.2M
assets = 13M

1080p production fit:
Estimate per brief: 600MB-1GB segments total, 7-day artifacts.
Not measured here (no 1080p render exists yet).
Local: YES. 38GB free >> 1GB, even keeping current
546M animatic + 1.9G target.
Remote: YES as artifacts, not repo commits.
6 chunk artifacts x ~100-170MB est each, retention-days 7.
Runner encodes segment_*.mp4 on-ephemeral, uploads mp4 only.
Raw PNG path must NOT be used for full 1080p film
(workflow header says so; huge artifact).
At 480p measured: segments 271.8 MiB, animatic 271.8 MiB.

Chunk recovery (read src/blackforge.rs, no re-dispatch done):
- Doc l.130: Existing frame files are skipped (interruption recovery).
- run_titan_feature_range l.685-686: if out_path.exists()
  { skipped += 1; completed += 1; continue; }
  Same pattern in run_blackforge_range (~l.206) and
  run_titan_range (~l.450). Checkpoint JSON records
  rendered_this_run / skipped_existing.
- Feature path writes frame_*.png.tmp then renames to
  frame_*.png, so a torn write is not mistaken for done.
Recovery method:
1. Local/interrupted range: re-run same range command into
   same frames_dir. Existing PNGs skipped, missing rendered.
2. Dead runner / expired artifact (7 days): re-dispatch only
   that one chunk, same mode/start/count/width/height,
   encode_segment=true on Actions. Workflow header states this.
3. Verify recovered segment: ffprobe counted frames (=2700
   per chunk) + sha256sum before concat.
Deterministic re-render is the basis (see check 5).

## 5. Determinism - PASS (device-pinned)
Source: contracts/helios-parallel-proof.md, LIVE RUNS receipt.
Proof runs (both titan-feature, start 1200, count 2, 1280x720):
- Run 1: 52153222081
- Run 2: 52153691769
sha256 frame_001200.png both runs identical:
a6461bce2451e2e10687d1a15ea56300b0bad5450af71fd95e44107e2bfd79c7
sha256 frame_001201.png both runs identical:
df7db9026372f74920e451c2714da9d577223d76c9e76b00c1f7434726006647
Verdict in proof: PASS on GitHub runners, byte-identical.
Cross-device note (honest): phone llvmpipe frame_001200
hash differs (ab870a86..., 1525801 vs 1525771 bytes).
Float/codepath variance across devices.
Therefore pin one device class per chunk/film.
Do not mix phone + Actions frames in one film.
Note: top banner in helios-parallel-proof.md still says
NOT RUN YET; the LIVE RUNS receipt below it supersedes it.
