# Alexandria placement plan — Poly Haven CC0 props in the Titan feature hall

Date: 2026-12-27. Agent: visual-research-librarian-7d9d3b (Librarian).
Feeds: Art Director (shot dressing) + Engineering (cold execution).
Inputs read: `contracts/alexandria-catalog-seed.md` (v0.1),
`contracts/alexandria-gaps.md`, `contracts/helios-parallel-proof.md`,
`evidence/PREVIEW-RECEIPT.md`. Loader spot-checked in `src/props.rs`;
hall/door/titan geometry spot-checked in `src/forge_world.rs`,
`src/titan_feature.rs`, `src/titan_camera.rs`. No downloads, no VSN,
no code edited, nothing committed by this pass.

## 0. Conventions engineering must know (verified in code)

- Call shape: `props::load_prop(id, gltf_path, max_tris)` once per asset
  id, share the `PropAsset` across placements; one
  `props::placement_ex(asset, position, yaw_deg, scale_vec3, tint)` per
  instance; pass the asset slice + placements into the HDR renderer
  (`RendererHdr::new(atlas, &prop_assets, w, h)` upload, then
  `render_frame(..., placements, ...)`). Film renderers currently pass
  `&[]` / no placements — that is the only wiring change needed.
- `position` is the world location of the asset's baked origin
  (`T * R_y(yaw) * S`): the mesh rotates about its own baked origin and
  the baked node transforms are already inside the vertices. Yaw 0 =
  authored glTF axes. All scales below are 1.0 (true scale, no giants).
- Baked origins (measured from the .gltf accessors + node transforms,
  cross-checked against seed v0.1 dims):
  - Shelf_01: origin at floor, footprint x ±0.50, z 0..0.257, y 0..2.08.
  - plastic_crate_01 / Barrel_01 / propane_tank: origin at floor centre.
  - cardboard_box_01: origin ~floor centre (baked y −0.01..0.34,
    footprint ~0.39 × 0.52, z-centre offset ≈ +0.03 — negligible).
  - drill_press_01: origin at floor near base centre (baked
    0.37 × 0.89 × 0.60 per seed; print `bounds_min/max` at load to confirm).
  - hanging_industrial_lamp: origin at ceiling mount, baked y −1.34..0.02,
    footprint ±0.275. Placement y is the mount height, NOT the shade.
  - overhead_crane: origin near bridge top, baked y −3.91..1.22
    (see §2 — skipped, math shown there).
- Front direction (which way shelf opening / drill operator side faces
  at yaw 0) is NOT verified from geometry alone. Yaw values below are
  chosen against authored axes; engineering flips any asset by 180°
  if the proof stills (§5) show a back to camera. This is a 1-still
  check, not a redesign.
- Hall (verified): x −60..60, z −18..18, y 0..12. East doors x=60,
  opening z −8..8, y 0..7. Door panels slide INSIDE the east wall at
  x≈59.55, centres z ±4.0 → ±12.35, slab z-span ±4 — swept volume
  x 59.3..59.8, z −16.4..16.4. Titan: TITAN_X=6, TITAN_Z=0, walks
  z=0 to x=84 on the apron (x 62..110). Acts: I bay (t<75, root x=6),
  II first steps (75–150, x→18), III long hall (150–300, x→48),
  IV doorway (300–450, pause x=48, cross to 70), V apron (450–540, x→84).
- Camera (verified): Act I eyes orbit the bay at |z| ≤ 8.5, y 0.95..5.5
  (incl. a north-east pocket x 14.5..15.5, z −8.5..−7.5, y 1.4..2.0 at
  t=40–55 s). Acts II–IV eyes ride root-relative at z +5..+13 (south
  side), y 1.8..7. Act V eyes swing to z −8..−14 outside on the apron.
  Keep-clear rule used throughout: Titan corridor |z| < 3.2 stays empty
  x=6..84; nothing in the door swept volume; nothing within ~3 m of any
  Act I eye key; north side is the Act II–IV backdrop (camera looks
  north across the Titan), south side is mostly foreground/camera space.
