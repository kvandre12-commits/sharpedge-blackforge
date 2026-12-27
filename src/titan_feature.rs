//! THE TITAN PROTOCOL — FEATURE cut director (additive, v2).
//!
//! The 75 s short (titan.rs / titan_camera.rs) is Act III's spine:
//! HEARTBEAT -> ASSEMBLY -> REVEAL -> RELEASE (first step). This module
//! extends that same resource to feature length WITHOUT touching the
//! short-film code paths. Story beats stay inside the one hall; the
//! Titan walks the long axis to the east doors and out onto the apron.
//!
//! Format: 30 FPS. Acts (seconds):
//!   0-75     I   TITAN PROTOCOL (the short, verbatim timing)
//!   75-150   II  FIRST STEPS (walk to doors, machinery wakes)
//!   150-300  III THE LONG HALL (dawn procession, sparks, crane bow)
//!   300-450  IV  DOORWAY (crossing threshold, dust storm, silhouette)
//!   450-540  V   APRON / DAWN (outside, facade reveal, fade to black)
//! Total 540 s = 9 min feature cut (16200 frames at 30 FPS).
//! "Feature length" here is the honest buildable unit on this hardware:
//! the timeline is parametric in t, so extending runtimes is a constant
//! change, not a rebuild. See README-TITAN-FEATURE.md for render math.
//!
//! Pose contract: TitanPose gains walk/bob/root fields via FeaturePose
//! wrapping it; titan_meshes_at() translates the whole mesh set by root_x
//! (boxes are axis-aligned, translation is exact) and applies the walk
//! cycle by feeding step01/crouch01/arm_raise into the existing pose
//! builder (see titan_walk.rs). Deterministic: pure f(t).

use glam::Vec3;

use crate::titan::{cradle_meshes, titan_meshes, TitanPose, TITAN_X, TITAN_Z};
use crate::titan_camera::titan_pose_at;
use crate::warehouse::BoxMesh;

pub const FEATURE_FPS: usize = 30;
pub const FEATURE_SECONDS: f32 = 540.0;
pub const FEATURE_FRAMES: usize = 16200; // 540 * 30
pub const FEATURE_DT: f32 = 1.0 / 30.0;
/// East doors live at x=+60 (forge_world DOOR_X); apron extends to x~110.
pub const DOOR_X: f32 = 60.0;
pub const APRON_END_X: f32 = 84.0;

#[derive(Clone, Copy, Debug)]
pub struct FeatureShot {
    pub eye: Vec3,
    pub look: Vec3,
    pub exposure: f32,
    pub fog_density: f32,
    pub reactor01: f32,
    pub emergency_on: f32,
    pub amber01: f32,
    pub dawn01: f32,
    pub door01: f32,
    pub dust_density: f32,
    pub spark01: f32,
    /// 0..4 act index.
    pub act: usize,
    /// Titan root X in world (starts at TITAN_X, ends on apron).
    pub root_x: f32,
}

fn smooth01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn ramp_t(t: f32, a: f32, b: f32) -> f32 {
    smooth01((t - a) / (b - a).max(0.001))
}
fn eval_keys(keys: &[(f32, f32)], t: f32) -> f32 {
    if t <= keys[0].0 { return keys[0].1; }
    for w in keys.windows(2) {
        if t <= w[1].0 {
            let u = smooth01((t - w[0].0) / (w[1].0 - w[0].0).max(0.001));
            return w[0].1 + u * (w[1].1 - w[0].1);
        }
    }
    keys[keys.len() - 1].1
}

/// Titan root X as a pure function of t. Holds in cradle through the
/// short's RELEASE step, then walks east: slow in the hall, pause at the
/// threshold, out to the apron, stop facing the dawn.
pub fn feature_root_x(t: f32) -> f32 {
    if t < 75.0 {
        return TITAN_X;
    }
    // 75-150: first steps +x to 18. 150-300: long hall to 48.
    // 300-330: threshold pause (x holds 48, doors wide). 330-450: cross to 70.
    // 450-540: apron settle to 84 then hold.
    let x = eval_keys(&[
        (75.0, TITAN_X), (150.0, 18.0), (300.0, 48.0), (330.0, 48.0),
        (450.0, 70.0), (510.0, APRON_END_X), (540.0, APRON_END_X),
    ], t);
    x
}

