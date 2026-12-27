//! TITAN overlay layer (the "something truly interesting over top").
//!
//! Design rule from Kurtis, 2026-12-27: keep all the old Titan block
//! geometry looking as-is, overlay something new on top of it. This
//! module is strictly additive: it emits EXTRA BoxMeshes (and drives
//! existing renderer lanes) that sit ON the Titan surface. It never
//! mutates titan_meshes() output. If this file is deleted, the 75 s
//! short still renders identically.
//!
//! Overlay systems (all pure functions of t, deterministic):
//!   1. REACTOR VEIN — emissive spine cells already in titan.rs grow
//!      into a full sternum->pelvis vein with pulse-travelling lit
//!      segments (material REACTOR_CORE, brightness via size pulse).
//!   2. RUNE PANELS — small LIGHT_PANEL tiles on pauldrons/shins that
//!      chase in sequence (status lights that tell a story per act).
//!   3. HEAT SHIMMER PLATES — thin dark-steel plates proud of the
//!      chest/back that offset by a heat-bob as reactor rises (reads
//!      as thermal expansion / shimmer without touching core boxes).
//!   4. DUST TRAIL — footfall dust puffs: boxes at the stepping foot
//!      during gait (see titan_feature gait), scaled by dust_density.
//!   5. DOOR GLOW STRIP — emissive strip boxes framing the east doors
//!      that brighten with door01 (threshold framing).
//!
//! Materials reuse atlas ids only (no new tiles): REACTOR_CORE (9),
//! LIGHT_PANEL (8), SAFETY_YELLOW (4), DARK_STEEL (5), METAL (1).
//! The renderer lanes (bloom/exposure/fog/particles/cone) are driven
//! by the caller from FeatureShot scalars — overlay geometry + lanes
//! together are the "interesting thing over top".
//!
//! Destroy/create note: this layer is built to be destroyed. Each
//! system is one function; deleting the module + its two call sites
//! (blackforge.rs run_titan_feature_range, lib.rs) restores v1.

use glam::Vec3;

use crate::atlas;
use crate::titan::TITAN_X;
use crate::titan_feature::feature_root_x;
use crate::warehouse::BoxMesh;

fn p(v: &mut Vec<BoxMesh>, c: Vec3, h: Vec3, m: u32, uv: f32) {
    v.push(BoxMesh::new(c, h, m, uv));
}

/// Pose anchors (pelvis_y, torso_y, reactor_y, shoulder_y, head_y,
/// awaken, crouch) mirroring titan_meshes()'s own arithmetic, so
/// overlay boxes sit ON the body in every pose (v1 hard-coded awake
/// heights and floated during Act I).
fn anchors(t: f32) -> (f32, f32, f32, f32, f32, f32, f32) {
    let p = crate::titan_feature::feature_pose_at(t).0;
    let pelvis = 3.55 + 0.75 * p.awaken01 - 0.38 * p.crouch01;
    let torso = pelvis + 1.55;
    (pelvis, torso, torso + 0.35, torso + 1.35, torso + 2.62 + p.head_lift, p.awaken01, p.crouch01)
}

/// 1. Reactor vein: vertical emissive cells from chest core down the
/// sternum to the pelvis, plus two branching cheek veins. A pulse
/// wave travels down (phase = t*speed); lit cells are full-size,
/// unlit cells shrink to hairline slivers (still geometry, no alpha).
pub fn reactor_vein(t: f32, root_x: f32, reactor01: f32) -> Vec<BoxMesh> {
    let (_pelvis, _torso, ry, _sh, _hy, _a, _c) = anchors(t);
    let mut cells: Vec<(f32, f32, f32, f32, f32, f32)> = Vec::with_capacity(11);
    for i in (0..4).rev() {
        cells.push((root_x + 2.05 - i as f32 * 0.08, ry - 0.75 - i as f32 * 0.52, 0.0, 0.08, 0.20, 0.30));
    }
    for i in 0..4 {
        cells.push((root_x + 2.48, ry - 0.33 + i as f32 * 0.22, 0.0, 0.07, 0.09, 0.20));
    }
    for i in 0..3 {
        cells.push((root_x + 1.95, ry + 1.18 + i as f32 * 0.55, 0.0, 0.08, 0.20, 0.26));
    }
    let speed = if t < 75.0 { 3.0 } else { 1.8 };
    let wave = (t * speed) % 11.0;
    let mut v = Vec::with_capacity(cells.len());
    for (idx, (x, y, z, hx, hy, hz)) in cells.iter().enumerate() {
        let lit = (1.0 - (wave - idx as f32).abs() / 2.2).clamp(0.0, 1.0);
        let sc = 0.45 + 0.55 * lit;
        let m = if lit > 0.35 && reactor01 > 0.25 { atlas::REACTOR_CORE } else { atlas::DARK_STEEL };
        p(&mut v, Vec3::new(*x, *y, *z), Vec3::new(*hx, hy * sc + 0.02, hz * sc + 0.02), m, 0.3);
    }
    v
}

