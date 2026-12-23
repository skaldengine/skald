//! `perf budget`: die laufende Szene messen und mit `budget.toml` vergleichen.
use super::cpu::run;
use crate::{
    dev::Dev,
    engine::measure::{measure, r2},
    perf::{self, BUDGET, limits, sentences},
    session::Session,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_work::Measured;
use std::fmt::Write;

/// So viel Luft lassen neue Grenzen über dem, was gerade gemessen wurde
const AIR: f32 = 1.5;

pub fn budget(d: &mut Dev, s: &mut Session, frames: u32, write: bool) -> Result<Value> {
    let t = run(s, frames)?;
    let mut got = t.measured("cpu");
    // Das Warten auf die Karte gehört nicht zur Arbeit
    let of = |k: &str| got.parts.get(k).copied().unwrap_or(0.0);
    let (step, draw) = (of("step"), of("draw") - of("wait for the card"));
    let gpu = measure(&mut s.e, &d.eye, 60)?.total;
    got.values.retain(|k, _| k.starts_with("alloc"));
    let mb = |b: u64| (b >> 20) as f32;
    got.values.extend([
        ("step_ms".into(), step),
        ("draw_ms".into(), draw),
        ("gpu_ms".into(), gpu),
        ("ram_mb".into(), mb(skald_work::ram().private)),
        ("vram_mb".into(), mb(s.e.gpu.memory().0)),
    ]);
    let (scene, game) = (s.e.game.world.borrow().scene_name.clone(), s.e.a.name().to_string());
    if write {
        self::write(s, &scene, &got)?;
    }
    let (table, setup) = (limits(&s.e.a)?, format!("{}x{} {}", s.e.size[0], s.e.size[1], s.e.gpu.limits.name));
    let entry = perf::entry(&d.root, "perf", &scene, setup, got.clone());
    perf::history(&d.root, &game).add(entry)?;
    let (over, of) = (table.over(&scene, &got), table.of(&scene));
    let row = |(k, v): (&String, &f32)| json!([k, r2(*v), of.values.get(k).map(|l| r2(*l))]);
    Ok(json!({
        "scene": scene, "within": over.is_empty(), "over": sentences(&over, &got),
        "columns": ["what", "measured", "limit"], "values": got.values.iter().map(row).collect::<Vec<_>>(),
        "file": s.e.a.game.join(BUDGET),
        "hint": (!table.cares(&scene)).then_some("No limits for this scene yet: skald perf budget --write 1"),
    }))
}
/// Grenzen für diese Szene ans Ende der Datei. Vorhandene ändert nur ein Mensch
fn write(s: &Session, scene: &str, got: &Measured) -> Result<()> {
    let p = s.e.a.game.join(BUDGET);
    let mut text = if s.e.a.has(BUDGET) { s.e.a.text(BUDGET)? } else { INTRO.into() };
    ensure!(
        !limits(&s.e.a)?.scenes().any(|x| x == scene),
        "{} already has limits for '{scene}'. Change them there",
        p.display()
    );
    // Namen mit Punkten oder Leerzeichen brauchen Anführungszeichen
    let plain = scene.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
    let name = if plain { scene.to_string() } else { format!("{scene:?}") };
    write!(text, "\n[scene.{name}]\n")?;
    for (k, v) in &got.values {
        let v = v * AIR;
        // Gerundet liest es sich besser, genauer war die Messung ohnehin nicht
        let v = if v >= 10.0 { v.ceil() } else { (v * 10.0).ceil() / 10.0 };
        writeln!(text, "{k} = {v}")?;
    }
    std::fs::write(&p, text).with_context(|| format!("writing {}", p.display()))
}
const INTRO: &str =
    "# What a scene may cost. 'skald test' and 'skald perf budget' compare with it, see 'skald docs performance'\n";
