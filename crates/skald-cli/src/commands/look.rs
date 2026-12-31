use super::{
    Command,
    args::{Args, Kind::*, may},
    only::{alone, framed},
    perf::savings::{bits, without},
    view::{note, view},
};
use crate::{
    dev::Dev,
    engine::{Eye, measure::r2},
    session::Session,
};
use anyhow::Result;
use serde_json::{Value, json};

pub const LOOK: Command = Command::new(
    "look",
    "Picture of this moment. The view also stays active for before/after comparisons; \
     --reset returns to the game camera.",
    &[
        may("out", Text, "Output file, default cache/dev/look.png"),
        may("ui", Bool, "Draw the interface too, default yes with the game camera"),
        may("reset", Bool, "Back to the game camera"),
        may("frames", Num, "Frames for the picture to settle, default 32"),
        may("without", List, "Without these shortcuts of the renderer, names from 'perf savings', or all"),
        may(
            "only",
            List,
            "Only these entities with everything below them, names with commas. The ground stays, and lamps go on \
             shining. Without --at or --cam it frames the first",
        ),
    ],
    look,
)
.with_view();

fn look(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let only = a.list("only");
    let view = view(&s.e, &Args(&framed(a, &only)))?;
    if a.yes("reset") {
        d.eye = Eye::default();
    }
    if let Some(v) = view {
        d.eye = v;
    }
    let ui = a.yes_no("ui").unwrap_or(!d.eye.free());
    let (off, frames) = (bits(&a.list("without"))?, a.num("frames").unwrap_or(32.0) as u32);
    let i = alone(s, &only, |s| without(s, off, |s| d.picture(s, frames, ui)))?;
    let p = a.out(&d.dir, "look.png");
    i.save(&p)?;
    let w = s.e.game.world.borrow();
    let camera = json!({
        "pos": d.eye.pos.unwrap_or(w.cam.pos).to_array(),
        "target": d.eye.target.unwrap_or(w.cam.target).to_array(),
        "fov": d.eye.fov.unwrap_or(w.cam.fov),
    });
    let mut v = json!({
        "images": [p], "time": w.seconds(), "scene": w.scene_name, "camera": camera,
        "gpu_ms": r2(s.e.gpu_ms()), "error": s.error, "note": note(&s.e, &d.eye),
    });
    if let Some(why) = d.outdated() {
        v["warning"] = why.into();
    }
    Ok(v)
}
