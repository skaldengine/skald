use super::{
    SECONDS,
    cause::causes,
    log::{Frame, Log, usual},
};
use crate::{engine::measure::r2, session::Session};
use serde_json::{Value, json};
use skald_gpu::{Hold, Mark, marks_since};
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
        "help": s.record.as_ref().and_then(|r| r.tape.stutters.back()).and_then(|k| k.causes.first()).map(|c| &c.help),
        "gpu": l.name, "driver": l.driver, "output": s.e.size, "scale": r2(f.scale),
        "passes_now_and_usual": passes,
        "low_latency": hold(&f.hold),
        "columns": ["at_ms", "ms", "step", "draw", "wait", "gpu", "fetch", "overslept", "margin", "queue", "turn", "nap",
                    "dry", "scale"],
        "frames": log.frames.iter().map(|x| row(x, f)).collect::<Vec<_>>(),
        "beside": marks.iter().map(|m| beside(m, f)).collect::<Vec<_>>(),
        "replay_frame": f.replay,
    })
}
fn after(t: std::time::Instant, f: &Frame) -> f64 {
    let ms = |d: Duration| r2(d.as_secs_f32() * 1000.0);
    if t >= f.at { ms(t - f.at) } else { -ms(f.at - t) }
}
pub fn hold(h: &Hold) -> Value {
    json!({
        "nap_ms": r2(h.nap), "margin_ms": r2(h.margin), "overslept_ms": r2(h.overslept), "fetch_ms": r2(h.fetch),
        "queue_ms": r2(h.queue), "ran_dry": h.ran_dry(), "paused": h.paused,
    })
}
fn row(x: &Frame, f: &Frame) -> Value {
    let h = &x.hold;
    let own = [x.real, x.step, x.draw, x.wait, x.gpu, h.fetch, h.overslept, h.margin, h.queue].map(r2);
    let more = [h.turn, h.nap, h.dry as u8 as f32, x.scale].map(r2);
    std::iter::once(after(x.at, f)).chain(own).chain(more).collect::<Vec<_>>().into()
}
fn beside(m: &Mark, f: &Frame) -> Value {
    let end = after(m.end, f);
    json!({"kind": m.kind, "what": m.what, "end_ms": end, "ms": r2(m.ms), "kb": m.bytes >> 10})
}