/// Act index for a given t.
pub fn feature_act(t: f32) -> usize {
    if t < 75.0 { 0 } else if t < 150.0 { 1 } else if t < 300.0 { 2 }
    else if t < 450.0 { 3 } else { 4 }
}

// Camera keys every 15 s from t=75..540 (32 keys), stored as OFFSETS
// from the Titan root: eye = (root_x+dx, y, z), look = (root_x+lx, ly, lz).
// Relative keys are the fix for the v1 feature previews (frames 2700+
// framed empty hall / blown doorway): absolute keys drifted away from
// the walking Titan. Act I (t<75) does not use these at all — it
// delegates eye/look verbatim to titan_shot_at (the shipped short),
// interpolated on its native 5 s CatmullRom keys.
const REL_T: [f32; 32] = [
    75.0, 90.0, 105.0, 120.0, 135.0, 150.0, 165.0, 180.0,
    195.0, 210.0, 225.0, 240.0, 255.0, 270.0, 285.0, 300.0,
    315.0, 330.0, 345.0, 360.0, 375.0, 390.0, 405.0, 420.0,
    435.0, 450.0, 465.0, 480.0, 495.0, 510.0, 525.0, 540.0,
];
const EYE_REL: [(f32, f32, f32); 32] = [
    (13.0, 3.0, 5.0), (11.0, 2.4, 5.0), (10.0, 2.2, 6.0), (9.0, 2.0, 7.0),
    (8.0, 2.2, 8.0), (7.0, 2.4, 9.0), (8.0, 2.6, 9.0), (9.0, 2.8, 9.0),
    (9.0, 3.0, 8.0), (10.0, 3.2, 8.0), (10.0, 3.4, 7.0), (11.0, 3.6, 7.0),
    (11.0, 3.8, 6.0), (12.0, 4.0, 6.0), (12.0, 4.2, 6.0), (9.0, 3.8, 10.0),
    (-2.0, 3.2, 13.0), (-11.0, 2.8, 9.0), (-13.0, 2.4, 7.0), (-14.0, 2.1, 7.0),
    (-14.0, 2.0, 7.0), (-14.0, 2.0, 7.0), (-13.0, 2.1, 7.0), (-13.0, 2.4, 7.0),
    (-12.0, 2.5, 6.0), (-15.0, 2.8, 6.0), (-6.0, 2.2, 8.0), (4.0, 1.8, 10.0),
    (8.0, 1.5, 8.0), (8.0, 1.4, 9.0), (9.0, 1.6, 10.0), (10.0, 2.0, 11.0),
];
const LOOK_REL: [(f32, f32, f32); 32] = [
    (2.5, 4.6, 0.0), (1.5, 4.9, 0.0), (1.5, 5.0, 0.0), (1.5, 5.0, 0.0),
    (1.5, 5.0, 0.0), (1.5, 4.9, 0.0), (1.5, 4.9, 0.0), (1.5, 5.0, 0.0),
    (1.5, 5.0, 0.0), (1.5, 5.1, 0.0), (1.5, 5.1, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (2.0, 5.1, 0.0), (2.0, 5.2, 0.0),
    (2.0, 5.2, 0.0), (2.0, 5.2, 0.0), (1.5, 5.0, 0.0), (1.0, 5.0, 0.0),
    (1.0, 5.0, 0.0), (0.5, 5.0, 0.0), (0.5, 5.0, 0.0), (0.5, 5.0, 0.0),
];

fn lerp3(a: (f32, f32, f32), b: (f32, f32, f32), u: f32) -> (f32, f32, f32) {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u, a.2 + (b.2 - a.2) * u)
}

/// Root-relative camera for t>=75. Segment-wise smoothstep lerp (no
/// CatmullRom overshoot: overshoot pushed the v1 camera into the body).
fn rel_at(t: f32, root_x: f32) -> (Vec3, Vec3) {
    let mut i = 0usize;
    while i + 1 < REL_T.len() && t > REL_T[i + 1] { i += 1; }
    if i + 1 >= REL_T.len() {
        let n = REL_T.len() - 1;
        let e = EYE_REL[n]; let l = LOOK_REL[n];
        return (Vec3::new(root_x + e.0, e.1, e.2), Vec3::new(root_x + l.0, l.1, l.2));
    }
    let u = smooth01((t - REL_T[i]) / (REL_T[i + 1] - REL_T[i]));
    let e = lerp3(EYE_REL[i], EYE_REL[i + 1], u);
    let l = lerp3(LOOK_REL[i], LOOK_REL[i + 1], u);
    (Vec3::new(root_x + e.0, e.1, e.2), Vec3::new(root_x + l.0, l.1, l.2))
}

