//! Ein Ruckler als JSON: Ursachen, Zeiten der letzten Sekunden und was nebenher lief.
use super::{
    SECONDS,
    cause::causes,
    log::{Frame, Log, usual},
};
use crate::{engine::measure::r2, session::Session};
use serde_json::{Value, json};
use skald_gpu::{Mark, marks_since};
use std::time::Duration;

pub fn report(s: &Session, log: &Log, k: usize, mid: f32) -> Value {
    let f = &log.frames[k];
    let all: Vec<&Frame> = log.frames.iter().take(k).collect();
    let before = &all[k.saturating_sub(120)..];
    let from = f.at.checked_sub(Duration::from_secs_f32(SECONDS)).unwrap_or(f.at);
    let marks = marks_since(from);
    let usual = usual(before.iter().copied());
    let passes: serde_json::Map<String, Value> = f
        .passes
        .iter()
        .map(|(n, t)| (n.clone(), json!([r2(*t), r2(usual.get(n.as_str()).copied().unwrap_or(0.0))])))
        .collect();
    let l = &s.e.gpu.limits;
    json!({
        "scene": f.scene, "time": r2(f.time), "ms": r2(f.real), "usual_ms": r2(mid),
        "causes": causes(f, before, &marks),
        "gpu": l.name, "driver": l.driver, "output": s.e.size, "scale": r2(f.scale),
        "passes_now_and_usual": passes,
        "columns": ["at_ms", "ms", "step", "draw", "wait", "gpu"],
        "frames": log.frames.iter().map(|x| row(x, f)).collect::<Vec<_>>(),
        "beside": marks.iter().map(|m| beside(m, f)).collect::<Vec<_>>(),
        "replay_frame": f.replay,
    })
}
/// Zeitpunkt gegenüber dem Beginn des Rucklers, davor negativ
fn after(t: std::time::Instant, f: &Frame) -> f64 {
    let ms = |d: Duration| r2(d.as_secs_f32() * 1000.0);
    if t >= f.at { ms(t - f.at) } else { -ms(f.at - t) }
}
fn row(x: &Frame, f: &Frame) -> Value {
    json!([after(x.at, f), r2(x.real), r2(x.step), r2(x.draw), r2(x.wait), r2(x.gpu)])
}
fn beside(m: &Mark, f: &Frame) -> Value {
    let end = after(m.end, f);
    json!({"kind": m.kind, "what": m.what, "end_ms": end, "ms": r2(m.ms), "kb": m.bytes >> 10})
}
