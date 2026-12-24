//! Was von einer Aufnahme auf die Platte kommt.
use super::picture;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_work::lanes::{Lane, Lanes, Span};
use std::path::Path;

/// Ein Bild von zwei gewöhnlichen Bildern und die ganze Aufnahme, beides nach `dir`
pub fn save(l: &Lanes, dir: &Path, out: &mut Value) -> Result<()> {
    let (png, all) = (dir.join("cores.png"), dir.join("cores.json"));
    picture::draw(l, &png)?;
    trace(l, &all)?;
    out["images"] = json!([png]);
    out["trace"] = json!(all);
    Ok(())
}
/// Das Format, das `chrome://tracing` und <https://ui.perfetto.dev> lesen
fn trace(l: &Lanes, to: &Path) -> Result<()> {
    std::fs::write(to, serde_json::to_vec(&events(l))?).with_context(|| format!("could not write {}", to.display()))
}
fn events(l: &Lanes) -> Vec<Value> {
    let us = |ns: u64| ns.saturating_sub(l.from) as f64 / 1000.0;
    let one = |(k, lane): (usize, &Lane)| {
        let head = json!({"ph": "M", "name": "thread_name", "pid": 1, "tid": k, "args": {"name": lane.name}});
        let part = |s: &Span| {
            json!({"ph": "X", "name": s.name, "pid": 1, "tid": k, "ts": us(s.from), "dur": us(s.to) - us(s.from),
                "args": {"core": s.core}})
        };
        std::iter::once(head).chain(lane.spans.iter().map(part)).collect::<Vec<_>>()
    };
    l.all.iter().enumerate().flat_map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_thread_has_a_name_and_its_parts() {
        let ms = 1_000_000;
        let span = |from: u64, to: u64| Span { name: "frame", from: from * ms, to: to * ms, core: 2 };
        let main = Lane { name: "main".into(), spans: vec![span(1, 6), span(11, 17)] };
        let e = events(&Lanes { from: ms, to: 20 * ms, all: vec![main], burned: 0 });
        assert_eq!((e.len(), e[0]["args"]["name"].as_str()), (3, Some("main")));
        assert_eq!((e[2]["ts"].as_f64(), e[2]["dur"].as_f64()), (Some(10_000.0), Some(6000.0)));
    }
}