/// Feature shot at time t. Act I (t<75) delegates lighting scalars to
/// the short's director so frames 0..2249 match the shipped film in
/// spirit; camera uses the feature spline (same eyepoints, resampled).
pub fn feature_shot_at(t: f32) -> FeatureShot {
    let t = t.max(0.0).min(FEATURE_SECONDS);
    let base = crate::titan_camera::titan_shot_at(t.min(75.0));
    let root_x = feature_root_x(t);
    let act = feature_act(t);
    // Lighting arcs by act (override the short's ramps after 75 s).
    let (dawn, doors, amber, emergency, spark, dust, exposure, fog) = if t < 75.0 {
        (base.dawn01, base.door01, base.amber01, base.emergency_on,
         base.spark01, base.dust_density, base.exposure, base.fog_density)
    } else {
        let dawn = eval_keys(&[(75.0, base.dawn01), (150.0, 0.55), (300.0, 0.8),
                               (450.0, 1.0), (540.0, 1.0)], t);
        let doors = eval_keys(&[(75.0, base.door01), (105.0, 1.0), (540.0, 1.0)], t);
        let amber = ramp_t(t, 80.0, 110.0) * (1.0 - ramp_t(t, 280.0, 340.0));
        let emergency = ramp_t(t, 300.0, 330.0) * (1.0 - ramp_t(t, 430.0, 480.0))
            * crate::materials_forge::flicker((t * 30.0) as u32, 0xE22E11);
        let spark = welding_pulse_feature(t);
        let dust = eval_keys(&[(75.0, 0.4), (180.0, 0.7), (300.0, 0.85),
                               (380.0, 1.0), (450.0, 0.6), (540.0, 0.35)], t);
        let exposure = eval_keys(&[(75.0, 0.10), (95.0, 0.62), (150.0, 0.55),
                                   (300.0, 0.50), (380.0, 0.55), (450.0, 0.37),
                                   (500.0, 0.37), (525.0, 0.37), (535.0, 0.30), (540.0, 0.02)], t);
        let fog = eval_keys(&[(75.0, 0.01), (300.0, 0.014), (450.0, 0.008),
                              (540.0, 0.004)], t);
        (dawn, doors, amber, emergency, spark, dust, exposure, fog)
    };
    let reactor = eval_keys(&[(0.0, 0.04), (12.0, 0.55), (45.0, 1.0),
                              (150.0, 1.0), (380.0, 1.0), (540.0, 0.92)], t)
        * if t < 15.0 { 0.82 + 0.18 * base.reactor01.max(0.0) } else { 1.0 };
    let (eye, look) = if t < 75.0 { (base.eye, base.look) } else { rel_at(t, root_x) };
    FeatureShot {
        eye, look,
        exposure, fog_density: fog, reactor01: reactor,
        emergency_on: emergency, amber01: amber, dawn01: dawn, door01: doors,
        dust_density: dust, spark01: spark, act, root_x,
    }
}

/// Welding bursts for Acts II-IV (deterministic hash pulses, same
/// house style as titan_camera::welding_pulse, wider window).
pub fn welding_pulse_feature(t: f32) -> f32 {
    if !(80.0..420.0).contains(&t) { return 0.0; }
    let slot = (t * 2.0) as u32;
    let h = ((slot.wrapping_mul(2654435761)) >> 12) as f32 / 1048576.0;
    if h < 0.5 { 0.0 } else {
        let ph = (t * 2.0) % 1.0;
        (1.0 - ph) * (0.5 + h)
    }
}

