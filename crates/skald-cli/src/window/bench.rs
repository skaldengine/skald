//! Messlauf für `--bench`: jedes Bild einzeln, denn Mittelwerte verstecken Ruckler.
use crate::engine::measure::r2;
use serde_json::{Value, json};

#[derive(Default)]
pub struct Bench {
    /// Bildabstand, CPU, GPU (ms), Auflösung
    pub frames: Vec<[f32; 4]>,
}
impl Bench {
    pub fn seconds(&self) -> f32 {
        self.frames.iter().map(|f| f[0]).sum::<f32>() / 1000.0
    }
    pub fn report(&self, gpu: &str, size: [u32; 2]) -> Value {
        let n = self.frames.len().max(1) as f32;
        let avg = |i: usize| self.frames.iter().map(|f| f[i]).sum::<f32>() / n;
        let mut t: Vec<f32> = self.frames.iter().map(|f| f[0]).collect();
        t.sort_by(|a, b| b.total_cmp(a));
        let k = (t.len() / 100).max(1).min(t.len());
        let low = t[..k].iter().sum::<f32>() / k.max(1) as f32;
        json!({
            "gpu": gpu, "output": size, "seconds": r2(avg(0) * n / 1000.0), "frames": self.frames.len(),
            "fps": r2(1000.0 / avg(0).max(1e-3)), "fps_1_percent_low": r2(1000.0 / low.max(1e-3)),
            "slowest_frame_ms": r2(t.first().copied().unwrap_or(0.0)),
            "cpu_ms": r2(avg(1)), "gpu_ms": r2(avg(2)), "render_scale": r2(avg(3)),
        })
    }
}
