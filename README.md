# BLACK FORGE II — THE TITAN PROTOCOL

A colossal mech built from boxes. No models, no textures on disk,
no motion capture. Every frame is a pure function of its index:
same frame in, same PNG out, forever, on any machine.

This repo is the film engine, extracted clean from SharpEdge-Engine
v0.4 (the governed-asset engine stays there). 22 Rust files, ~8,300
lines, zero local assets. Build it cold and it renders.

## The films

| Cut | Length | Frames | Mode |
|---|---|---|---|
| Short — THE TITAN PROTOCOL | 75 s | 2,250 @ 30 fps | `--titan` |
| Feature cut | 540 s (9 min) | 16,200 @ 30 fps | `--titan-feature` |
| Hall tour | 45 s | 2,700 @ 60 fps | `--blackforge` |

The short is four acts in one bay: HEARTBEAT (dark, crimson,
first reactor pulse) → ASSEMBLY (welding, straightening) →
REVEAL (silhouette, ignition) → RELEASE (clamps open, doors,
first monumental step). A finished 1080p encode of the short
trailer exists in the lab (54 MB); the feature cut is rendered
through the same pipeline.

The feature cut extends that same resource — same Titan, same
hall, same renderer — to five acts: the short, then FIRST STEPS
(walk to the doors), THE LONG HALL (dawn procession), DOORWAY
(threshold crossing in dust and emergency light), APRON (outside
at dawn, fade to black). The timeline is parametric in `t`
(seconds): lengthening it is a constant change, not a rebuild.

## The idea (read this first)

Old Titan geometry never changes. The new work is an overlay:
extra boxes that ride ON the body — a pulsing reactor vein, rune
chase lights, heat plates that bob off the chest, footfall dust
bursts, and a glowing doorway frame (`src/titan_overlay.rs`).
Delete that one file and its call site and the short renders
identically. Build on top, destroy freely, keep the base honest.

The Titan itself (`src/titan.rs`, 337 lines) is stepped boxes the
whole way: armour slabs, octagon-faked joints, piston pipes,
a split-pec chest with an open window over the reactor core.
Legs, arms, head, umbilicals and clamps are all pose scalars —
`TitanPose` in, boxes out, no state.

## Layout

```
src/
  titan.rs            the Titan + cradle (pose -> boxes)
  titan_camera.rs     short director: shot/pose keys, 75 s
  titan_feature.rs    feature director: 540 s, root-relative camera
  titan_overlay.rs    overlay layer (vein, runes, heat, dust, door glow)
  blackforge.rs       range renderers (checkpointed, resumable)
  forge_world.rs      the hall (static shell + doors)
  forge_camera.rs     hall-tour director + dust field
  atlas.rs            procedural PBR texture atlas (10 materials)
  warehouse.rs        BoxMesh + tessellation
  render.rs           legacy renderer + shared Frame/Vtx/lights
  render_hdr.rs       HDR pipeline (GGX, shadows, bloom, TAA, cones)
  render_draw.rs      draw helpers
  shaders.rs / shaders_hdr.rs / post_hdr.rs
  materials_forge.rs  pose eval, flicker, forge materials
  character.rs / scene.rs / props.rs / hierarchy.rs  (camera + placement)
  main.rs             CLI (three film modes)
  lib.rs
```

## Build + render

```sh
cargo build --release
cargo test --lib titan_          # 6 tests: determinism, framing, gait

# previews (fast, 720p, software Vulkan on this phone: ~1.7-3 s/frame)
./target/release/sharpedge-blackforge --titan-feature \
  --frames-dir frames --start-frame 1200 --max-frames 1 \
  --width 1280 --height 720

# full feature cut, chunked and resumable (existing frames skip):
./target/release/sharpedge-blackforge --titan-feature \
  --frames-dir frames --start-frame 0 --max-frames 5400 --width 1920 --height 1080
./target/release/sharpedge-blackforge --titan-feature \
  --frames-dir frames --start-frame 5400 --max-frames 5400 --width 1920 --height 1080
./target/release/sharpedge-blackforge --titan-feature \
  --frames-dir frames --start-frame 10800 --max-frames 5400 --width 1920 --height 1080

# encode (see scripts/encode.sh):
scripts/encode.sh frames out.mp4 16200
```

Honest render math (measured on a phone, llvmpipe CPU Vulkan,
720p): ~0.6 fps → the full 16,200-frame feature is ~7.5 hours
single-threaded. The pipeline is range-safe by construction, so
chunk it across machines/runners and concatenate PNGs — frame N
is identical everywhere. 1080p is ~4× cost per frame. Plan
accordingly; there is no GPU shortcut in this lab yet.

## Determinism contract

- Shot, pose, meshes, particles: pure functions of frame index.
- Hash-based flicker/dust only. No RNG state, no wall clock in
  image content (timing telemetry lives in checkpoints only).
- Frames written tmp+rename; checkpoint JSON per 20 frames.

## Known limits (stated, not hidden)

- Boxes are axis-aligned (`BoxMesh` gained an optional rotation
  in the parent engine; the Titan still builds axis-aligned and
  fakes joints/cylinders with stepped stacks — house style).
- The feature gait drives the right leg from `step01`; the left
  leg reads through pelvis bob + counter-swing. A true two-leg
  gait needs separate left/right step fields in `titan.rs`.
- Software rendering only on the phone (llvmpipe). Frame times
  reported are CPU times; `is_software: true` in every receipt.
- DOCTORING: none. No colour tricks beyond exposure/fog/bloom
  lanes keyframed by the directors themselves.

## Provenance

Extracted 2026-12-27 from `sharpedge-blackforge/work` (SharpEdge
Engine v0.4-candidate) by file copy, then built and tested cold
in this repo: 6/6 titan tests green, five feature preview frames
rendered at 1280×720 (acts I–V). Original short trailer encode:
lab-local, not in git (54 MB binary). Feature preview stills:
`evidence/`.

SharpEdge lab doctrine: loyalty to the evidence, corrections
published not concealed. Live previews beat claims — render the
frame and look at it.
