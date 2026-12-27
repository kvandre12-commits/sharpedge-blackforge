//! TITAN2 — articulated leg overlay on hierarchy joints.
//!
//! Additive twin-leg gait layer (engineering contract, 2026-12-27).
//! The legacy titan_meshes() body stays byte-identical; this module
//! emits ONLY slim articulated shin/knee/foot assemblies that ride
//! proud of the legacy legs' front faces (+X) and articulate with
//! TRUE rotations on both legs in anti-phase. Built on
//! hierarchy::Node (commission #1) — first production use of it.
//!
//! Why overlay, not replace (honest): replacing build_leg outright
//! removes armor mass the Art Director approved (Act I silhouette
//! PASS). Slim overlay shins + knee discs + toe slabs read as
//! jointed machinery over the block legs, exactly the
//! destroy/create-without-touching-base doctrine. Deleting this
//! file + its one call site in titan_feature_meshes restores v1.
//!
//! Gait (pure f(t), degrees):
//!   stride period 3.0 s. Phase per leg: right = gait, left = gait+0.5.
//!   hip swing  = 14deg * cos(2pi*phase)         (about Z axis)
//!   knee bend  = 26deg * max(0, sin(2pi*phase)) (lift half-cycle)
//!   ankle flex = -0.6 * knee bend
//! Thigh node rotates about hip pivot; knee child about knee pivot;
//! foot child about ankle pivot. Forward = +X (walk direction).
//! Rotation about Z swings in the XY plane. Glam positive Z takes a
//! hanging -Y point to +X (forward, walk direction).
//!
//! Act I (t<75): joints rest neutral except dormant slouch fold
//! (knee bend from awaken01, mirroring legacy leg crouch).

use glam::Vec3;

use crate::atlas;
use crate::hierarchy::{Node, Transform};
use crate::titan::TITAN_X;
use crate::titan_feature::feature_pose_at;
use crate::warehouse::BoxMesh;

fn bx(c: Vec3, h: Vec3, m: u32, uv: f32) -> BoxMesh {
    BoxMesh::new(c, h, m, uv)
}

/// One articulated leg: hip(z) -> thigh boxes -> knee(z) -> shin ->
/// ankle(z) -> foot/toes. Local origin at hip joint, +X forward.
fn leg_node(side_z: f32, hip_y: f32, hip_swing: f32, knee_bend: f32, ankle_flex: f32) -> Node {
    let ds = atlas::DARK_STEEL;
    let mt = atlas::METAL;
    let sy = atlas::SAFETY_YELLOW;
    let lp = atlas::REACTOR_CORE;
    // Thigh (local, hangs -Y from hip): main beam + front plate +
    // hazard block + side piston hint.
    let thigh = vec![
        bx(Vec3::new(0.0, -0.95, 0.0), Vec3::new(0.72, 0.95, 0.88), ds, 0.45),
        bx(Vec3::new(0.82, -0.95, 0.0), Vec3::new(0.20, 0.80, 0.72), mt, 0.45),
        bx(Vec3::new(-0.74, -0.55, 0.0), Vec3::new(0.18, 0.50, 0.62), sy, 0.4),
        bx(Vec3::new(0.0, -0.95, side_z.signum() * 0.95), Vec3::new(0.30, 0.85, 0.14), mt, 0.45),
    ];
    // Shin (local, hangs -Y from knee): slim articulated guard +
    // emissive status tile that tracks the joint (reads in profile).
    let shin = vec![
        bx(Vec3::new(0.0, -0.80, 0.0), Vec3::new(0.30, 0.80, 0.46), mt, 0.45),
        bx(Vec3::new(0.34, -0.80, 0.0), Vec3::new(0.12, 0.68, 0.40), ds, 0.45),
        bx(Vec3::new(0.52, -0.45, 0.0), Vec3::new(0.08, 0.16, 0.24), lp, 0.3),
        bx(Vec3::new(-0.34, -0.80, 0.0), Vec3::new(0.10, 0.70, 0.16), ds, 0.45),
    ];
    // Foot (local, extends +X from ankle): slab + toes + heel.
    let foot = vec![
        bx(Vec3::new(0.55, -0.14, 0.0), Vec3::new(1.25, 0.30, 0.84), ds, 0.45),
        bx(Vec3::new(1.85, -0.22, -0.52), Vec3::new(0.32, 0.26, 0.40), mt, 0.45),
        bx(Vec3::new(1.85, -0.22, 0.0), Vec3::new(0.32, 0.26, 0.40), mt, 0.45),
        bx(Vec3::new(1.85, -0.22, 0.52), Vec3::new(0.32, 0.26, 0.40), mt, 0.45),
        bx(Vec3::new(-0.55, -0.10, 0.0), Vec3::new(0.45, 0.28, 0.66), ds, 0.45),
    ];
    let ankle = Node::leaf(
        Transform::rotated(Vec3::new(0.0, -1.60, 0.0), Vec3::new(0.0, 0.0, ankle_flex)),
        foot,
    );
    let knee = Node::joint(
        Transform::rotated(Vec3::new(0.0, -1.90, 0.0), Vec3::new(0.0, 0.0, knee_bend)),
        vec![Node::leaf(Transform::new(Vec3::ZERO), shin), ankle],
    );
    Node::joint(
        Transform::rotated(Vec3::new(0.0, hip_y, side_z), Vec3::new(0.0, 0.0, hip_swing)),
        vec![Node::leaf(Transform::new(Vec3::ZERO), thigh), knee],
    )
}