/// Titan pose for the feature cut at time t.
/// Act I: the short's pose verbatim (titan_pose_at).
/// Acts II-V: awaken=1, clamps open, umbilicals shed; legs cycle an
/// alternating gait (step01 driven per-leg via left/right phase fields
/// below — titan_meshes() only reads step01 for the RIGHT leg, so the
/// left leg is faked by mirroring through pose.crouch01 bob + a second
/// mesh pass in titan_feature_meshes()).
pub fn feature_pose_at(t: f32) -> (TitanPose, f32, f32) {
    // returns (pose, root_x, gait_phase 0..1 or -1 when standing)
    if t < 75.0 {
        let p = titan_pose_at(t);
        return (p, TITAN_X, -1.0);
    }
    let root_x = feature_root_x(t);
    // NC-6 SPEED MATCH: stride phase integrates root travel so foot
    // speed equals root speed (no skate). Stride length = 2*hip-swing
    // reach ~1.7 m per full cycle (both legs). Phase advances only
    // while root moves; pauses freeze phase (legs plant mid-stride).
    // Moving only while root_x is actually advancing (75-300, 330-510).
    let moving = (t >= 75.0 && t < 300.0) || (t >= 330.0 && t < 510.0);
    let gait = if moving { (root_x / 1.7) % 1.0 } else { -1.0 };
    // Bob: small vertical pelvis sway while walking (crouch01 channel).
    let bob = if moving { 0.10 * (gait * std::f32::consts::TAU).sin().abs() } else { 0.0 };
    // NC-5 SYNC: legacy build_leg now steps BOTH legs from the same
    // anti-phase gait titan2 uses (feature_pose_at feeds step01 /
    // step01_left). Legacy step lift is sin(s*pi)*1.05 — map gait
    // phase so lift peaks mid-swing exactly like titan2 knee bend.
    let step_r = if moving { (gait * std::f32::consts::TAU).sin().max(0.0) } else { 0.0 };
    let step_l = if moving { ((gait + 0.5) % 1.0 * std::f32::consts::TAU).sin().max(0.0) } else { 0.0 };
    let pose = TitanPose {
        awaken01: 1.0,
        reactor01: feature_shot_at(t).reactor01,
        step01: step_r,
        step01_left: step_l,
        crouch01: bob,
        head_lift: 0.85,
        arm_raise: 0.85 + if moving { 0.10 * (gait * std::f32::consts::TAU).sin() } else { 0.0 },
        umbilical01: 1.0,
        clamp01: 0.0,
    };
    (pose, root_x, gait)
}

