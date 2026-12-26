use crate::{Change, Frame, Kept, Lane, Recording, changes, rows, shares, sorted, steady};
use serde_json::{Map, Value, json};

const SHOWN: usize = 5;
const CAUSES: usize = 2;
const CHANGED: f32 = 0.05;
const ROWS: usize = 12;

fn r2(v: f32) -> f64 {
    (f64::from(v) * 100.0).round() / 100.0
}
fn kept(k: &Kept) -> Value {
    json!({
        "frame": k.frame.nr, "scene": k.frame.scene, "time": r2(k.frame.time), "ms": r2(k.frame.ms),
        "usual_ms": r2(k.usual_ms), "causes": k.causes.iter().take(CAUSES).map(|c| json!(c)).collect::<Vec<_>>(),
    })
}
fn mean(all: &[&Frame], of: impl Fn(&Frame) -> f32) -> f32 {
    all.iter().map(|f| of(f)).sum::<f32>() / all.len().max(1) as f32
}
fn groups(all: &[&Frame]) -> Map<String, Value> {
    let mut sum = crate::GROUPS.map(|g| (g, 0.0f32));
    for f in all {
        shares(f.main()).iter().zip(&mut sum).for_each(|(s, a)| a.1 += s.1 / all.len() as f32);
    }
    sum.sort_by(|a, b| b.1.total_cmp(&a.1));
    sum.iter().filter(|s| r2(s.1) > 0.0).map(|(g, ms)| (g.title().to_lowercase(), json!(r2(*ms)))).collect()
}
fn memory(f: &Frame) -> Map<String, Value> {
    let all = f.memory.kinds().into_iter().filter(|k| k.1 > 0);
    all.map(|(n, b)| (n.replace(' ', "_") + "_mb", json!(r2((b as f64 / 1048576.0) as f32)))).collect()
}
pub fn short(r: &Recording) -> Value {
    let all: Vec<&Frame> = r.frames.iter().filter(|f| !f.rests).collect();
    let mut times: Vec<f32> = all.iter().map(|f| f.ms).collect();
    times.sort_by(|a, b| b.total_cmp(a));
    let worst = &times[..(times.len() / 100).max(1).min(times.len())];
    let made = mean(&all, |f| f.garbage.made as f32 / 1024.0);
    let mut stutters: Vec<&Kept> = r.stutters.iter().collect();
    stutters.sort_by(|a, b| (b.frame.ms - b.usual_ms).total_cmp(&(a.frame.ms - a.usual_ms)));
    json!({
        "game": r.game, "scene": all.last().map_or("", |f| f.scene), "frames": all.len(),
        "target_ms": r2(r.target_ms), "frame_ms": r2(mean(&all, |f| f.ms)),
        "worst_1_percent_ms": r2(worst.iter().sum::<f32>() / worst.len().max(1) as f32),
        "processor_ms": r2(mean(&all, Frame::work)), "card_ms": r2(mean(&all, |f| f.card_ms)),
        "over_target": all.iter().filter(|f| f.ms > r.target_ms * 1.2).count(),
        "groups_ms": groups(&all), "garbage_kb_per_frame": made.round(),
        "memory": all.last().map(|f| memory(f)),
        "stutter_count": stutters.len(),
        "stutters": stutters.iter().take(SHOWN).map(|k| kept(k)).collect::<Vec<_>>(),
        "always": steady(all.iter().copied(), r.target_ms),
    })
}
pub fn frame(f: &Frame, why: Option<&Kept>) -> Value {
    let mut parts: Vec<_> = sorted(&f.sections).filter(|(_, s)| s.own_ms > 0.02).collect();
    parts.sort_by(|a, b| b.1.own_ms.total_cmp(&a.1.own_ms));
    let mut passes: Vec<_> = f.passes.iter().filter(|p| p.ms > 0.05).collect();
    passes.sort_by(|a, b| b.ms.total_cmp(&a.ms));
    let mut lines = f.lines.clone();
    lines.sort_by(|a, b| b.ms.total_cmp(&a.ms));
    let mb = |b: u64| r2((b as f64 / 1048576.0) as f32);
    let d = &f.drawn;
    json!({
        "frame": f.nr, "scene": f.scene, "time": r2(f.time), "ms": r2(f.ms), "card_ms": r2(f.card_ms),
        "causes": why.map(|k| json!(k.causes)),
        "part_columns": ["group", "part", "ms", "calls"],
        "parts": parts.iter().map(|(g, s)| json!([g.title(), s.name, r2(s.own_ms), s.calls])).collect::<Vec<_>>(),
        "script_columns": ["line", "function", "ms"],
        "scripts": lines.iter().take(ROWS).map(|l| json!([l.at, l.function, r2(l.ms)])).collect::<Vec<_>>(),
        "search_columns": ["line", "call", "calls", "things", "ms"],
        "searches": f.searches.iter().map(|s| json!([s.at, s.call, s.calls, s.things, r2(s.ms)])).collect::<Vec<_>>(),
        "passes": passes.iter().map(|p| json!([p.name, r2(p.ms)])).collect::<Vec<_>>(),
        "drawn": {"things": d.things, "copies": d.copies, "clusters": d.clusters, "triangles": d.triangles,
            "lamps": d.lamps},
        "garbage_kb": [f.garbage.made >> 10, f.garbage.freed >> 10],
        "memory": memory(f),
        "event_columns": ["what happened", "name", "began_ms", "ms", "mb"],
        "events": f.events.iter().map(|e| json!([e.kind, e.what, r2(e.from), r2(e.ms), mb(e.bytes)])).collect::<Vec<_>>(),
    })
}
pub fn compare(was: &Recording, now: &Recording) -> Value {
    fn calm(r: &Recording) -> Vec<&Frame> {
        r.frames.iter().filter(|f| !f.rests).collect()
    }
    let (a, b) = (calm(was), calm(now));
    let lines = |of: fn(&Frame) -> f32| json!([r2(mean(&a, of)), r2(mean(&b, of)), r2(mean(&b, of) - mean(&a, of))]);
    let all = changes(&rows(a.iter().copied()), &rows(b.iter().copied()));
    let inside = |c: &&Change| c.by().abs() > CHANGED && !["frame", "picture"].contains(&&c.path[..]);
    let one = |c: &Change| {
        let place = if c.lane == Lane::Card { "graphics card" } else { "processor" };
        json!([place, c.path, r2(c.was), r2(c.now), r2(c.by())])
    };
    json!({
        "columns": ["was", "now", "change"],
        "frame_ms": lines(|f| f.ms), "processor_ms": lines(Frame::work), "card_ms": lines(|f| f.card_ms),
        "garbage_kb": lines(|f| f.garbage.made as f32 / 1024.0),
        "stutters": [was.stutters.len(), now.stutters.len()],
        "part_columns": ["where", "part", "was", "now", "change"],
        "parts": all.iter().filter(inside).take(ROWS).map(one).collect::<Vec<_>>(),
        "hint": (was.card != now.card || was.machine != now.machine)
            .then_some("The two were recorded on different computers, so the times cannot be compared"),
    })
}
