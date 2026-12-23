//! Messlauf für `--bench`: jedes Bild einzeln, denn Mittelwerte verstecken Ruckler.
//! Zu jedem Ruckler steht im Ergebnis, wo die Zeit blieb.
use crate::{
    engine::measure::r2,
    hitch::log::{Frame, Log, slower, usual},
    session::Session,
};
use serde_json::{Value, json};
use skald_gpu::FRAMES;
use std::collections::HashMap;

#[derive(Default)]
pub struct Bench {
    log: Log,
}
impl Bench {
    pub fn push(&mut self, s: &Session, real: f32) {
        // Die ersten Bilder nach dem Laden gehören nicht zum Spiel
        if s.meter.frames.len() > 30 || !self.log.frames.is_empty() {
            self.log.push(s, real);
        }
    }
    pub fn seconds(&self) -> f32 {
        self.log.frames.iter().map(|f| f.real).sum::<f32>() / 1000.0
    }
    pub fn report(&self, gpu: &str, size: [u32; 2]) -> Value {
        // Den letzten Bildern fehlen noch Abstand und Zeiten der Karte
        let all: Vec<&Frame> = self.log.frames.iter().take(self.log.frames.len().saturating_sub(FRAMES)).collect();
        let n = all.len().max(1) as f32;
        let avg = |f: fn(&Frame) -> f32| all.iter().map(|x| f(x)).sum::<f32>() / n;
        let mut t = all.clone();
        t.sort_by(|a, b| b.real.total_cmp(&a.real));
        let k = (t.len() / 100).max(1).min(t.len());
        let low = t[..k].iter().map(|f| f.real).sum::<f32>() / k.max(1) as f32;
        let mid = t.get(t.len() / 2).map_or(0.0, |f| f.real);
        let usual = usual(all.iter().copied());
        let bad = t.iter().filter(|f| f.real > mid * 1.6).count();
        json!({
            "gpu": gpu, "output": size, "seconds": r2(avg(|f| f.real) * n / 1000.0), "frames": all.len(),
            "fps": r2(1000.0 / avg(|f| f.real).max(1e-3)), "fps_1_percent_low": r2(1000.0 / low.max(1e-3)),
            "median_ms": r2(mid), "slowest_frame_ms": r2(t.first().map_or(0.0, |f| f.real)),
            "cpu_ms": r2(avg(|f| f.step)), "draw_ms": r2(avg(|f| f.draw)), "gpu_ms": r2(avg(|f| f.gpu)),
            "render_scale": r2(avg(|f| f.scale)),
            "stutters": bad,
            "slowest": t.iter().take(12.min(bad.max(3))).map(|f| slow(f, &usual)).collect::<Vec<_>>(),
        })
    }
}
/// Ein langsames Bild mit den Abschnitten der Karte, die länger als sonst brauchten
fn slow(f: &Frame, usual: &HashMap<&str, f32>) -> Value {
    let more = slower(f, usual, 0.5);
    json!({
        "ms": r2(f.real), "scene": f.scene, "time": r2(f.time), "step_ms": r2(f.step), "draw_ms": r2(f.draw),
        "wait_ms": r2(f.wait), "gpu_ms": r2(f.gpu), "scale": r2(f.scale),
        "slower_passes": more.iter().take(4).map(|(n, t)| format!("{n} +{:.1}", t)).collect::<Vec<_>>(),
    })
}
