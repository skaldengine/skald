//! Messlauf für `--bench`: jedes Bild einzeln, denn Mittelwerte verstecken Ruckler.
//! Zu jedem Ruckler steht im Ergebnis, wo die Zeit blieb.
use super::watch::Watch;
use crate::{
    engine::measure::r2,
    hitch::log::{Frame, Log, median, slower, usual},
    session::Session,
};
use serde_json::{Value, json};
use skald_gpu::{FRAMES, Gpu, laps};
use std::{collections::HashMap, sync::Arc, time::Instant};

#[derive(Default)]
pub struct Bench {
    log: Log,
    watch: Option<Watch>,
    /// Woran der Prozessor bei jedem Bild saß
    parts: HashMap<&'static str, Vec<f32>>,
    /// Abstände der gezeigten Bilder, wenn errechnete dabei sind
    pub gaps: Vec<f32>,
}
impl Bench {
    pub fn push(&mut self, s: &Session, real: f32) {
        // Die ersten Bilder nach dem Laden gehören nicht zum Spiel
        if s.meter.frames.len() > 30 || !self.log.frames.is_empty() {
            self.log.push(s, real);
            laps().into_iter().for_each(|(n, t)| self.parts.entry(n).or_default().push(t));
        }
    }
    /// Ein Bild ist abgeschickt, dessen Eingabe zu `since` gelesen wurde
    pub fn sent(&mut self, gpu: &Arc<Gpu>, since: Instant) {
        if self.watch.is_none() {
            self.watch = Some(Watch::new(gpu.clone()));
        }
        self.watch.iter().for_each(|w| w.sent(since));
    }
    pub fn seconds(&self) -> f32 {
        self.log.frames.iter().map(|f| f.real).sum::<f32>() / 1000.0
    }
    /// Mittlerer Abstand gezeigter Bilder und wie weit sie im Mittel davon abweichen (ms)
    fn pacing(&self) -> Option<(f32, f32)> {
        let v: Vec<f32> = self.gaps.iter().copied().filter(|g| *g > 0.0 && *g < 100.0).collect();
        let n = v.len() as f32;
        let mid = v.iter().sum::<f32>() / n;
        (n > 10.0).then(|| (mid, v.iter().map(|g| (g - mid).abs()).sum::<f32>() / n))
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
        let mut parts: Vec<_> = self.parts.iter().map(|(n, v)| (*n, r2(median(v.iter().copied())))).collect();
        parts.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        let bad = t.iter().filter(|f| f.real > mid * 1.6).count();
        json!({
            "gpu": gpu, "output": size, "seconds": r2(avg(|f| f.real) * n / 1000.0), "frames": all.len(),
            "fps": r2(1000.0 / avg(|f| f.real).max(1e-3)), "fps_1_percent_low": r2(1000.0 / low.max(1e-3)),
            "median_ms": r2(mid), "slowest_frame_ms": r2(t.first().map_or(0.0, |f| f.real)),
            "cpu_ms": r2(avg(|f| f.step)), "draw_ms": r2(avg(|f| f.draw)), "gpu_ms": r2(avg(|f| f.gpu)),
            // Davon hat das Programm nur auf die Karte gewartet
            "wait_ms": r2(avg(|f| f.wait)), "draw_parts_ms": parts.iter().filter(|p| p.1 > 0.0).collect::<Vec<_>>(),
            "render_scale": r2(avg(|f| f.scale)),
            // Mit Zwischenbildern kommt das gezeichnete Bild einen halben Abstand später
            "input_to_picture_ms": self.watch.as_ref().map(|w| r2(w.mean() + self.pacing().map_or(0.0, |p| p.0))),
            "shown": self.pacing().map(|(mid, off)| json!({"fps": r2(1000.0 / mid.max(1e-3)), "uneven_ms": r2(off)})),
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