/// 2. Rune/status chase panels: sequenced tiles on pauldrons, shins
/// and cradle towers. Sequence position advances with t; act changes
/// change which sets are lit (Act IV threshold: door-frame set only).
pub fn rune_panels(t: f32, root_x: f32, act: usize) -> Vec<BoxMesh> {
    let (pelvis, torso, ry, sh, hy, a, crouch) = anchors(t);
    let hip_y = pelvis - 0.45;
    let knee_y = 0.52 * hip_y + (1.0 - a) * 0.55 + crouch * 0.4;
    let thigh_y = (hip_y + knee_y) * 0.5;
    let shin_y = (knee_y + 0.6) * 0.5;
    let mut v: Vec<BoxMesh> = Vec::with_capacity(48);
    let chase = ((t * 2.0) as u32) % 12;
    let spots: [(f32, f32, f32); 12] = [
        (root_x, sh + 1.95, -2.35), (root_x, sh + 1.95, 2.35),
        (root_x + 1.35, thigh_y, -0.95), (root_x + 1.35, thigh_y, 0.95),
        (root_x + 0.95, shin_y, -0.95), (root_x + 0.95, shin_y, 0.95),
        (root_x + 0.2, hy + 0.35, -1.22), (root_x + 0.2, hy + 0.35, 1.22),
        (root_x - 1.7, torso + 2.32, -0.95), (root_x - 1.7, torso + 2.32, 0.95),
        (root_x + 2.56, ry, 0.0),
        (root_x - 2.42, torso + 0.9, 0.0),
    ];
    for (i, s) in spots.iter().enumerate() {
        let on = act == 3 && (i % 3 == 0) || ((i as u32 + chase) % 4 == 0);
        let m = if on { atlas::REACTOR_CORE } else { atlas::DARK_STEEL };
        p(&mut v, Vec3::new(s.0, s.1, s.2), Vec3::new(0.14, 0.2, 0.28), m, 0.3);
    }
    v
}

/// 3. Heat plates: thin armour plates hovering 6 cm proud of chest
/// and backpack faces; they bob outward with reactor heat (sin of t
/// scaled by reactor01). Pure offset — core boxes untouched.
pub fn heat_plates(t: f32, root_x: f32, reactor01: f32) -> Vec<BoxMesh> {
    let (_pelvis, torso, _ry, _sh, hy, _a, _c) = anchors(t);
    let mut v: Vec<BoxMesh> = Vec::with_capacity(12);
    let bob = 0.06 + 0.10 * reactor01 * (0.5 + 0.5 * (t * 1.7).sin());
    for s in [-1.0f32, 1.0] {
        p(&mut v, Vec3::new(root_x + 2.02 + bob, torso + 1.35, s * 1.35), Vec3::new(0.07, 0.75, 0.42), atlas::METAL, 0.4);
        p(&mut v, Vec3::new(root_x + 2.02 + bob, torso + 0.15, s * 1.35), Vec3::new(0.07, 0.6, 0.42), atlas::SAFETY_YELLOW, 0.35);
        p(&mut v, Vec3::new(root_x - 2.42 - bob, torso + 2.1, s * 0.8), Vec3::new(0.07, 0.9, 0.5), atlas::DARK_STEEL, 0.4);
    }
    for i in 0..3 {
        let sc = 1.0 - i as f32 * 0.25;
        p(&mut v, Vec3::new(root_x - 0.1, hy + 1.12 + i as f32 * 0.16 + bob * 0.5, 0.0),
          Vec3::new(0.7 * sc, 0.07, 0.5 * sc), atlas::METAL, 0.35);
    }
    v
}

