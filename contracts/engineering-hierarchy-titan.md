# Contract: Engineering — hierarchy Titan rebuild + two-leg gait

Agent: SharpEdge engineering (code-puppy-b1416f carries this
until a named builder takes it — no silent ownership)
Owner: Kurtis (the butcher)
Date: 2026-12-27
Status: OPEN — gated on BUILD word from Kurtis.

## Job (one only)

Rebuild the Titan's articulation on hierarchy.rs joints:
true rotated limbs, left AND right legs stepping in phase,
arms counter-swinging. Old axis-aligned titan.rs stays as
fallback behind a flag. Destroy freely, keep the base honest.

## Inputs (read these first)

- src/hierarchy.rs — Transform/Node/flatten. Rotated boxes
  compose to BoxMesh.rot; tessellation/shadows already eat it.
- src/titan.rs — current build_leg/build_arm (stepped fakes).
- src/titan_feature.rs — gait today: right-leg step01 only,
  left leg via bob. This contract kills that compromise.
- src/warehouse.rs — BoxMesh::rotated(center,half,mat,uv,deg).

## Deliverable

1. New file src/titan2.rs: pose -> hierarchy Nodes -> flatten.
   Joint angles in degrees, pure f(t). Left/right step fields.
2. Wire behind existing feature path (flag or branch — state
   which in code comments). Old path byte-identical when off.
3. Contract receipt contracts/engineering-titan2-receipt.md:
   tests green, 5 preview stills re-rendered (same frames as
   evidence/), side-by-side note old vs new walk read.

## Rules

- Pose stays a pure function of frame. No state. Range-safe.
- Statics stay conservative AABBs from rotated corners.
- If a joint looks wrong in stills, fix angles in titan2.rs.
  Never patch the renderer to hide bad posing.
- Preview stills OR it did not happen (Art Director rule).

## Proof of done

cargo test green (old + new). Five stills at 1280x720 exist.
Walk reads two-legged in Act II/III stills. Kurtis verdict
or Art Director verdict attached.

## Out of scope

New hall geometry. New materials. Parallel render (Helios).
Catalog work (Librarian).
