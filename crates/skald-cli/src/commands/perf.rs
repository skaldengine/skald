//! `perf`: Zeit der Grafikkarte je Abschnitt, Speicher und Warnungen.
use super::{
    Command,
    args::{Args, Kind::*, may},
    view::view,
};
use crate::{
    dev::Dev,
    engine::measure::{measure, r2, total},
    session::{Session, warnings},
};
use anyhow::Result;
use serde_json::{Value, json};

pub const PERF: Command = Command::new(
    "perf",
    "Measure GPU time per pass, with memory, resolution and warnings.",
    &[may("frames", Num, "Frames to measure, default 90"), may("memory", Bool, "List the largest memory allocations")],
    perf,
)
.with_view();

fn perf(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let e = view(&s.e, a)?.unwrap_or(d.eye);
    let f = (a.num("frames").unwrap_or(90.0) as u32).max(8);
    let mut t = measure(&mut s.e, &e, f)?;
    let sum = total(&t);
    t.sort_by(|a, b| b.1.total_cmp(&a.1));
    let passes: Vec<Value> = t.iter().map(|x| json!([x.0, r2(x.1)])).collect();
    let (used, vram) = s.e.gpu.memory();
    let g = s.e.r.res.streaming();
    let mut j = json!({
        "gpu_ms": r2(sum), "budget_ms": r2(s.budget()), "fps_possible": (1000.0 / sum.max(0.1)).round(),
        "passes": passes, "render": s.e.r.render_size(), "output": s.e.size, "scale": s.e.r.quality.scale,
        "clusters": s.e.r.stats.clusters, "triangles": s.e.r.stats.tris, "vram_mb": [used >> 20, vram >> 20],
        "geometry": {
            "pages": [g.used, g.pages, g.room], "missing": g.missing, "coarser": r2(g.rough),
            "ray_parts": g.ray_parts, "ray_mb": g.ray_bytes >> 20, "lists_full": r2(s.e.r.stats.load),
        },
        "warnings": warnings(s, sum),
    });
    if a.yes("memory") {
        j["memory"] = s.e.gpu.memory_by_name().iter().take(30).map(|(n, c, b)| json!([n, c, b >> 20])).collect();
    }
    Ok(j)
}
