# Contact sheet 01 — TEXT SHEET v0.1 (no rendered visuals)

Gap chosen: mech joint/panel forms beyond stepped axis-aligned boxes
(Titan today). Date: 2026-12-27. Agent: visual-research-librarian-c4f02c.

HONEST LABEL: this is a TEXT SHEET v0.1. No renderer for a contact
sheet exists, and code outside contracts/ is out of scope this pass,
so there are NO fake visuals here. Each cell = part name + a precise
text description of the silhouette + class + how to build it in-engine
with hierarchy.rs (Node trees of BoxMesh, flatten() -> existing
tessellate/shadows/statics, zero new plumbing). Materials referenced
are existing MAT_FORGE_* ids (materials_forge.rs). Visual reference
paths point to existing in-repo code/previews that depict the closest
current form; external reference images were NOT downloaded this pass.

Build-cost key: XS <=1h, S half-day, M 1-2 days, L 3-5 days.

| # | Alternative (visual description) | Class | Build in-engine via hierarchy.rs | Cost |
|---|---|---|---|---|
| 1 | Ball-joint shoulder: sphere-like hub faked by 3 nested rotated cubes (0/45/-45 deg) inside a ring of 4 angled plates; pauldron slab floats on 2 short piston boxes | 3 now (fake ball); true sphere = 4 needs sphere primitive | Node tree: shoulder joint node -> hub leaf (3 BoxMesh cubes, rot_deg 0/45/45 about different axes, MAT_FORGE_STEEL_BRUSHED) -> pauldron child on pivot; elbow child chains off hub | M |
| 2 | Disc knee/elbow: flat cylinder read via 12 thin rotated boxes arranged radially (dodecagon) + axle cap box through centre | 3 now (radial boxes); true disc = 4 needs cylinder primitive | Knee joint node (pivot at axle) with 12 leaf boxes rotated 30-deg steps around axle axis; shin child node inherits rotation; pose f(frame) | M |
| 3 | Piston actuator: outer barrel box + inner rod box sliding in/out of a clevis pair; extends with pose | 3 now | Two nodes: barrel parented to thigh, rod node pos offset = f(pose); pistons at hip/knee/ankle; MAT_FORGE_STEEL_BRUSHED rod, MAT_FORGE_STEEL_DARK barrel | S-M |
| 4 | Rotated breastplate panels: chest plates tilted 20-35 deg off vertical, overlapping like roof shingles over torso box | 3 now | Chest leaf boxes with rot_deg X tilt; shingle overlap hides gaps; precedent: warehouse.rs beveled column trim (stacked insets) | S |
| 5 | Angled pauldron stack: 3 plates each rotated 45 deg, stepped outward+down (current Titan pauldron, but rotated not stepped-flat) | 3 now | Pauldron node per shoulder, plates as rotated leaves; chains off arm joint node (see #1) | S |
| 6 | Vent collar: octagon ring of 8 angled slat boxes around neck, slats tilted 30 deg, dark gaps between | 3 now | Collar node at torso top; 8 leaves rotated about Y in 45-deg steps + X tilt; MAT_FORGE_STEEL_DARK; current Titan already has stepped octagonal collar to replace | S |
| 7 | Toe/foot slab with angled toe blocks: foot box + 3 toe boxes rotated -20 deg at front edge, heel spur rotated +15 deg | 3 now | Foot node child of ankle joint; toe leaves with rot_deg X; grounds the step vs current flat foot slab | S |
| 8 | Hydraulic calf bellows: stacked thin rings (boxes rotated alternately 0/45 deg) that compress/extend with knee angle | 3 now (rigid rings); true bellows = 4 needs deformable mesh | N ring leaves in calf node; ring spacing = f(knee pose); reads as ribbed hose at distance | M |
| 9 | Reactor spine: vertical emissive core boxes (MAT_FORGE_REACTOR_CORE idx14) in an open cage of 4 corner posts, tilted backplate behind | 3 now | Torso child node; emissive leaves + post leaves; cage reads against existing titan_overlay reactor vein | S |
| 10 | Hip gimbal: 2-axis joint — outer ring box frame rotates about X, inner yoke about Z, thigh hangs from yoke | 3 now | Nested joint nodes (X node -> Z node -> thigh); exactly what hierarchy pivot/rot_deg is for; enables true two-leg gait (catalog gap C2) | M-L |
| 11 | Shin guard with angled fins: main plate + 3 diagonal fins rotated 40 deg (speed/fin look) along outer shin | 3 now | Shin node leaves; fins via hierarchy::part() convenience (single rotated box) | S |
| 12 | Waist twist joint: torso node rotates about Y up to +/-25 deg over pelvis; abdomen shows 2 stacked rotated rings | 3 now | Pelvis node -> waist joint node (rot Y from pose) -> torso child; rings = leaves rotated with waist | M |
| 13 | True cylinder limb segments (smooth round arms/legs) | 4 needs-missing-capability: cylinder primitive in tessellate | Cannot fake convincingly at close range; disc-stack (#2/#8) is the interim | XL |
| 14 | Bent/curved armor shells (single-piece curved breastplate, curved pauldron dome) | 4 needs-missing-capability: curved shell primitive or segmented-mesh generator | Interim: shingle stacks (#4/#5). True curve needs new geometry code | XL |

Reference paths (existing studio visuals, no new downloads):
- Current stepped forms to beat: src/titan.rs (build_leg, pauldron,
  collar, gauntlet stacks) — read the code; previews in
  evidence/frame_*.png (5 acts) show them rendered.
- Rotated-box precedent in production: src/warehouse.rs BoxMesh.rot +
  beveled column trim; src/hierarchy.rs flatten/statics.
- Materials: src/materials_forge.rs (MAT_FORGE_* 0..14).

Recommendation for Art Director pick: #10 + #2 + #3 first (hip gimbal,
disc joints, pistons) — together they unlock a believable two-leg gait
and kill the "stacked slabs" read at hip/knee/ankle. #4/#5/#6 are cheap
visual wins in the same pass. #13/#14 stay on the engineering backlog.
