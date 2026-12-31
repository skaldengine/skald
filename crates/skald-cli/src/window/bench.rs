use super::watch::Watch;
use crate::{
    boot,
    engine::measure::r2,
    hitch::{
        log::{Frame, Log, slower, usual},
        report::hold,
    },
    perf::{self, COLUMNS, born, ram, rows, sentences},
    session::Session,
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_gpu::{FRAMES, Gpu, Hold};
use skald_work::{Measured, Tally, lanes};
use std::{collections::HashMap, path::Path, sync::Arc, time::Instant};

const RECORD: f32 = 2.0;

#[derive(Default)]
pub struct Bench {
    log: Log,
    watch: Option<Watch>,
    early: f32,
    gaps: Vec<f32>,
    work: Tally,
    apart: usize,
    start: f32,
    seen: usize,
    larger: usize,
}
impl Bench {
    pub fn after(seconds: f32) -> Self {
        Self { early: seconds.max(0.0) * 1000.0, ..Self::default() }
    }
    pub fn counts(&self) -> bool {
        self.early <= 0.0
    }
    fn skips(&mut self, real: f32) -> bool {
        let early = !self.counts();
        self.early -= if early { real } else { 0.0 };
        early
    }
    pub fn shown(&mut self, gaps: impl Iterator<Item = f32>) {
        let counts = self.counts();
        self.gaps.extend(gaps.filter(|_| counts));
    }
    pub fn save(&self, to: &Path) -> Result<()> {
        std::fs::write(to, table(&self.settled())).with_context(|| format!("could not write {}", to.display()))
    }
    fn settled(&self) -> Vec<&Frame> {
        self.log.frames.iter().take(self.log.frames.len().saturating_sub(FRAMES)).collect()
    }
    pub fn push(&mut self, s: &Session, real: f32, left: f32) {
        if self.start == 0.0 {
            self.start = born().elapsed().as_secs_f32();
        }
        if self.skips(real) {
            return;
        }
        if s.meter.frames.len() > 30 || !self.log.frames.is_empty() {
            self.log.push(s, real);
            self.apart += s.apart as usize;
            self.larger += s.e.aside.larger as usize;
            self.work.add(s.work.last());
            if self.seen > 0 || left < RECORD {
                if self.seen == 0 {
                    lanes::start();
                }
                self.seen += 1;
            }
        }
    }
    pub fn sent(&mut self, gpu: &Arc<Gpu>) -> Arc<dyn Fn(Instant) + Send + Sync> {
        let w = self.watch.get_or_insert_with(|| Watch::new(gpu.clone()));
        Arc::new(w.sender())
    }
    pub fn seconds(&self) -> f32 {
        self.log.frames.iter().map(|f| f.real).sum::<f32>() / 1000.0
    }
    fn pacing(&self) -> Option<(f32, f32)> {
        let v: Vec<f32> = self.gaps.iter().copied().filter(|g| *g > 0.0 && *g < 100.0).collect();
        let n = v.len() as f32;
        let mid = v.iter().sum::<f32>() / n;
        (n > 10.0).then(|| (mid, v.iter().map(|g| (g - mid).abs()).sum::<f32>() / n))
    }
    fn measured(&self, s: &Session, r: &Value) -> Measured {
        let mut m = self.work.measured("cpu");
        m.values.retain(|k, _| k.starts_with("alloc"));
        let of = |k: &str| r[k].as_f64().unwrap_or(0.0) as f32;
        let mb = |b: u64| (b >> 20) as f32;
        m.values.extend([
            ("step_ms".into(), of("cpu_ms")),
            ("draw_ms".into(), of("draw_ms")),
            ("gpu_ms".into(), of("gpu_ms")),
            ("fps".into(), of("fps")),
            ("frame_worst_ms".into(), 1000.0 / of("fps_1_percent_low").max(1e-3)),
            ("stutters".into(), of("stutters")),
            ("load_s".into(), self.start),
            ("ram_mb".into(), mb(skald_work::ram().private)),
            ("vram_mb".into(), mb(s.e.gpu.memory().0)),
        ]);
        m
    }
    pub fn finish(&self, s: &Session, root: &Path, size: [u32; 2]) -> Value {
        let cores = lanes::stop();
        let mut r = self.report(&s.e.gpu.limits.name, size);
        let (got, scene) = (self.measured(s, &r), s.e.game.world.borrow().scene_name.clone());
        r["start_s"] = json!(r2(self.start));
        r["apart"] = json!(r2(self.apart as f32 / self.log.frames.len().max(1) as f32));
        r["low_latency"] = self.low_latency(s);
        if self.larger > 0 {
            let m = s.e.r.making();
            let left = [m.begun, m.in_line].concat();
            r["larger_programs"] = json!({"frames": self.larger, "still_making": left});
        }
        r["ram_mb"] = ram();
        r["vram_mb"] = json!(s.e.gpu.memory().0 >> 20);
        r["columns"] = json!(COLUMNS);
        r["parts"] = json!(rows(&self.work, 0.02));
        r["cores"] = perf::cores::report(&cores, self.seen.saturating_sub(1));
        #[cfg(feature = "dev")]
        if boot::finished().is_none()
            && let Err(e) = perf::cores::save(&cores, &root.join("cache/perf"), &mut r["cores"])
        {
            log::warn!("The picture of the threads was not written: {e:#}");
        }
        r["over_budget"] = match perf::limits(&s.e.a) {
            Ok(t) => json!(sentences(&t.over(&scene, &got), &got)),
            Err(e) => json!([format!("{e:#}")]),
        };
        let preset = s.e.a.desk.settings.get("graphics.preset").text().to_string();
        let setup = format!("{}x{} {preset} {}", size[0], size[1], s.e.gpu.limits.name);
        if boot::finished().is_none()
            && let Err(e) = perf::history(root, s.e.a.name()).add(perf::entry(root, "bench", &scene, setup, got))
        {
            log::warn!("The history of measurements was not written: {e:#}");
        }
        r
    }
    fn low_latency(&self, s: &Session) -> Value {
        let all = self.log.frames.iter().map(|f| f.hold);
        let on = s.e.a.desk.settings.get("display.low_latency").on();
        let worst = |of: fn(&Hold) -> f32| r2(all.clone().map(|h| of(&h)).fold(0.0, f32::max));
        let napped: Vec<f32> = all.clone().filter(|h| h.nap > 0.0).map(|h| h.margin).collect();
        let paused = all.clone().filter(|h| h.paused).count();
        json!({
            "rule": if on { s.e.gpu.latency_rule() } else { "off" },
            "ran_dry": all.clone().filter(Hold::ran_dry).count(), "naps": napped.len(),
            "margin_ms": r2(napped.iter().sum::<f32>() / napped.len().max(1) as f32),
            "paused": r2(paused as f32 / all.len().max(1) as f32),
            "worst_overslept_ms": worst(|h| h.overslept), "worst_fetch_ms": worst(|h| h.fetch),
            "worst_queue_ms": worst(|h| h.queue),
        })
    }
    fn report(&self, gpu: &str, size: [u32; 2]) -> Value {
        let all = self.settled();
        let n = all.len().max(1) as f32;
        let avg = |f: fn(&Frame) -> f32| all.iter().map(|x| f(x)).sum::<f32>() / n;
        let mut t = all.clone();
        t.sort_by(|a, b| b.real.total_cmp(&a.real));
        let low = |part: usize| {
            let k = (t.len() / part).max(1).min(t.len());
            1000.0 / (t[..k].iter().map(|f| f.real).sum::<f32>() / k.max(1) as f32).max(1e-3)
        };
        let mid = t.get(t.len() / 2).map_or(0.0, |f| f.real);
        let usual = usual(all.iter().copied());
        let bad = t.iter().filter(|f| f.real > mid * 1.6).count();
        json!({
            "gpu": gpu, "output": size, "seconds": r2(avg(|f| f.real) * n / 1000.0), "frames": all.len(),
            "fps": r2(1000.0 / avg(|f| f.real).max(1e-3)), "fps_1_percent_low": r2(low(100)),
            "fps_01_percent_low": r2(low(1000)),
            "median_ms": r2(mid), "slowest_frame_ms": r2(t.first().map_or(0.0, |f| f.real)),
            "cpu_ms": r2(avg(|f| f.step)), "draw_ms": r2(avg(|f| f.draw)), "gpu_ms": r2(avg(|f| f.gpu)),
            "render_scale": r2(avg(|f| f.scale)),
            "input_to_picture_ms": self.watch.as_ref().map(|w| r2(w.mean() + self.pacing().map_or(0.0, |p| p.0))),
            "shown": self.pacing().map(|(mid, off)| json!({"fps": r2(1000.0 / mid.max(1e-3)), "uneven_ms": r2(off)})),
            "stutters": bad,
            "slowest": t.iter().take(12.min(bad.max(3))).map(|f| slow(f, &usual)).collect::<Vec<_>>(),
        })
    }
}
fn slow(f: &Frame, usual: &HashMap<&str, f32>) -> Value {
    let more = slower(f, usual, 0.5);
    let mut parts = f.parts.clone();
    parts.sort_by(|a, b| b.2.total_cmp(&a.2));
    json!({
        "ms": r2(f.real), "scene": f.scene, "time": r2(f.time), "step_ms": r2(f.step), "draw_ms": r2(f.draw),
        "wait_ms": r2(f.wait), "gpu_ms": r2(f.gpu), "scale": r2(f.scale), "low_latency": hold(&f.hold),
        "slower_passes": more.iter().take(4).map(|(n, t)| format!("{n} +{:.1}", t)).collect::<Vec<_>>(),
        "longest_parts": parts.iter().take(3).map(|p| format!("{} {:.1}", p.1, p.2)).collect::<Vec<_>>(),
    })
}
fn table(frames: &[&Frame]) -> String {
    let mut out = String::from("seconds,frame_ms,step_ms,draw_ms,wait_ms,gpu_ms,scale,scene\n");
    let mut at = 0.0;
    for f in frames {
        at += f.real as f64 / 1000.0;
        let times = [f.real, f.step, f.draw, f.wait, f.gpu, f.scale].map(|v| format!("{v:.3}")).join(",");
        out += &format!("{at:.4},{times},{}\n", f.scene);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_first_seconds_do_not_count() {
        let mut b = Bench::after(0.05);
        b.shown([16.0].into_iter());
        assert_eq!([20.0, 20.0, 20.0, 20.0].map(|ms| b.skips(ms)), [true, true, true, false]);
        b.shown([17.0].into_iter());
        assert_eq!(b.gaps, [17.0]);
        assert!(!Bench::after(0.0).skips(20.0) && !Bench::after(-1.0).skips(20.0));
    }
    #[test]
    fn every_frame_has_a_row() {
        let f = |real, scene: &str| Frame {
            at: Instant::now(),
            real,
            step: 2.0,
            draw: 3.5,
            wait: 1.0,
            gpu: 9.25,
            hold: Hold::default(),
            scale: 0.5,
            time: 0.0,
            scene: scene.into(),
            passes: vec![],
            parts: vec![],
            replay: 0,
        };
        let (a, b) = (f(12.5, "ring"), f(50.0, "ring"));
        let want = [
            "seconds,frame_ms,step_ms,draw_ms,wait_ms,gpu_ms,scale,scene",
            "0.0125,12.500,2.000,3.500,1.000,9.250,0.500,ring",
            "0.0625,50.000,2.000,3.500,1.000,9.250,0.500,ring",
        ];
        assert_eq!(table(&[&a, &b]).lines().collect::<Vec<_>>(), want);
    }
}
