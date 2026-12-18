//! Optional in-game frame timing; no GPU waits or display-driver probes.
pub struct Profile {
    target: usize,
    samples: Vec<[f64; 3]>,
    warmup: usize,
}
impl Profile {
    pub fn new(frames: usize) -> Self {
        Self {
            target: frames.max(120),
            samples: Vec::with_capacity(frames.max(120)),
            warmup: 90,
        }
    }
    pub fn record(&mut self, update_ms: f64, draw_ms: f64, frame_ms: f64) -> bool {
        if self.warmup > 0 {
            self.warmup -= 1;
            return false;
        }
        self.samples.push([update_ms, draw_ms, frame_ms]);
        if self.samples.len() < self.target {
            return false;
        }
        let metrics: Vec<_> = (0..3)
            .map(|i| {
                let mut values: Vec<_> = self.samples.iter().map(|s| s[i]).collect();
                values.sort_by(f64::total_cmp);
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                serde_json::json!({
                    "mean_ms": mean, "p95_ms": values[values.len()*95/100],
                    "p99_ms": values[values.len()*99/100], "max_ms": values[values.len()-1]
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "frames":self.samples.len(), "warmup_frames":90,
                "width":unsafe{raylib_sys::GetScreenWidth()},
                "height":unsafe{raylib_sys::GetScreenHeight()},
                "frame_cap":crate::platform::frame_cap(),
                "update":metrics[0], "draw_and_upload":metrics[1], "frame_including_present_wait":metrics[2],
                "loop_fps":1000.0 / metrics[2]["mean_ms"].as_f64().unwrap(),
                "mesh_buffers":std::env::var("SAVANNA_MESH_BUFFERS").unwrap_or_else(|_|"4".into()),
                "indexed_effects": std::env::var("SAVANNA_EXPAND_MESHES").is_ok_and(|v| v=="0"),
                "actor_stream": !std::env::var("SAVANNA_ACTOR_STREAM").is_ok_and(|v| v=="0"),
                "msaa_override":std::env::var("SAVANNA_MSAA").ok(),
                "msaa_requested": unsafe { raylib_sys::IsWindowState(raylib_sys::ConfigFlags::FLAG_MSAA_4X_HINT as u32) },
                "measurement":"raylib frame loop; physical panel presentation is not measured"
            })
        );
        true
    }
}
