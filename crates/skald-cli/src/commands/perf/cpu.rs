//! Zeit des Prozessors: das Spiel läuft ein Stück weiter, jeder Abschnitt wird gemessen.
use crate::{
    engine::{idle, measure::r2},
    perf::{
        COLUMNS,
        cores::{report, save},
        ram, rows,
    },
    session::{Session, slow_lines},
};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use skald_work::{Clock, Tally, lanes};
use std::path::Path;

/// Die ersten Bilder nach einem Befehl sind nicht typisch
const SETTLE: u32 = 8;

/// So viele Bilder spielen und zeichnen
pub fn run(s: &mut Session, frames: u32) -> Result<Tally> {
    let was = std::mem::replace(&mut s.paused, false);
    // Wie in einem Fenster: Texturen kommen nebenher, statt dass jedes Bild auf alle wartet
    let gentle = s.e.gentle(true);
    let mut t = Tally::default();
    for k in 0..frames + SETTLE {
        s.frame(idle(), None)?;
        if k >= SETTLE {
            t.add(s.work.last());
        }
        if s.error.is_some() {
            break;
        }
    }
    s.paused = was;
    s.e.gentle(gentle);
    match &s.error {
        Some(e) => bail!("{e}"),
        None => Ok(t),
    }
}
pub fn cpu(s: &mut Session, frames: u32) -> Result<Value> {
    s.e.game.script.watch.reset();
    let t = run(s, frames)?;
    let (all, parts) = (t.times(), t.parts());
    let of = |k: &str| r2(parts.get(k).copied().unwrap_or(0.0));
    Ok(json!({
        "scene": s.e.game.world.borrow().scene_name, "frames": t.frames(), "output": s.e.size,
        "cpu_ms": r2(all.mean), "worst_1_percent_ms": r2(all.worst_1), "longest_ms": r2(all.longest),
        "step_ms": of("step"), "draw_ms": of("draw"), "waiting_ms": of("wait for the card"),
        "columns": COLUMNS, "parts": rows(&t, 0.005),
        "scripts": lines(s, &t, 5), "ram_mb": ram(),
    }))
}
/// Dieselben Bilder, aber von allen Threads zugleich gesehen
pub fn cores(s: &mut Session, frames: u32, root: &Path) -> Result<Value> {
    // Die Bilder zum Einschwingen zählen nicht mit
    run(s, SETTLE)?;
    lanes::start();
    let t = run(s, frames);
    let got = lanes::stop();
    let n = t?.frames() + SETTLE as usize;
    let mut out = report(&got, n);
    out["scene"] = json!(s.e.game.world.borrow().scene_name);
    save(&got, &root.join("cache/dev"), &mut out)?;
    Ok(out)
}
/// Welche Zeilen der Skripte am meisten kosten. Ohne Zeichnen, damit viele Schritte in kurzer Zeit laufen
pub fn scripts(s: &mut Session, frames: u32) -> Result<Value> {
    s.e.game.script.watch.reset();
    let mut t = Tally::default();
    let mut buffer = vec![];
    for _ in 0..frames {
        skald_work::begin(Clock::Wall);
        s.step(idle());
        skald_work::end_into(&mut buffer);
        t.add(&buffer);
        let mut w = s.e.game.world.borrow_mut();
        s.e.backlog.append(&mut w.stamps);
        drop(w);
        if let Some(e) = &s.error {
            bail!("{e}");
        }
    }
    let ms = script_ms(&t);
    let (hot, answers) = s.e.game.script.watch.hot();
    let mut files: Vec<(&str, f32)> = vec![];
    for h in &hot {
        let file = h.at.rsplit_once(':').map_or(h.at, |f| f.0);
        match files.iter_mut().find(|f| f.0 == file) {
            Some(f) => f.1 += h.share * ms,
            None => files.push((file, h.share * ms)),
        }
    }
    files.sort_by(|a, b| b.1.total_cmp(&a.1));
    Ok(json!({
        "scene": s.e.game.world.borrow().scene_name, "steps": frames, "script_ms": r2(ms), "samples": answers,
        "files": files.iter().map(|(n, ms)| json!([n, r2(*ms)])).collect::<Vec<_>>(),
        "columns": ["line", "function", "ms per step"], "lines": lines(s, &t, 25),
    }))
}
/// Zeit in Luau je Schritt samt dem, was es in der Engine aufruft
fn script_ms(t: &Tally) -> f32 {
    let p = t.parts();
    ["script", "events and draw()"].iter().filter_map(|k| p.get(*k)).sum()
}
fn lines(s: &Session, t: &Tally, n: usize) -> Vec<Value> {
    let ms = script_ms(t);
    slow_lines(s, n).into_iter().map(|h| json!([h.at, h.function, (h.share * ms * 1000.0).round() / 1000.0])).collect()
}
