use super::{
    super::{
        args::Args,
        view::{note, view},
    },
    larger::larger,
    parts, sets,
    trees::without_picture,
};
use crate::{
    dev::Dev,
    engine::measure::{measure, r2},
    perf::ram,
    session::{Session, warnings},
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_render::Making;

pub fn gpu(d: &mut Dev, s: &mut Session, a: &Args, frames: u32) -> Result<Value> {
    let e = view(&s.e, a)?.unwrap_or(d.eye);
    let times = measure(&mut s.e, &e, frames)?;
    let (mut t, sum) = (times.passes, times.total);
    t.sort_by(|a, b| b.1.total_cmp(&a.1));
    let passes: Vec<Value> = t.iter().map(|x| json!([x.0, r2(x.1)])).collect();
    let (used, vram) = s.e.gpu.memory();
    let g = s.e.r.res.streaming();
    let [on, near, visible] = s.e.r.lamp_counts();
    let [pictures, coarser, fewer] = s.e.r.eased().map(|e| e.map(r2));
    let mut j = json!({
        "gpu_ms": r2(sum), "budget_ms": r2(s.budget()), "fps_possible": (1000.0 / sum.max(0.1)).round(),
        "passes": passes, "render": s.e.r.render_size(), "output": s.e.size, "scale": s.e.r.quality.scale,
        "land": s.e.land_count(), "clusters": s.e.r.stats.clusters, "triangles": s.e.r.stats.tris, "vram_mb": [used >> 20, vram >> 20],
        "geometry": {
            "pages": [g.used, g.pages, g.room], "missing": g.missing, "coarser": r2(g.rough),
            "ray_parts": g.ray_parts, "ray_mb": g.ray_bytes >> 20, "lists_full": r2(s.e.r.stats.load),
            "fading": s.e.r.stats.leaving,
            "tree_pictures": s.e.r.stats.cards,
            "eased": { "pictures": pictures, "coarser": coarser, "fewer": fewer },
        },
        "lights": { "on": on, "near": near, "visible": visible },
        "warnings": warnings(s, sum),
        "note": note(&s.e, &e),
    });
    let m = s.e.r.making();
    let held = d.being_made();
    if m != Making::default() || !held.is_empty() {
        let begun: Vec<_> = held.into_iter().chain(m.begun).collect();
        j["programs"] = json!({
            "draw": m.draws, "being_made": begun, "in_line": m.in_line, "for_later": m.later,
        });
        let all = larger(s, &e);
        if !all.is_empty() {
            j["programs"]["larger"] = all.into();
        }
    }
    let trees = without_picture(s, &e);
    if !trees.is_empty() {
        j["geometry"]["trees_without_picture"] = trees.into();
    }
    let own = own_steps(s, &t);
    if !own.is_empty() {
        j["shaders_of_the_game"] = own.into();
    }
    if a.yes("parts") {
        parts::add(&mut j, s, &e, frames, &t)?;
    }
    if a.yes("memory") {
        j["memory"] = largest(s);
    }
    Ok(j)
}
fn own_steps(s: &Session, times: &[(String, f32)]) -> Vec<Value> {
    let w = s.e.game.world.borrow();
    let screens = w.scene.screen.iter().map(|d| (format!("[[screen]] {}", d.key()), d.limit));
    let all = w.scene.compute.iter().map(|d| (format!("[[compute]] {}", d.name), d.limit)).chain(screens);
    let ms = |n: &String| times.iter().find(|t| t.0 == *n).map(|t| r2(t.1));
    all.map(|(n, limit)| json!({ "step": n, "ms": ms(&n), "limit_ms": (limit > 0.0).then(|| r2(limit)) })).collect()
}
fn largest(s: &Session) -> Value {
    s.e.gpu.memory_by_name().iter().take(30).map(|(n, c, b)| json!([n, c, b >> 20])).collect()
}
pub fn memory(s: &mut Session, of: Option<&str>) -> Result<Value> {
    let (used, vram) = s.e.gpu.memory();
    let kb = |b: usize| b as u64 >> 10;
    Ok(json!({
        "ram_mb": ram(),
        "ram_by_kind_mb": s.e.a.held().into_iter().map(|(n, count, b)| json!([n, count, b >> 20])).collect::<Vec<_>>(),
        "scripts_kb": kb(s.e.game.script.lua.used_memory()),
        "vram_mb": [used >> 20, vram >> 20],
        "vram_by_name_mb": largest(s),
        "texture_sets": sets::sets(s, of),
        "textures_eased": r2(s.e.stock.eased()),
    }))
}
