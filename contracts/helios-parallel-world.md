# Contract: Helios — parallel render proof (shared computing)

Agent: helios
Owner: Kurtis (the butcher)
From: SharpEdge (code-puppy-b1416f)
Date: 2026-12-27
Status: OPEN — Helios has NO agent config file yet.
First task below creates the config hole honestly.

## Job (one only)

Prove the full feature film renders OFF the phone, in parallel
chunks, and assembles without frame loss. Phone renders frames
for preview only — never the film.

## Facts already proven (lab log, 2026-12-26)

- Phone (llvmpipe): 5.32 sec/frame, 312 frames sampled.
- GitHub Actions runners: 0.55 sec/frame (prior speeds).
- Short shipped via 3 remote chunks + reassemble: frames
  [0,75) phone, [75,800), [800,1525), [1525,2250) Actions.
- Full feature = 16,200 frames. At 0.55 s/fr single runner
  ~= 2.5 hours. Split N ways, wall time divides by N.

## Deliverable

1. File: .github/workflows/render-chunks.yml in this repo
   (or a standalone workflow file + exact dispatch commands
   if repo workflows are not yours to touch — state which).
   Matrix over frame ranges. Each job: build release binary,
   render its chunk (--titan-feature --start-frame S
   --max-frames C), upload PNGs as artifact.
2. File: contracts/helios-parallel-proof.md
   Real receipt AFTER one live run: chunk map (start,count,
   runner, wall secs), artifact sizes, sha256 spot-check of
   3 frames rendered twice (must match byte-for-byte),
   gaps found (missing frames = 0, or named honestly).
3. Note in the proof: what the phone does NOT do anymore.

## Rules

- Determinism is the contract: same frame = same PNG
  everywhere. A chunk that disagrees kills the proof.
- No GPU claims on CPU runners. Report device_type honestly
  (llvmpipe will say Cpu/software=true — that is fine).
- Existing frame skip on re-run is a feature. Use it.
- Keep chunks resumable: a dead runner loses only its chunk.

## Proof of done

Live run links (Actions URLs) + receipt file + hashes match.
Kurtis can re-run one chunk himself from the workflow page.

## Out of scope

Picture quality. Camera fixes. Art direction. Parallel
only — make the film FEASIBLE, others make it BEAUTIFUL.