- Existing forge_world dressing already in shot (do not duplicate):
  procedural orange crates (seen in verdict frame 6000), rolling mill
  south x −4..40 z 7..17, steel coils at (0, 8.5) and (30, 8.8), press
  west-north, pipe rack north wall z≈−16 (posts every 10 m), furnace
  west-south, catwalk south z≈16 y=6, stair tower x 45.5..56 z≈16,
  procedural gantry crane helper, ceiling light strips. Placements
  below were checked against these footprints.

## 1. Placement table (per asset)

Tri figures are the loader's actual kept triangles: stride decimation
keeps every k-th triangle, k = ceil(total / max_tris), kept ≈
ceil(total / k). Renderer is assumed to submit every placement every
frame (no culling in the current path), so "est tris/frame" = sum over
ALL instances of that asset, every frame, regardless of act.

| asset (raw tris) | instances: count, positions (x, y, z) = placement_ex origin, yaw°, scale | story purpose per act | keep-clear obeyed | tri budget |
|---|---|---|---|---|
| Shelf_01 (182) | 6 × scale 1.0, y=0: S1 (0.0,0,−6.8,0°), S2 (1.15,0,−6.8,0°), S3 (−8,0,−17.85,0°), S4 (28,0,−17.85,0°), S5 (44,0,−17.85,0°), S6 apron (66,0,13,180°) | I: bay stores wall north of cradle, low (2.08 m) backdrop that never touches the head silhouette the Art Director flagged. III: north-wall rhythm (S3/S4/S5) passing behind the Titan = procession parallax in the long hall. V: S6 stages the apron south facade. Cheapest storytelling in the library. | Footprints: S1/S2 z −6.8..−6.54 (5.4 m clear of centreline edge); S3–S5 back plane z=−17.85 flush to north wall, front −17.59, all ≥1.4 m from pipe-rack posts (z=−16.1) and from the B7/B8/P2 floor cluster below; S6 x 65.5..66.5, z 12.74..13 — outside the facade (x=60.2), 5.5 m east of the door plane, never in door sweep or Titan path. No Act I eye within 6 m of S1/S2 (nearest eye (2,4.6,8.5) is south side). | max_tris 182 (full res, stride 1) × 6 = **1,092** |
| Barrel_01 (2,682) | 14 × scale 1.0, y=0 (origin = floor centre, Ø0.56, h 0.88): Bay fuel cluster B1 (−2.0,0,−6.2,10°), B2 (−1.3,0,−6.9,70°), B3 (−2.3,0,−7.0,130°), B14 (0.5,0,6.5,55°); Act II parallax B4 (19,0,−7.5,0°), B5 (19.8,0,−8.2,60°), B6 (20.6,0,−7.4,120°); Act III B7 (30,0,−16.8,20°), B8 (30.8,0,−17.4,100°), B9 (40,0,−6.5,45°); Act IV staging B10 (52,0,−10.5,0°), B11 (52.8,0,−11.2,80°); Act V apron B12 (68,0,6.5,30°), B13 (68.8,0,5.7,110°) | I: explosive-labelled fuel drums by the cradle — why the Titan can walk. II: B4–B6 are the first parallax passed at walking speed, north side, behind the Titan from the south camera. III: north-wall pair + lone B9 mid-north keep the procession dressed without centreline clutter. IV: B10/B11 cargo staging clear of the threshold. V: B12/B13 apron freight at the final stop. | Nearest edge to centreline: B13 z edge 5.42 (2.2 m clear of the 3.2 corridor); B14 edge 6.22. Bay cluster ≥1.8 m from S1/S2 and west of TITAN_X so Act I god-shot sightlines (eyes x 14.5–15.5, z −8.5) stay empty — B4–B6 deliberately sit EAST of that camera pocket (nearest Act I eye 3.6 m away, behind the lens). B7/B8 footprint z −17.68..−16.52 clears the wall and pipe posts. B10/B11 x≈52 are 7 m west of the door sweep (x≈59.5) and outside the z ±8 opening. Apron pair z≈6 clears Titan path (ends x=84, z=0) and the Act V north-side cameras. Cluster spacing ≥0.85 m centre-to-centre > Ø0.56 — no interpenetration. | max_tris 1800 → stride 2, kept 1,341 × 14 = **18,774** |
| hanging_industrial_lamp (9,530; 2 mats) | 4 × scale 1.0, mount y=10.9 (shade bottom ≈ y 9.56): L1 (6,10.9,−6,0°), L2 (6,10.9,6,0°), L3 (26,10.9,−6,0°), L4 (38,10.9,−6,0°) | I: bay pair frames the top corners of the wide Act I shots as dark hanging silhouettes against the ceiling strips. III: L3/L4 are the overhead rhythm the tracking camera passes under — hall scale made visible above the Titan's head. IV/V: intentionally none — doorway/apron have their own floodlight dressing; lamps would only fight the threshold silhouette. NOTE: props add geometry only — lamps emit no light in this engine (lighting is scene SpotLights). They read as fixtures, not sources. | All bottoms at y≈9.56: ≥2 m above Titan head height on the centreline, and offset to z=−6 in Act III so they never overlap the head silhouette from the south camera. Rod tops (y 10.92) meet the truss bottom-chord zone (y≈10.9) — reads as hung from structure. No lamp over the doorway (x≈60) or over the apron path. Act I eyes (max y 5.5) are ≥4 m below and ≥6 m away in plan. | max_tris 4800 → stride 2, kept 4,765 × 4 = **19,060** (body texture only — see §4) |
| cardboard_box_01 (16,952) | 3 × scale 1.0: C1 (−3.5,0,4.2,−20°), C2 stacked on C1 (−3.5,0.335,4.2,25°) (stack height = box height 0.34), C3 door staging (53.5,0,−9.0,−35°) | I: packed supplies south-west of the cradle, foreground-low in the south-camera Act I frames. IV: C3 with B10/B11/P3 forms the departure staging group north-east of the doors. Deliberately NOT used in Act III — at hall distances a 0.5 m box earns nothing there (see §2 cut order). | C1/C2 footprint edge nearest centreline: z 4.2 − ~0.32 half-diagonal ≈ 3.88 — clears the 3.2 corridor by 0.68 m (tightest prop in the plan; do not move south). 4.6 m from B14, 6.7 m from drill D1. Nearest Act I eye (11,2,7.5) is ~15 m away — stack stays deep-background/low in frame. C3 is 1.8 m from B10, 7 m west of door sweep, z=−9 outside the ±8 opening. | max_tris 6000 → stride 3, kept 5,651 × 3 = **16,953** |
| drill_press_01 (58,526; 13 nodes) | 1 × scale 1.0: D1 (3.2,0,5.2,0°) | I/II only: the bay workshop corner (with P1, C1/C2) that sells "assembled here" in the Act I close orbit, where cameras genuinely come within 5–10 m (shin/knee tracking keys). At true scale (0.89 m) it is invisible beyond ~15 m, so it is placed once, where it is seen, and nowhere else. | South-west of cradle, z edge ≈4.85 clears corridor by 1.65 m. ≥9.5 m from every Act I eye key (nearest: t=60 s eye (12.8,1.7,5.2), 9.6 m). 1.57 m from propane P1 (drill half-diagonal ~0.35 + tank r 0.17 = 0.52 — no overlap). No conflict with mill coil at (0,8.5) (4.6 m). | max_tris 12000 → stride 5, kept 11,706 × 1 = **11,706** (see §4 — first proof-still check) |
| propane_tank (5,238) | 3 × scale 1.0, y=0: P1 (4.6,0,5.9,0°), P2 (32,0,−16.9,90°), P3 (54.5,0,−10.8,200°) | I: gas bottle beside the drill — workshop fuel story with D1. III: P2 lone north-wall gas point under the pipe rack (destination for B7/B8's line). IV: P3 completes the door staging group. Yaw is cosmetic (near-symmetric tank; valve orientation unverified). | P1 edge z≈5.73 clears corridor; 1.57 m from D1. P2 z edge −17.07, 2.15 m from nearest pipe post (30,−16.1), 1.5 m from B8. P3 is 1.75 m from B11, 5 m west of door sweep, outside the opening. | max_tris 2700 → stride 2, kept 2,619 × 3 = **7,857** |
| plastic_crate_01 (18,320) | **0 instances — cut** (see §2) | Would duplicate the procedural orange crates already dressed in Act III (visible in the Art Director's frame_006000). | — | 0 |
| overhead_crane (89,964; 3 nodes, 2 mats) | **0 instances — CANNOT be placed honestly** (see §2) | — | — | 0 |

### 1b. Copy-paste instance list (engineering)

MUST (24 instances):
```
Shelf_01:            (0,0,-6.8,0,1) (1.15,0,-6.8,0,1) (-8,0,-17.85,0,1)
                     (28,0,-17.85,0,1) (44,0,-17.85,0,1) (66,0,13,180,1)
Barrel_01:           (-2,0,-6.2,10,1) (-1.3,0,-6.9,70,1) (-2.3,0,-7,130,1)
                     (0.5,0,6.5,55,1) (19,0,-7.5,0,1) (19.8,0,-8.2,60,1)
                     (20.6,0,-7.4,120,1) (30,0,-16.8,20,1) (30.8,0,-17.4,100,1)
                     (40,0,-6.5,45,1) (52,0,-10.5,0,1) (52.8,0,-11.2,80,1)
                     (68,0,6.5,30,1) (68.8,0,5.7,110,1)
hanging_industrial_lamp: (6,10.9,-6,0,1) (6,10.9,6,0,1)
                     (26,10.9,-6,0,1) (38,10.9,-6,0,1)
```
SHOULD (7 instances):
```
cardboard_box_01:    (-3.5,0,4.2,-20,1) (-3.5,0.335,4.2,25,1) (53.5,0,-9,-35,1)
drill_press_01:      (3.2,0,5.2,0,1)
propane_tank:        (4.6,0,5.9,0,1) (32,0,-16.9,90,1) (54.5,0,-10.8,200,1)
```
SKIP: plastic_crate_01 (0), overhead_crane (0). Every tuple is
(x, y, z, yaw_deg, scale) for `placement_ex`.

## 2. Rank: MUST / SHOULD / SKIP + crane verdict + tri total

- **MUST — Shelf_01**: 182 tris each; hall/bay stores rhythm in Acts I + III + V for 1,092 tris total. Non-negotiable.
- **MUST — Barrel_01**: the fuel/staging story thread through all five acts; stride-2 cost (1,341 ea) is fair and the placements earn parallax in II/III. Non-negotiable.
- **MUST — hanging_industrial_lamp**: only overhead fixture against the ceiling strips; gives bay and long-hall shots their top-frame silhouette. Body-only shading is acceptable at its distance (see §4). Non-negotiable at 4 instances — do not add more.
- **SHOULD — propane_tank**: cheap at stride 2, completes the workshop (P1) and staging (P3) groups; first thing to cut if the tri gate (§5) fails after cardboard.
- **SHOULD — drill_press_01**: earns its place only in the Act I close orbit; if the proof still shows stride-5 confetti (§4), demote to SKIP with zero other changes (single instance, single placement line).
- **SHOULD — cardboard_box_01**: real story (packing/staging) but worst tris-per-story in the plan at kept 5,651 ea. **First cut if over budget.**
- **SKIP — plastic_crate_01**: (a) the hall already has procedural orange crates doing this job (Art Director, frame_006000); (b) at any stride the open lattice perforates (§4). 0 tris, 0 instances.
- **SKIP — overhead_crane: CANNOT PLACE HONESTLY AT ANY SCALE.** Baked extents: span 12.49 m along local x, height 5.13 m (y −3.91..1.22 about origin), depth 4.0 m, 3 nodes (rails / winch / bridge) baked into one static mesh with no per-node placement. Yaw 90° puts the span across the hall (z ±6.25 at scale 1) — rail ends float 11.75 m short of both walls, visibly unsupported in every up-tilted shot. Scale 2.88 reaches both walls (36 m) but height becomes 14.8 m > 12 m hall: with the top at the ceiling (placement y ≈ 8.5) the winch bottom lands at y ≈ −2.8, underground; with the winch clear of the Titan the bridge punches through the roof. Every intermediate scale still floats. Add stride decimation of 90k→45k on thin rails/truss. Verdict: do not place. The honest overhead-crane beat already exists procedurally (`forge_world` gantry crane helper, dynamic boxes) — use that for any crane moment; revisit the Poly Haven crane only when per-node prop placement exists (seed gap C1/C4).

Totals (all placements, every frame):
- MUST subset: 1,092 + 18,774 + 19,060 = **38,926 tris/frame** (24 instances).
- SHOULD adds: 16,953 + 11,706 + 7,857 = 36,516.
- **TOTAL added: 75,442 tris/frame (~75k)** across 31 instances, 6 asset ids loaded.
- Cut order if the render gate fails: cardboard (−16,953) → drill (−11,706) → propane (−7,857). MUST-only floor is 38,926.

## 3. Provenance (restated from seed v0.1 — cite, do not re-derive)

All eight models (Shelf_01, plastic_crate_01, cardboard_box_01,
Barrel_01, drill_press_01, overhead_crane, hanging_industrial_lamp,
propane_tank) share one provenance, per `contracts/alexandria-catalog-seed.md`
header and `LICENSES-CC0.md` in the models folder: Poly Haven
(https://polyhaven.com), downloaded 2026-12-23 via
https://api.polyhaven.com (1k glTF). License: CC0 1.0 Universal.
Attribution: none required. Restrictions: none under CC0. Per-asset
page pattern: polyhaven.com/assets/<id>. Textures are the matching
*_diff / *_nor_gl / *_arm 1k JPG sets in `textures/` (same CC0
provenance); the lamp's *_emissive and *_glass_* maps are on disk but
unused by the current loader (§4). Seed v0.1 states the per-asset page
URLs were NOT re-verified at source in that pass (no-download scope) —
re-check before any external publication; that caveat carries over.
Files live in the lab tree, not this repo:
`~/sharpedge-blackforge/work/assets/models/` (copy step in §5).
BoxTextured.glb is unknown-license, class 1 reference-only (seed v0.1),
and is excluded from this plan entirely — do not copy it into any
production asset path.

## 4. Risks: what the loader drops or shreds, and what shows on screen

Verified in `src/props.rs` this pass:

1. **First-material-only textures.** Geometry from ALL primitives is
   kept (node transforms baked per mesh), but the texture slots
   (diff/normal/arm/emissive) are taken only from the FIRST primitive
   whose material is seen; later materials contribute geometry shaded
   with the first material's texture set. Consequences per asset:
   - *hanging_industrial_lamp*: body material wins. The glass prim
     (~718 tris) renders with the body diffuse/normal/arm —
     an opaque textured dome where a glass shade should be — and the
     on-disk emissive map is dropped. On screen: lamps read as dark
     metal fixtures (fine as silhouettes at ≥9 m, which is where all
     four placements keep them); they will NOT glow and cast no light
     pools (props emit no light in this engine anyway). If the Art
     Director wants glowing lamps, that is seed gap C1 (multi-material
     prop slots), not a placement change.
   - *overhead_crane*: trim material (~53k of 90k tris) would have
     rendered in the main texture — moot, asset skipped (§2).
   - All other placed assets are single-material: unaffected.
2. **Stride decimation is not simplification.** `decimate()` keeps
   every k-th triangle whole — no vertex collapse, no edge merging.
   Kept triangles are hole-punched neighbours: surfaces acquire
   see-through pinholes (backfaces culled) and silhouettes go
   sawtooth. Degradation by asset at the budgeted strides:
   - *plastic_crate_01* (skipped): open lattice slats perforate at
     stride ≥2 even before silhouette loss — recognisable only by
     its normal map. This is the decisive technical reason for SKIP,
     on top of the existing procedural crates.
   - *cardboard_box_01* at stride 3: flap edges sawtooth, face
     pinholes appear in grazing light. Acceptable at the planned
     ≥9–15 m camera distances (reads as dented/worn cardboard);
     would look broken in any sub-5 m close-up — hence no Act III
     boxes and no bay-local singles near Act I eye keys.
   - *drill_press_01* at stride 5: the 13 baked nodes (lid, gears,
     bit, buttons, plug/cord) lose neighbouring triangles — thin
     parts (bit, buttons) will read as sparse confetti or vanish;
     isolated kept triangles can float as shards off the cord path.
     The main body's bulk silhouette survives. Mitigation is
     placement discipline (one instance, ≥9.5 m from Act I eyes,
     small in frame) + the §5 proof check; if confetti reads on
     frame_001200, cut D1 (SHOULD→SKIP, −11,706 tris).
   - *Barrel_01 / propane_tank / lamp* at stride 2: rib rings and
     shade rim go slightly sawtooth; on smooth curved shading the
     normal map carries most of the read at ≥8 m. Acceptable.
   - *Shelf_01* at full res (182 tris): no degradation. Its texture
     set may show empty shelves — acceptable industrial dressing.
3. **Articulation is baked away.** drill_press node transforms
   (including the rotated lid) are baked into one static mesh; quill,
   table and lid cannot move or be posed per-node (seed gap C4-class
   per-node placement). The plan therefore uses the drill only as
   static set dressing. Same warning would apply to the crane
   (rails/winch/bridge fused) — another reason it is cut rather
   than faked.
4. **Tint is ignored** (`placement_ex` discards the tint argument) —
   no per-instance colour variation; repeated barrels/shelves will
   match exactly. Yaw variety (above) is the only variation tool.
5. **Orientation/facing unverified** for shelf front and drill
   operator side (§0). Worst case on the proof stills: a shelf back
   or drill rear faces camera — fix is a 180° yaw flip on that asset
   id, no other placement moves.
6. **Cost risk.** +75,442 tris/frame submitted every frame (no
   placement culling assumed) on top of the existing box-built world,
   at 1080×16200 on CPU llvmpipe runners. The plan carries its own
   gate (§5): re-run the proven 2-frame chunk and compare wall time
   before dispatching the full film; cut in the §2 order if needed.

## 5. Engineering checklist (cold execution)

1. Copy the 6 used asset ids (+ their .bin and the shared `textures/`
   folder structure the .gltf files reference) from
   `~/sharpedge-blackforge/work/assets/models/` into the repo asset
   path. Do NOT copy BoxTextured.glb. Do not copy plastic_crate_01 /
   overhead_crane unless reinstated above.
2. Load once each with `load_prop(id, path, max_tris)`: Shelf_01 182,
   Barrel_01 1800, hanging_industrial_lamp 4800, cardboard_box_01 6000,
   drill_press_01 12000, propane_tank 2700. Log each
   `mesh.bounds_min/max` and `original_tris` — confirm against §0/§1
   before placing (drill footprint especially).
3. Build the 31 placements exactly as §1b (6 MUST ids + 3 SHOULD ids),
   upload via `RendererHdr::new(atlas, &prop_assets, w, h)`, pass
   placements to `render_frame`. No per-frame placement math — static
   list, deterministic.
4. Proof stills before any full dispatch: frames 1200 / 2700 / 6000 /
   12000 / 15000 at 720p (same keys as `evidence/PREVIEW-RECEIPT.md`).
   Check: shelf/drill facing (§4.5), drill confetti (§4.2), lamp
   dome read, no prop inside |z| < 3.2 corridor, no camera-pocket
   intrusions, door sweep clear at t≈330–450.
5. Timing/hash gate: re-dispatch the helios proof chunk
   (titan-feature, start 1200, count 2, 1280×720) twice per
   `contracts/helios-parallel-proof.md`; hashes must match run-to-run
   (they will differ from the no-prop baseline — expected) and wall
   time must stay sane vs the ~1m46s–1m56s baseline. If >2× slower,
   apply §2 cut order and re-proof. Only then dispatch the 16200-frame
   render.

— Librarian, 2026-12-27. Gaps this plan does not close (for the next
hunt, per alexandria-gaps.md): multi-material/emissive props (C1) for
glowing lamps, per-node articulation for drill/crane, and any use of
plastic_crate at honest fidelity. This plan spends 75k tris/frame and
leaves the crane and the crate in the library, marked, not faked.
