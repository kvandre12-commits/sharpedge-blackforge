//! BLACK FORGE II — THE TITAN PROTOCOL (clean extraction).
//!
//! Deterministic box-geometry film engine: a colossal mech built from
//! axis-aligned boxes, posed by pure functions of time, rendered with
//! wgpu HDR (PBR-ish GGX, shadows, bloom, TAA) on CPU Vulkan
//! (llvmpipe) or any wgpu adapter. No assets on disk: textures are
//! procedural (`atlas.rs`), geometry is procedural (`forge_world.rs`,
//! `titan.rs`). This crate is the film only — the governed-asset
//! engine it was extracted from stays in SharpEdge-Engine v0.4.
//!
//! Films:
//!   - Short  (75 s, 2250f @30fps): `titan` + `titan_camera`
//!   - Feature (540 s, 16200f @30fps): `titan_feature` + `titan_overlay`
//!     (overlay = the additive "something over top" box layer)
//!   - Hall tour (45 s, 2700f @60fps): `forge_camera` + `forge_world`
//!
//! Range rendering lives in `blackforge.rs`
//! (`run_titan_range`, `run_titan_feature_range`, `run_blackforge_range`):
//! checkpointed PNG frames `frame_{f:06}.png`, tmp+rename, resumable,
//! byte-identical re-renders (frame is a pure function of index).

pub mod atlas;
pub mod blackforge;
pub mod character;
pub mod forge_camera;
pub mod forge_world;
pub mod hierarchy;
pub mod materials_forge;
pub mod post_hdr;
pub mod props;
pub mod render;
pub mod render_draw;
pub mod render_hdr;
pub mod scene;
pub mod shaders;
pub mod shaders_hdr;
pub mod titan;
pub mod titan2;
pub mod titan_camera;
pub mod titan_feature;
pub mod titan_overlay;
pub mod warehouse;
