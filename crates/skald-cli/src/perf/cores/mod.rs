//! `skald perf cores`: welcher Thread auf welchem Kern woran rechnete, als Zahlen, als Bild und als Datei, die sich im
//! Browser aufziehen lässt.
#[cfg(feature = "dev")]
mod files;
#[cfg(feature = "dev")]
mod picture;
#[cfg(feature = "dev")]
pub use files::save;

use crate::engine::measure::r2;
use serde_json::{Value, json};
use skald_work::lanes::{Lanes, Thread};

/// Höchstens so viele Abschnitte je Thread, und so viele, an denen nur einer rechnet
const NAMED: usize = 5;
const ALONE: usize = 12;
/// Kürzeres je Bild fehlt (ms)
const LEAST: f32 = 0.005;

/// Auswertung in Zahlen, alle Zeiten je Bild in ms
pub fn report(l: &Lanes, frames: usize) -> Value {
    let (c, n) = (l.sum(), frames.max(1) as f32);
    let per = |ms: f32| r2(ms / n);
    let busy: f32 = c.threads.iter().map(|t| t.busy).sum();
    let line = |t: &Thread| {
        let parts = t.parts.iter().filter(|p| p.1 / n >= LEAST).take(NAMED);
        let parts: Vec<_> = parts.map(|p| format!("{} {:.2}", p.0, p.1 / n)).collect();
        json!([t.name, per(t.busy), (t.busy / c.ms.max(1e-3) * 100.0).round(), t.cores, parts])
    };
    let alone = c.alone.iter().filter(|a| a.1 / n >= LEAST).take(ALONE);
    json!({
        "frames": frames, "frame_ms": per(c.ms), "busy_cores": r2(busy / c.ms.max(1e-3)),
        "columns": ["thread", "ms", "percent", "cores", "parts"],
        "threads": c.threads.iter().map(line).collect::<Vec<_>>(),
        "cores": c.cores.iter().map(|(k, ms)| json!([k, per(*ms)])).collect::<Vec<_>>(),
        "at_once_ms": c.at_once.iter().map(|ms| per(*ms)).collect::<Vec<_>>(),
        "alone_ms": alone.map(|(name, ms)| json!([name, per(*ms)])).collect::<Vec<_>>(),
        // Ton, Treiber, Physik auf rayon: Sie rechnen, schreiben aber nichts auf
        "other_threads_ms": per((l.burned as f64 * 1e-6) as f32 - busy).max(0.0),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use skald_work::lanes::{Lane, Span};
    #[test]
    fn times_are_per_frame() {
        let ms = 1_000_000;
        let span = |name, from: u64, to: u64, core| Span { name, from: from * ms, to: to * ms, core };
        let main = Lane { name: "main".into(), spans: vec![span("frame", 0, 6, 2), span("frame", 10, 16, 2)] };
        let hand = Lane { name: "hand 0".into(), spans: vec![span("table", 2, 4, 7)] };
        let l = Lanes { from: 0, to: 20 * ms, all: vec![main, hand], burned: 18 * ms };
        let r = report(&l, 2);
        assert_eq!((r["frame_ms"].as_f64(), r["busy_cores"].as_f64().map(|v| v.round())), (Some(10.0), Some(1.0)));
        assert_eq!(r["threads"][0], json!(["main", 6.0, 60.0, [2], ["frame 6.00"]]));
        assert_eq!(r["at_once_ms"], json!([4.0, 5.0, 1.0]));
        assert_eq!(r["alone_ms"], json!([["frame", 5.0]]));
        assert_eq!(r["other_threads_ms"], json!(2.0));
    }
}
