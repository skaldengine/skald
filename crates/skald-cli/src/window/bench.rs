//! Messlauf für `--bench`: jedes Bild einzeln, denn Mittelwerte verstecken Ruckler.
//! Zu jedem Ruckler steht im Ergebnis, wo die Zeit blieb.
use super::watch::Watch;
use crate::{engine::measure::r2, session::Session};
use serde_json::{Value, json};
use skald_gpu::{FRAMES, Gpu};
use std::{
    collections::HashMap,
    sync::{Arc, atomic::Ordering},
    time::Instant,
};

/// Ein Bild, alle Zeiten in ms
#[derive(Default)]
struct Frame {
    real: f32,
    /// Skript, Physik und Animation
    step: f32,
    /// Bild vorbereiten und abschicken, ohne das Warten
    draw: f32,
    /// Warten auf Karte und Bildschirm
    wait: f32,
    gpu: f32,
    scale: f32,
    /// Spielzeit und Szene
    time: f32,
    scene: String,
    passes: Vec<(String, f32)>,
}
#[derive(Default)]
pub struct Bench {
    frames: Vec<Frame>,
    watch: Option<Watch>,
    /// Abstände der gezeigten Bilder, wenn errechnete dabei sind
    pub gaps: Vec<f32>,
}
impl Bench {
    pub fn push(&mut self, s: &Session, real: f32) {
        // Die ersten Bilder nach dem Laden gehören nicht zum Spiel
        if s.meter.frames.len() <= 30 && self.frames.is_empty() {
            return;
        }
        // Die Zeiten der Karte kommen erst, wenn das Bild fertig ist
        let passes = s.e.timings();
        if let Some(k) = self.frames.len().checked_sub(FRAMES) {
            let f = &mut self.frames[k];
            f.gpu = passes.iter().map(|p| p.1).sum();
            f.passes = passes;
        }
        // Der Abstand zum vorigen Bild enthält dessen Arbeit
        if let Some(f) = self.frames.last_mut() {
            f.real = real;
        }
        let w = s.e.game.world.borrow();
        let [wait, rest] = [&s.e.gpu.waited, &s.e.gpu.rested].map(|t| t.load(Ordering::Relaxed) as f32 / 1000.0);
        self.frames.push(Frame {
            step: s.spent[0],
            draw: (s.spent[1] - wait).max(0.0),
            wait: wait + rest,
            scale: s.e.r.quality.scale,
            time: w.time,
            scene: w.scene_name.clone(),
            ..Default::default()
        });
    }
    /// Ein Bild ist abgeschickt, dessen Eingabe zu `since` gelesen wurde
    pub fn sent(&mut self, gpu: &Arc<Gpu>, since: Instant) {
        if self.watch.is_none() {
            self.watch = Some(Watch::new(gpu.clone()));
        }
        self.watch.iter().for_each(|w| w.sent(since));
    }
    pub fn seconds(&self) -> f32 {
        self.frames.iter().map(|f| f.real).sum::<f32>() / 1000.0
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
        let all = &self.frames[..self.frames.len().saturating_sub(FRAMES)];
        let n = all.len().max(1) as f32;
        let avg = |f: fn(&Frame) -> f32| all.iter().map(f).sum::<f32>() / n;
        let mut t: Vec<&Frame> = all.iter().collect();
        t.sort_by(|a, b| b.real.total_cmp(&a.real));
        let k = (t.len() / 100).max(1).min(t.len());
        let low = t[..k].iter().map(|f| f.real).sum::<f32>() / k.max(1) as f32;
        let mid = t.get(t.len() / 2).map_or(0.0, |f| f.real);
        let usual = usual(all);
        let bad = t.iter().filter(|f| f.real > mid * 1.6).count();
        json!({
            "gpu": gpu, "output": size, "seconds": r2(avg(|f| f.real) * n / 1000.0), "frames": all.len(),
            "fps": r2(1000.0 / avg(|f| f.real).max(1e-3)), "fps_1_percent_low": r2(1000.0 / low.max(1e-3)),
            "median_ms": r2(mid), "slowest_frame_ms": r2(t.first().map_or(0.0, |f| f.real)),
            "cpu_ms": r2(avg(|f| f.step)), "draw_ms": r2(avg(|f| f.draw)), "gpu_ms": r2(avg(|f| f.gpu)),
            "render_scale": r2(avg(|f| f.scale)),
            // Mit Zwischenbildern kommt das gezeichnete Bild einen halben Abstand später
            "input_to_picture_ms": self.watch.as_ref().map(|w| r2(w.mean() + self.pacing().map_or(0.0, |p| p.0))),
            "shown": self.pacing().map(|(mid, off)| json!({"fps": r2(1000.0 / mid.max(1e-3)), "uneven_ms": r2(off)})),
            "stutters": bad,
            "slowest": t.iter().take(12.min(bad.max(3))).map(|f| slow(f, &usual)).collect::<Vec<_>>(),
        })
    }
}
/// Übliche Zeit je Abschnitt der Karte
fn usual(all: &[Frame]) -> HashMap<&str, f32> {
    let mut m = HashMap::<&str, Vec<f32>>::new();
    for (n, t) in all.iter().flat_map(|f| &f.passes) {
        m.entry(n).or_default().push(*t);
    }
    let mid = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    };
    m.into_iter().map(|(n, v)| (n, mid(v))).collect()
}
/// Ein langsames Bild mit den Abschnitten der Karte, die länger als sonst brauchten
fn slow(f: &Frame, usual: &HashMap<&str, f32>) -> Value {
    let mut more: Vec<_> =
        f.passes.iter().map(|(n, t)| (n, t - usual.get(n.as_str()).unwrap_or(&0.0))).filter(|p| p.1 > 0.5).collect();
    more.sort_by(|a, b| b.1.total_cmp(&a.1));
    json!({
        "ms": r2(f.real), "scene": f.scene, "time": r2(f.time), "step_ms": r2(f.step), "draw_ms": r2(f.draw),
        "wait_ms": r2(f.wait), "gpu_ms": r2(f.gpu), "scale": r2(f.scale),
        "slower_passes": more.iter().take(4).map(|(n, t)| format!("{n} +{:.1}", t)).collect::<Vec<_>>(),
    })
}
