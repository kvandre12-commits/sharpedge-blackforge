//! BLACK FORGE II CLI — film range renderer only.
//!
//!   --titan           75 s short, 2250 frames @30fps (default range)
//!   --titan-feature   540 s feature cut, 16200 frames @30fps
//!   --blackforge      45 s hall tour, 2700 frames @60fps
//!
//! Flags (all modes): --frames-dir <p> --checkpoint <p>
//!   --start-frame <n> --max-frames <n> --width <n> --height <n>
//!
//! Frames are `frame_{f:06}.png` in --frames-dir, written tmp+rename.
//! Re-running skips existing frames (checkpoint/resume). Exit 0 on
//! completion, 1 with a typed failure on stderr.

use std::path::Path;

fn arg(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}
fn arg_usize(args: &[String], flag: &str, default: usize) -> usize {
    arg(args, flag).and_then(|v| v.parse().ok()).unwrap_or(default)
}
fn arg_u32(args: &[String], flag: &str, default: u32) -> u32 {
    arg(args, flag).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let w = arg_u32(&args, "--width", 1920);
    let h = arg_u32(&args, "--height", 1080);
    let start = arg_usize(&args, "--start-frame", 0);

    let (mode, frames_dir, default_count, run): (
        &str,
        String,
        usize,
        fn(&Path, &Path, usize, usize, u32, u32) -> Result<sharpedge_blackforge::blackforge::ForgeStats, String>,
    ) = if args.iter().any(|a| a == "--titan-feature") {
        (
            "titan-feature",
            arg(&args, "--frames-dir").unwrap_or_else(|| "titan-feature-frames".into()),
            sharpedge_blackforge::titan_feature::FEATURE_FRAMES,
            sharpedge_blackforge::blackforge::run_titan_feature_range,
        )
    } else if args.iter().any(|a| a == "--blackforge") {
        (
            "blackforge",
            arg(&args, "--frames-dir").unwrap_or_else(|| "blackforge-frames".into()),
            sharpedge_blackforge::blackforge::BF_FRAMES,
            sharpedge_blackforge::blackforge::run_blackforge_range,
        )
    } else if args.iter().any(|a| a == "--titan") {
        (
            "titan",
            arg(&args, "--frames-dir").unwrap_or_else(|| "titan-frames".into()),
            sharpedge_blackforge::titan_camera::TITAN_FRAMES,
            sharpedge_blackforge::blackforge::run_titan_range,
        )
    } else {
        eprintln!("usage: sharpedge-blackforge (--titan | --titan-feature | --blackforge) [--frames-dir P] [--checkpoint P] [--start-frame N] [--max-frames N] [--width N] [--height N]");
        std::process::exit(2);
    };

    let checkpoint = arg(&args, "--checkpoint")
        .unwrap_or_else(|| format!("{frames_dir}/checkpoint.json"));
    let count = arg_usize(&args, "--max-frames", default_count);
    let cp_path = Path::new(&checkpoint);
    if let Some(parent) = cp_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match run(Path::new(&frames_dir), cp_path, start, count, w, h) {
        Ok(s) => {
            let doc = serde_json::json!({
                "mode": mode,
                "target_frames": start + count,
                "start_frame": start,
                "frames_completed_total": s.frames_completed_total,
                "frames_rendered_this_run": s.frames_rendered_this_run,
                "frames_skipped_existing": s.frames_skipped_existing,
                "render_secs_this_run": s.render_secs,
                "mean_frame_ms": s.mean_frame_ms,
                "width": s.width, "height": s.height,
                "adapter": s.adapter_info, "backend": s.backend,
                "is_software": s.is_software,
                "peak_rss_kb": sharpedge_blackforge::blackforge::peak_rss_kb(),
            });
            println!("{}", serde_json::to_string_pretty(&doc).unwrap());
        }
        Err(e) => {
            eprintln!("typed failure ({mode}): {e}");
            std::process::exit(1);
        }
    }
}