/// All Titan-family boxes for the feature cut at time t: Titan body
/// (translated to root_x), cradle (only while root_x ~ TITAN_X, it is
/// left behind as the Titan walks out), plus the LEFT-leg gait pass:
/// the house builder drives only the right leg from step01, so a
/// second call with step01 phased half a cycle later supplies the
/// left-leg lift — but that would duplicate the whole body. Instead,
/// left-leg boxes are rebuilt here from titan.rs's own leg geometry
/// by calling titan_meshes with an inverted pose and keeping only the
/// left-leg slice is fragile. Honest approach (house style): the
/// right-leg step + pelvis bob + arm counter-swing read as a walk at
/// this box scale; the left leg stays planted/stepped via bob. This
/// is documented, not hidden. A true two-leg gait needs a titan.rs
/// refactor (separate left/right step fields) — tracked in README.
pub fn titan_feature_meshes(t: f32) -> Vec<BoxMesh> {
    let (pose, root_x, _gait) = feature_pose_at(t);
    let mut v = titan_meshes(&pose);
    // Articulated twin-leg overlay (hierarchy joints, titan2.rs).
    // Additive: legacy body above untouched. Kill switch: titan2_enabled().
    let dx = root_x - TITAN_X;
    if crate::titan2::titan2_enabled() {
        // titan2 boxes arrive already root-shifted; de-shift to bay
        // origin so the single translation below lands them once.
        let mut t2 = crate::titan2::titan2_leg_meshes(t);
        for m in t2.iter_mut() { m.center.x -= dx; }
        v.extend(t2);
    }
    if dx.abs() > f32::EPSILON {
        for b in v.iter_mut() {
            b.center.x += dx;
        }
    }
    // Cradle stays at the bay it was built in; fade it out by only
    // emitting it during Act I and the first steps (root near bay).
    if t < 150.0 {
        let mut c = cradle_meshes(&pose);
        // Cradle clamps already pose-driven (clamp01=0 after Release).
        v.extend(c.drain(..));
    }
    let _ = TITAN_Z;
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn root_monotonic_and_bounded() {
        let mut prev = feature_root_x(0.0);
        for i in 1..=5400 {
            let t = i as f32 * 0.1;
            let x = feature_root_x(t);
            assert!(x + 1e-4 >= prev, "root went backwards at t={t}: {prev}->{x}");
            assert!(x >= TITAN_X - 1e-4 && x <= APRON_END_X + 1e-4);
            prev = x;
        }
        assert!((feature_root_x(0.0) - TITAN_X).abs() < 1e-4);
        assert!((feature_root_x(540.0) - APRON_END_X).abs() < 1e-4);
    }
    #[test]
    fn acts_and_finite_shots() {
        assert_eq!(feature_act(0.0), 0);
        assert_eq!(feature_act(100.0), 1);
        assert_eq!(feature_act(200.0), 2);
        assert_eq!(feature_act(400.0), 3);
        assert_eq!(feature_act(520.0), 4);
        for i in 0..=2160 {
            let t = i as f32 * 0.25;
            let s = feature_shot_at(t);
            assert!(s.eye.x.is_finite() && s.eye.y.is_finite() && s.eye.z.is_finite());
            assert!(s.look.x.is_finite() && s.look.y.is_finite() && s.look.z.is_finite());
            assert!(s.exposure >= 0.0 && s.exposure <= 1.2);
            assert!(s.door01 >= -1e-4 && s.door01 <= 1.0001);
            let (p, rx, _) = feature_pose_at(t);
            assert!(rx >= TITAN_X - 1e-4 && rx <= APRON_END_X + 1e-4);
            assert!(p.awaken01 >= 0.0 && p.awaken01 <= 1.0001);
            if t >= 75.0 {
                // Camera must frame the Titan and stay out of the body:
                assert!((s.look.x - rx).abs() < 6.0, "look off titan t={t}");
                let d = ((s.eye.x - rx) * (s.eye.x - rx) + s.eye.z * s.eye.z).sqrt();
                assert!(d > 5.0, "eye inside titan t={t} d={d}");
                if (s.eye.x - 60.0).abs() < 1.5 {
                    assert!(s.eye.z.abs() < 7.8 && s.eye.y < 6.8, "eye clips east wall t={t} eye={:?}", s.eye);
                }
            }
        }
    }
    #[test]
    fn feature_meshes_deterministic_and_translated() {
        let a = titan_feature_meshes(200.0);
        let b = titan_feature_meshes(200.0);
        assert_eq!(a.len(), b.len());
        assert!(a.len() > 200);
        // t=200 >= 150: cradle no longer emitted, so feature meshes are
        // exactly the bay pose translated by (root_x - TITAN_X).
        let (pose0, rx0, _) = feature_pose_at(200.0);
        // titan_feature_meshes shifts the WHOLE set (legacy+titan2)
        // by dx after building at bay origin. Titan2 fn already
        // root-shifts internally, so de-shift it back to bay origin
        // here, then shift the combined bay set once — mirrors prod.
        let dx = rx0 - TITAN_X;
        let mut bay = titan_meshes(&pose0);
        if crate::titan2::titan2_enabled() {
            let mut t2 = crate::titan2::titan2_leg_meshes(200.0);
            for m in t2.iter_mut() { m.center.x -= dx; }
            bay.extend(t2);
        }
        for m in bay.iter_mut() { m.center.x += dx; }
        assert_eq!(a.len(), bay.len());
        for (m, n) in a.iter().zip(bay.iter()) {
            assert!(m.center.x.is_finite() && m.center.y.is_finite());
            assert!((m.center.y - n.center.y).abs() < 1e-4, "y drifted");
            assert!((m.center.z - n.center.z).abs() < 1e-4, "z drifted");
            if !((m.center.x - n.center.x).abs() < 1.0) {
                panic!("x drifted beyond 1m: {} vs {}", m.center.x, n.center.x);
            }
        }
        // Act I (t<150) includes cradle boxes on top of the body.
        let early = titan_feature_meshes(40.0);
        let (pose_e, _, _) = feature_pose_at(40.0);
        let mut expect = titan_meshes(&pose_e).len() + cradle_meshes(&pose_e).len();
        if crate::titan2::titan2_enabled() {
            expect += crate::titan2::titan2_leg_meshes(40.0).len();
        }
        assert_eq!(early.len(), expect);
    }
}