/// 4. Footfall dust: puffs at the stepping foot during gait (Acts
/// II-IV moving windows). Deterministic per-step hash placement;
/// density scales box size (0 = emit hairlines only, keeping the
/// count constant so frame cost is predictable).
pub fn footfall_dust(t: f32, root_x: f32, dust_density: f32) -> Vec<BoxMesh> {
    let moving = (t >= 75.0 && t < 300.0) || (t >= 330.0 && t < 510.0);
    if !moving { return Vec::new(); }
    let mut v: Vec<BoxMesh> = Vec::with_capacity(24);
    // Burst on foot-lift: phase from feature_pose_at's gait
    // ((t/3)%1, 1.5 s per step). Dust lives in the first 0.45 of each
    // step (lift-off), then dies — v2 spread puffs all step long.
    let step_idx = (t / 1.5) as u32;
    let ph = (t / 1.5) % 1.0;
    if ph > 0.45 { return Vec::new(); }
    let bp = ph / 0.45; // 0..1 burst envelope
    let right = step_idx % 2 == 0;
    let fx = root_x + if right { 1.2 } else { 0.2 };
    let fz = if right { 0.95 } else { -0.95 };
    for i in 0..10u32 {
        let h = ((step_idx.wrapping_mul(31) + i.wrapping_mul(7919)) % 1000) as f32 / 1000.0;
        let spread = 0.25 + bp * 1.1;
        let cx = fx + (h - 0.5) * spread * 1.6;
        let cz = fz + ((h * 7.0) % 1.0 - 0.5) * spread;
        let cy = 0.12 + (1.0 - bp) * 0.35 * h;
        let s = (0.14 + bp * 0.42) * (0.3 + 0.7 * dust_density) * (1.0 - 0.35 * bp);
        let m = if h > 0.6 { atlas::CONCRETE } else { atlas::DARK_STEEL };
        p(&mut v, Vec3::new(cx, cy, cz), Vec3::new(s, s * 0.55, s), m, 0.4);
    }
    v
}

/// 5. Door glow framing: emissive strips around the east doorway
/// (x=60, opening z -8..8, y 0..7) that brighten with door01, plus
/// apron edge lights along the Titan's path. Static geometry,
/// light-show via material choice + caller bloom lane.
pub fn door_glow(door01: f32) -> Vec<BoxMesh> {
    let mut v: Vec<BoxMesh> = Vec::with_capacity(28);
    let m = if door01 > 0.35 { atlas::REACTOR_CORE } else { atlas::METAL };
    // Vertical jambs.
    for s in [-1.0f32, 1.0] {
        for i in 0..5 {
            p(&mut v, Vec3::new(59.4, 0.8 + i as f32 * 1.4, s * 8.15), Vec3::new(0.18, 0.6, 0.18), m, 0.3);
        }
    }
    // Header strip.
    for i in 0..7 {
        p(&mut v, Vec3::new(59.4, 7.25, -6.0 + i as f32 * 2.0), Vec3::new(0.18, 0.2, 0.85), m, 0.3);
    }
    // Apron path lights (both sides of the walk line z=+-2.2, x 62..96).
    for i in 0..6 {
        let x = 64.0 + i as f32 * 6.0;
        for s in [-1.0f32, 1.0] {
            p(&mut v, Vec3::new(x, 0.35, s * 2.2), Vec3::new(0.22, 0.35, 0.22),
              if door01 > 0.6 { atlas::SAFETY_YELLOW } else { atlas::METAL }, 0.35);
        }
    }
    v
}

/// All overlay geometry for time t (feature cut). Root defaults to
/// the director's root_x so callers need only pass t + shot scalars.
pub fn overlay_meshes(t: f32, reactor01: f32, act: usize, door01: f32, dust_density: f32) -> Vec<BoxMesh> {
    let root_x = feature_root_x(t);
    let mut v = reactor_vein(t, root_x, reactor01);
    v.extend(rune_panels(t, root_x, act));
    v.extend(heat_plates(t, root_x, reactor01));
    v.extend(footfall_dust(t, root_x, dust_density));
    v.extend(door_glow(door01));
    let _ = TITAN_X;
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlay_deterministic_and_finite() {
        for t in [0.0f32, 40.0, 120.0, 250.0, 380.0, 470.0, 539.0] {
            let a = overlay_meshes(t, 0.8, crate::titan_feature::feature_act(t), 0.9, 0.7);
            let b = overlay_meshes(t, 0.8, crate::titan_feature::feature_act(t), 0.9, 0.7);
            assert_eq!(a.len(), b.len(), "t={t}");
            assert!(!a.is_empty());
            for m in &a {
                assert!(m.center.x.is_finite() && m.center.y.is_finite() && m.center.z.is_finite());
                assert!(m.half.x > 0.0 && m.half.y > 0.0 && m.half.z > 0.0);
            }
        }
    }
    #[test]
    fn vein_pulses_over_time() {
        // Lit-cell count must vary across the heartbeat window.
        let counts: Vec<usize> = (0..8).map(|i| {
            reactor_vein(i as f32 * 0.4, TITAN_X, 1.0)
                .iter().filter(|m| m.material == atlas::REACTOR_CORE).count()
        }).collect();
        let (mn, mx) = (*counts.iter().min().unwrap(), *counts.iter().max().unwrap());
        assert!(mx > mn, "vein never pulses: {counts:?}");
    }
    #[test]
    fn dust_only_while_walking() {
        assert!(footfall_dust(40.0, TITAN_X, 0.8).is_empty());
        assert!(footfall_dust(320.0, 48.0, 0.8).is_empty()); // threshold pause
        assert!(!footfall_dust(200.0, 30.0, 0.8).is_empty());
    }
}
