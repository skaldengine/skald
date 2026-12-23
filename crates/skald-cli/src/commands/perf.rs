//! `perf`: Zeit der Grafikkarte je Abschnitt, Speicher und Warnungen.
use super::{
    Command,
    args::{Args, Kind::*, may},
    view::view,
};
use crate::{
    boot,
    dev::Dev,
    engine::measure::{measure, r2},
    hitch::list::list,
    session::{Session, warnings},
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};

pub const PERF: Command = Command::new(
    "perf",
    "Measure GPU time per pass, with memory, resolution and warnings. 'skald perf hitches' lists the frames that took \
     too long while the game ran in a window, 'skald perf hitches 3' shows one with every time.",
    &[
        may("what", Text, "'hitches' to look at recorded hitches instead"),
        may("nr", Num, "Number of the hitch"),
        may("frames", Num, "Frames to measure, default 90"),
        may("memory", Bool, "List the largest memory allocations"),
    ],
    perf,
)
.with_view();

fn perf(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    if let Some(w) = a.text("what") {
        ensure!(w == "hitches", "perf: unknown '{w}'. Allowed: hitches");
        return list(&boot::notes_dir(&d.root), a.num("nr").map(|n| n as u32));
    }
    let e = view(&s.e, a)?.unwrap_or(d.eye);
    let f = (a.num("frames").unwrap_or(90.0) as u32).max(8);
    let times = measure(&mut s.e, &e, f)?;
    let (mut t, sum) = (times.passes, times.total);
    t.sort_by(|a, b| b.1.total_cmp(&a.1));
    let passes: Vec<Value> = t.iter().map(|x| json!([x.0, r2(x.1)])).collect();
    let (used, vram) = s.e.gpu.memory();
    let g = s.e.r.res.streaming();
    let [on, visible] = s.e.r.lamp_counts();
    let mut j = json!({
        "gpu_ms": r2(sum), "budget_ms": r2(s.budget()), "fps_possible": (1000.0 / sum.max(0.1)).round(),
        "passes": passes, "render": s.e.r.render_size(), "output": s.e.size, "scale": s.e.r.quality.scale,
        "clusters": s.e.r.stats.clusters, "triangles": s.e.r.stats.tris, "vram_mb": [used >> 20, vram >> 20],
        "geometry": {
            "pages": [g.used, g.pages, g.room], "missing": g.missing, "coarser": r2(g.rough),
            "ray_parts": g.ray_parts, "ray_mb": g.ray_bytes >> 20, "lists_full": r2(s.e.r.stats.load),
        },
        "lights": { "on": on, "visible": visible },
        "warnings": warnings(s, sum),
    });
    if a.yes("memory") {
        j["memory"] = s.e.gpu.memory_by_name().iter().take(30).map(|(n, c, b)| json!([n, c, b >> 20])).collect();
    }
    Ok(j)
}
