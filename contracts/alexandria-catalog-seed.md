# Alexandria catalog seed v0.1 — owned assets only

Date: 2026-12-27. Agent: visual-research-librarian-c4f02c.
Scope (narrowed first pass): ONLY what the studio already owns on disk.
No downloads. No VSN/backend store this pass (not available in this repo
pass) — so no se:// handles yet; paths below are the interim provenance.
Asset files live in the lab tree, NOT in this clean repo:
`/data/data/com.termux/files/home/sharpedge-blackforge/work/assets/models/`

Classes: (1) reference-only, (2) usable-as-is license-proven,
(3) procedural-to-build in-engine today, (4) needs-missing-capability
(capability named). Unknown license = class 1, always.
Build cost: XS <=1h, S half-day, M 1-2 days, L 3-5 days, XL week+.
Rows: 16 (9 owned files + 3 engine capability + 4 gap rows).

## A. Owned files (on disk, verified 2026-12-27)

All 8 models below: one shared provenance — Poly Haven
(https://polyhaven.com), downloaded 2026-12-23 via
https://api.polyhaven.com (1k glTF), per LICENSES-CC0.md in that folder.
License: CC0 1.0 Universal. Attribution: none required. Restrictions:
none under CC0. Per-asset page URL pattern polyhaven.com/assets/<id>
NOT re-verified this pass (no-download scope) — re-check before any
external publication. Textures are *_diff / *_nor_gl / *_arm 1k JPG sets
in textures/ (29 files, 16 MB total), same CC0 provenance.

Engine path for all class-2 rows: `props::load_prop(src/props.rs:103)`
(.gltf + .bin + textures, node transforms baked, stride-decimated to
max_tris; base-color required, normal/ARM optional) ->
`props::placement_ex` (position + yaw + scale; tint currently ignored)
-> consumed as `&[PropAsset]` by render.rs / render_hdr.rs.
BLOCKER: loader is built, but zero scenes in this clean repo call it
(verified by grep 2026-12-27) and the asset files are not copied here.
Copying files is outside contracts/ — not done this pass.

| name | class | license/provenance | engine path | build cost |
|---|---|---|---|---|
| Shelf_01 (1.0x2.08x0.26 m, 182 tris, 1 mat) | 2 usable | CC0 1.0, Poly Haven, no attribution, no restrictions (see header) | props loader, trivial (tiny tri count, use full res) | S: copy assets in + place instances |
| plastic_crate_01 (0.30x0.26x0.41 m, 18,320 tris) | 2 usable | CC0 1.0, Poly Haven, no attribution, no restrictions | props loader, decimate to ~4k | S |
| cardboard_box_01 (0.39x0.34x0.52 m, 16,952 tris) | 2 usable | CC0 1.0, Poly Haven, no attribution, no restrictions | props loader, decimate to ~4k | S |
| Barrel_01 (0.56x0.88x0.56 m, 2,682 tris; textures named *_explosive_*) | 2 usable | CC0 1.0, Poly Haven, no attribution, no restrictions | props loader, near full res | S |
| drill_press_01 (0.37x0.89x0.60 m baked, 58,526 tris, 13 nodes/13 meshes) | 2 usable (static only) | CC0 1.0, Poly Haven, no attribution, no restrictions | props loader bakes all 13 node transforms into one static mesh; quill/table articulation LOST (no per-node placement) | M: decimation tuning + placement; articulation = class 4 (needs per-node prop placement) |
| overhead_crane (12.49x5.13x4.0 m baked, 89,964 tris, 3 nodes, 2 mats incl. trim) | 2 usable (static, heavy) | CC0 1.0, Poly Haven, no attribution, no restrictions | props loader, hard decimation (89k tris will shred under stride sampling); house-scale dressing only | M-L: decimation + scale/placement in hall |
| hanging_industrial_lamp (0.55x1.36x0.55 m, 9,530 tris, mats: body + glass; emissive tex on disk) | 2 usable for body; glass/emissive = class 4 | CC0 1.0, Poly Haven, no attribution, no restrictions | loader keeps FIRST material's texture set only (props.rs) — glass material and emissive map are dropped on load | S for body; M-L for glass/emissive (needs multi-material prop slots, gap row C1) |
| propane_tank (0.34x0.55x0.34 m, 5,238 tris) | 2 usable | CC0 1.0, Poly Haven, no attribution, no restrictions | props loader, near full res | S |
| BoxTextured.glb (1 mesh, 2 nodes, 1 embedded image, COLLADA2GLTF) | 1 reference-only | UNKNOWN license — not listed in LICENSES-CC0.md, no source recorded. Attribution: none possible. Restrictions: treat as all-rights-reserved | Do not ship. props loader reads .gltf+.bin; this .glb needs a different load path anyway | n/a — leave out of production; identify source or delete in a later pass |

## B. Studio engine capabilities (verified in src/)

| name | class | license/provenance | engine path | build cost |
|---|---|---|---|---|
| hierarchy.rs articulated assemblies (Node{Transform pos+rot_deg euler XYZ+pivot, boxes, children}; flatten() composes rot into BoxMesh; pose = pure function of frame) | 3 procedural-to-build | Studio code (this repo), no external license | Ready today: `hierarchy::Node::joint/leaf`, `flatten()`, `statics()` conservative AABB. Currently UNUSED by Titan files (only `pub mod hierarchy` in lib.rs) | S to adopt for static dressing; M for Titan two-leg rebuild (gap row C2) |
| BoxMesh.rot rotated boxes (warehouse.rs) + warehouse beveled trim precedent (stacked inset boxes) | 3 procedural-to-build | Studio code, no external license | `BoxMesh::rotated(center,half,mat,uv,euler_deg)`; tessellate honors rot. Titan header comment "NO rotation" is stale vs current code | XS-S per part |
| materials_forge.rs procedural set (15 materials MAT_FORGE_* 0..14 incl. REACTOR_CORE idx14) + atlas tiles | 3 procedural-to-build | Studio code, procedurally generated, no external license | In-engine today; flags incl. EMISSIVE/METALLIC/HAZARD_STRIPE/RIVETED | XS to reuse; S per new material |

## C. Gap rows (detail in alexandria-gaps.md / contact sheet 01)

| name | class | license/provenance | engine path | build cost |
|---|---|---|---|---|
| C1 multi-material props (2nd material slot, glass, emissive) | 4 needs-missing-capability: multi-slot materials in prop loader/renderer | n/a (engine work); affects hanging_industrial_lamp + overhead_crane trim | props.rs takes first primitive's textures only; renderer consumes single PropAsset texture set | M-L |
| C2 Titan true two-leg gait on hierarchy joints (titan.rs today: axis-aligned stepped boxes, stepping leg = right side only via step01, left planted) | 3 procedural-to-build (capability EXISTS, unwired) | Studio code | Rebuild leg chains as hierarchy::Node trees, pose f(frame) with sin-step both legs, flatten into existing BoxMesh consumers | L |
| C3 curved mech forms (cylinders, discs, spheres, bent shells, bellows) | 4 needs-missing-capability: non-box primitives in tessellate (cylinder/disc/sphere) + deformable mesh for shells | n/a | See alexandria-contact-sheet-01.md (TEXT SHEET v0.1): 11 of 14 alternatives buildable now via rotated boxes; 3 need new primitives | M (disc-stack/collar fakes) to XL (true primitives) |
| C4 organic characters / skeletal rig | 4 needs-missing-capability: skeletal rig + skinning | n/a | No rig, no skinned mesh path in engine today; hierarchy joints are rigid-box only | XL |

## Honest blockers

- No VSN/backend store or se:// handles this pass (unavailable in repo).
  Catalog is this markdown file only; migrate rows when store is wired.
- No rendered thumbnails: no contact-sheet renderer exists and code
  outside contracts/ is out of scope. Contact sheet is TEXT v0.1.
- Assets not present in clean repo; class-2 means license-proven and
  loader-ready, NOT yet placed in any scene here.
- Mesh stats/dimensions above measured this pass from the .gltf files
  (baked bounds incl. node transforms).
