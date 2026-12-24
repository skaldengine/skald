//! `ai`: Warum tut diese Figur das? Dazu Netz, Wege und Sinne im Bild zeigen.
use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{dev::Dev, session::Session};
use anyhow::{Result, bail};
use serde_json::{Value, json};

pub const AI: Command = Command::new(
    "ai",
    "What characters know, want and do. list: everybody in one line. why <name>: the answer in a few sentences. who \
     <name>: options with scores and reasons, history. squads: who does what for whom. opinions <name>: how people \
     like somebody and what they remember. load: decisions and searches in the last second. show \
     mesh,paths,senses,places,cover: draw into the picture, show off: stop. mesh: size and cost of the navigation \
     mesh.",
    &[
        may("what", Text, "list, why, who, squads, opinions, load, show or mesh. Default: list"),
        may("name", Text, "why, who, opinions: name of the entity. show: what to draw"),
    ],
    ai,
);

fn ai(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let name = a.text("name").unwrap_or("");
    match a.text("what").unwrap_or("list") {
        "list" => Ok(json!({ "minds": s.e.game.script.json("return require('skald/ai').all()")? })),
        x @ ("who" | "why") => {
            let r = s.e.game.script.json(&format!("return require('skald/ai').{x}({name:?})"))?;
            if r.is_null() {
                bail!("ai {x}: '{name}' has no mind. `skald ai list` names everybody who has one");
            }
            Ok(if x == "why" { json!({ "name": name, "why": r }) } else { r })
        }
        "squads" => Ok(json!({ "squads": s.e.game.script.json("return require('skald/ai').squads()")? })),
        "opinions" => {
            let r = s.e.game.script.json(&format!("return require('skald/ai').opinions({name:?})"))?;
            if r.is_null() {
                bail!("ai opinions: there is nothing called '{name}'. Name the player: `skald ai opinions hero`");
            }
            Ok(r)
        }
        "load" => s.e.game.script.json("return require('skald/ai').load()"),
        "show" => {
            s.e.game.script.eval(&format!("nav:show({name:?})"))?;
            Ok(json!({ "showing": name }))
        }
        "mesh" => mesh(s),
        x => bail!("ai: '{x}' is unknown. Allowed: list, why, who, squads, opinions, load, show, mesh"),
    }
}
/// Zahlen zum Netz der Szene
fn mesh(s: &Session) -> Result<Value> {
    let w = s.e.game.world.borrow();
    let Some(n) = &w.ai.nav else { bail!("this scene has no navigation mesh. Add a [nav] table to the scene file") };
    let nets: Vec<_> = n
        .nets
        .iter()
        .map(|k| {
            json!({
                "agent": k.desc.name,
                "radius": k.desc.radius,
                "tiles": k.mesh.count(),
                "polygons": k.mesh.polys,
                "jumps": k.mesh.jumps().count(),
                "kilobytes": k.mesh.bytes() / 1024,
            })
        })
        .collect();
    Ok(json!({
        "nets": nets,
        "around": n.desc.around,
        "built_ms": n.built.0,
        "tiles_from_cache": n.built.1,
        "updating": n.busy(),
        "walkers": w.ai.walk.list.len(),
        "polygons_searched": w.ai.walk.load.0,
        "waiting_for_a_path": w.ai.walk.load.1,
        "sight_rays": w.ai.senses.rays,
    }))
}