/// Joint angles (hip_swing, knee_bend, ankle_flex) in degrees for one
/// leg at gait phase p in [0,1). Knee bends only in the lift half.
pub fn gait_angles(p: f32) -> (f32, f32, f32) {
    let a = p * std::f32::consts::TAU;
    let hip = 14.0 * a.cos();
    let knee = 26.0 * a.sin().max(0.0);
    (hip, knee, -0.6 * knee) // ankle counter-rot keeps foot flat
}

/// Articulated leg overlay boxes at time t (world space, root-shifted
/// to match titan_feature_meshes translation). Hip height mirrors
/// titan_meshes: hip_y = pelvis_y - 0.45 with pelvis from pose.
/// Dormant fold: knee bend (1-awaken)*18deg so Act I still reads
/// seated; walking windows use full gait. Outside walking windows
/// (threshold pause, final hold) legs rest neutral.
pub fn titan2_leg_meshes(t: f32) -> Vec<BoxMesh> {
    let (pose, root_x, gait) = feature_pose_at(t);
    let pelvis_y = 3.55 + 0.75 * pose.awaken01 - 0.38 * pose.crouch01;
    let hip_y = pelvis_y - 0.45;
    let dx = root_x - TITAN_X;
    let dorm = (1.0 - pose.awaken01) * 18.0;
    // gait phase is root-distance based (NC-6): phase=root_x/1.7.
    let (rh, rk, ra) = if gait >= 0.0 { gait_angles(gait) } else { (0.0, dorm, -0.6 * dorm) };
    let (lh, lk, la) = if gait >= 0.0 {
        gait_angles((gait + 0.5) % 1.0)
    } else { (0.0, dorm, -0.6 * dorm) };
    let right = leg_node(0.95, hip_y, rh, rk, ra);
    let left = leg_node(-0.95, hip_y, lh, lk, la);
    let mut v = right.flatten();
    v.extend(left.flatten());
    if dx.abs() > f32::EPSILON {
        for b in v.iter_mut() { b.center.x += dx; }
    }
    v
}

pub fn titan2_enabled() -> bool { true }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gait_anti_phase_and_finite() {
        for i in 0..60 {
            let p = i as f32 / 60.0;
            let (h1, k1, a1) = gait_angles(p);
            let (h2, k2, _a2) = gait_angles((p + 0.5) % 1.0);
            assert!(h1.is_finite() && k1.is_finite() && a1.is_finite());
            assert!(k1 >= 0.0 && k1 <= 26.0 + 1e-4);
            // anti-phase: hips oppose, exactly one knee bent at a time
            assert!((h1 + h2).abs() < 1e-3, "hips not anti-phase at {p}");
            assert!(k1 * k2 < 1e-6, "both knees bent at {p}: {k1} {k2}");
        }
    }
    #[test]
    fn overlay_deterministic_finite_and_rotated() {
        for t in [0.0f32, 40.0, 90.0, 200.0, 320.0, 400.0, 500.0] {
            let a = titan2_leg_meshes(t);
            let b = titan2_leg_meshes(t);
            assert_eq!(a.len(), b.len(), "t={t}");
            assert!(!a.is_empty());
            for m in &a {
                assert!(m.center.x.is_finite() && m.center.y.is_finite() && m.center.z.is_finite());
                assert!(m.half.x > 0.0 && m.half.y > 0.0 && m.half.z > 0.0);
            }
        }
        // Walking: some boxes carry real rotation (the whole point).
        let walk = titan2_leg_meshes(200.13);
        let ident = glam::Quat::IDENTITY;
        assert!(walk.iter().any(|m| m.rot.angle_between(ident).abs() > 0.01),
            "no rotated boxes while walking — hierarchy not engaged");
        // Both legs present: boxes on both z sides.
        assert!(walk.iter().any(|m| m.center.z > 0.5));
        assert!(walk.iter().any(|m| m.center.z < -0.5));
    }
    #[test]
    fn dormant_fold_and_pause_rest() {
        // t=0 dormant (awaken 0): knee fold engaged -> foot above rest.
        let d0 = titan2_leg_meshes(0.0);
        let rest = titan2_leg_meshes(320.0); // threshold pause, awake, gait -1
        assert_eq!(d0.len(), rest.len());
        let min_y = |v: &[BoxMesh]| v.iter().map(|m| m.center.y - m.half.y).fold(f32::INFINITY, f32::min);
        assert!(min_y(&d0).is_finite() && min_y(&rest).is_finite());
        // Dormant fold measured (python replica of hierarchy math):
        // toe sits 0.15 m HIGHER relative to its own hip than at
        // awake rest (-3.49 vs -3.64), even though the dormant
        // pelvis sits lower in world Y. Assert hip-relative lift.
        let hip_rel_toe = |v: &[BoxMesh], hip_y: f32| v.iter()
            .filter(|m| m.material == atlas::DARK_STEEL && m.half.x > 1.2)
            .map(|m| m.center.y - hip_y).fold(f32::INFINITY, f32::min);
        let d0_lift = hip_rel_toe(&d0, 3.10);
        let rest_lift = hip_rel_toe(&rest, 3.85);
        assert!(d0_lift > rest_lift + 0.03,
            "dormant fold should lift toe rel hip: d0={d0_lift} rest={rest_lift}");
    }
}
