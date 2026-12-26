use super::{Command, args::Args};
use crate::{
    dev::Dev,
    engine::measure::r2,
    session::{Session, warnings},
    unseen,
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::script::readings;

pub const STATE: Command = Command::new(
    "state",
    "Short overview: scene, time, frame rate, errors, warnings, last output of print().",
    &[],
    state,
);

fn state(d: &mut Dev, s: &mut Session, _: &Args) -> Result<Value> {
    let m = s.meter.avg(120);
    let w = s.e.game.world.borrow();
    let n = w.log.len().saturating_sub(12);
    let mut out = json!({
        "game": s.e.a.info.title, "scene": w.scene_name, "time": w.seconds(),
        "frames": s.e.game.replay.frames.len(), "paused": s.paused, "bot": s.e.game.bot,
        "error": s.error, "file_error": s.banner, "components_off": s.e.game.script.faults(),
        "fps": if m[0] > 0.0 { r2(1000.0 / m[0]) } else { 0.0 },
        "gpu_ms": r2(m[2]), "cpu_ms": r2(m[1]), "worst_ms": r2(s.meter.worst()),
        "resolution": s.e.r.render_size(), "output": s.e.size,
        "warnings": warnings(s, m[2]), "log": w.log[n..],
        "weather": w.scene.weather.as_ref().map(|_| readings(&w.weather)),
        "time_of_day": w.scene.sky.as_ref().map(|s| r2(s.time)),
        "last_change": d.last.as_ref().map(|l| l["id"].clone()),
    });
    if s.e.gpu.is_paper()
        && let Some(o) = out.as_object_mut()
    {
        ["fps", "gpu_ms", "resolution", "output"].iter().for_each(|k| drop(o.remove(*k)));
        o.insert("card".into(), json!(unseen::none()));
    }
    Ok(out)
}
