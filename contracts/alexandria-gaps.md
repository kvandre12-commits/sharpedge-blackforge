# Alexandria gaps report v0.1 — owned-assets pass

Date: 2026-12-27. Agent: visual-research-librarian-c4f02c.
Scope: only what the studio owns (catalog seed v0.1). Nothing downloaded.

## What exists (counts)

- 8 license-proven CC0 models on disk in the lab tree (all Poly Haven,
  CC0 1.0, downloaded 2026-12-23): Shelf_01, plastic_crate_01,
  cardboard_box_01, Barrel_01, drill_press_01, overhead_crane,
  hanging_industrial_lamp, propane_tank + 29 texture files (16 MB).
- 1 unknown-license file: BoxTextured.glb -> class 1, reference-only.
- Engine-ready today: hierarchy.rs (rotated-box joint trees, unused by
  Titan), BoxMesh.rot, props.rs glTF loader (unused by any scene in
  the clean repo), 15 procedural MAT_FORGE_* materials.

## Thin categories (top gaps first)

1. Mech joints/curved forms — library has ZERO joint/panel alternatives
   beyond Titan's stepped boxes. Contact sheet 01 (TEXT v0.1) lists 14;
   3 need new primitives (cylinder, sphere, curved shell). TOP GAP.
2. Characters/organic — nothing. No rig, no skinning path. Class 4
   until a skeletal capability exists (XL).
3. Multi-material props — loader keeps first material only, so lamp
   glass+emissive and crane trim are silently dropped. Class 4 (M-L).
4. Articulated props — drill_press/crane load as baked statics; per-node
   placement does not exist. Class 4 (M).
5. Environment/architecture beyond the one warehouse — no exteriors,
   no other interiors, no vehicles, no humans, no small clutter
   (tools, cables, signage beyond props.rs placeholders).
6. Rendered thumbnails for every owned asset — none exist; catalog
   rows are text-only until a contact-sheet renderer ships.
7. Catalog plumbing — no VSN/se:// handles, no DB; this markdown is
   the whole catalog. Migration needed when the store is wired.

## Next hunt list (when downloads are authorised)

Priority order, license rule: CC0/public-domain only for class 2;
anything else enters as class 1 with provenance filled in.

1. Mech/industrial references (class 1 ok): joint mechanisms, panel
   construction, piston/linkage close-ups — from manufacturer tech
   manuals and museum engineering archives first.
2. CC0 hard-surface props to widen the owned set: pipes/valves,
   tool cabinets, ladders/scaffolding, barrels variants, cables/hoses.
3. CC0 architecture: warehouse exterior, loading dock, gantry details.
4. CC0 textures/materials: rusted steel, concrete, hazard paint —
   only if the 15 procedural materials prove thin on screen.
5. Character references (class 1 only until rig exists): proportion
   studies, exoskeleton concepts — hunt for silhouette, not meshes.
6. Provenance fixes: re-verify each Poly Haven page URL + license at
   source; identify or drop BoxTextured.glb.

## Blockers (honest)

- No downloads this pass; hunt list above is unexecuted by design.
- No VSN/backend store available in this repo pass — no se:// handles.
- No visual contact-sheet renderer — TEXT SHEET v0.1 only, no fakes.
- Clean repo has no asset files; placing the 8 CC0 props in a scene
  needs a file-copy step outside contracts/ (not done here).
