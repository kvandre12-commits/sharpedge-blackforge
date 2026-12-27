# Contract: Librarian — Alexandria seed catalog + first contact sheet

Agent: visual-research-librarian
Owner: Kurtis (the butcher)
From: SharpEdge (code-puppy-b1416f)
Date: 2026-12-27
Status: OPEN — awaits agent pickup

## Job (one only)

Seed the Alexandria catalog from what this studio ALREADY owns,
and deliver one contact sheet the Art Director can choose from.
Research the outside world only to fill named gaps. No new
infrastructure. No new storage systems.

## Inputs (read these first)

- ../sharpedge-blackforge/work/assets/models/LICENSES-CC0.md
  (8 Poly Haven CC0 models, downloaded 2026-12-23)
- assets/models/: Shelf_01, plastic_crate_01, cardboard_box_01,
  Barrel_01, drill_press_01, overhead_crane,
  hanging_industrial_lamp, propane_tank (+ BoxTextured.glb)
- src/hierarchy.rs (commission #1: rotated-box joints, unused)
- src/titan.rs limits: axis-aligned boxes, right-leg-only gait

Class every entry, rigorously:
(1) reference-only, (2) usable-as-is (license proven),
(3) procedural-to-build, (4) needs-missing-capability
(name the capability: rotated geometry / skeletal rig / etc.).
Unknown license = class (1). Always. Provenance on EVERY entry:
source URL, license id, attribution string, restrictions.

## Deliverable

1. File: contracts/alexandria-catalog-seed.md
   One row per owned asset + gap rows. Columns:
   name | class | license/provenance | engine path | build cost.
2. File: contracts/alexandria-contact-sheet-01.md
   10-20 alternatives for ONE gap the Art Director needs most
   (recommend: mech joint/panel forms beyond stepped boxes),
   each with a visual (render, thumbnail, or described sheet
   cell), class, and what it would take to build in-engine.
3. File: contracts/alexandria-gaps.md
   Categories where the library is thin + next hunt list.

## Rules

- Asset binaries go through the existing verified store
  (VSN/backend store, se:// handles). Never loose files.
- Reuse existing catalog plumbing. Do not invent a spool.
- Report in Art Director language: what exists, what it
  looks like, license cost, build cost, gaps. No filler.

## Proof of done

Catalog file exists with provenance on every row.
Contact sheet has 10+ comparable alternatives, one gap.
Art Director can commission from it without a follow-up call.

## Out of scope

Engine code. Renderer changes. Buying licenses.
