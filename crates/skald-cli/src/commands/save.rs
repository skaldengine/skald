//! `save`: Spielstände des laufenden Spiels ansehen, laden und schreiben.
use super::{
    Command,
    args::{Args, Kind::*, may},
    moment,
};
use crate::{dev::Dev, engine::idle, session::Session};
use anyhow::{Result, bail};
use serde_json::{Value, json};

pub const SAVE: Command = Command::new(
    "save",
    "Saved games: save list, save show slot1 (what is in it), save write slot1, save load slot1, save delete slot1.",
    &[
        may("action", Text, "list, show, load, write or delete, default list"),
        may("slot", Text, "Name of the save"),
        may("name", Text, "write: name that the menu shows"),
    ],
    save,
);

fn save(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let saves = s.e.a.saves.clone();
    let action = a.text("action").unwrap_or("list");
    if action == "list" {
        return Ok(json!({"saves": saves.list(), "folder": saves.dir()}));
    }
    let slot = a.need_text("slot")?;
    let call = |f: &str, more: &str| format!("require('skald/save').{f}({slot:?}{more})");
    match action {
        "show" => {
            let (head, store) = saves.load(slot)?;
            Ok(json!({"head": head, "store": store}))
        }
        "load" => {
            s.e.game.eval(&call("load", ""))?;
            // Der Wechsel geschieht am Ende des nächsten Schritts
            s.advance(idle(), 2, &d.eye)?;
            moment(s)
        }
        "write" => {
            s.e.game.eval(&call("write", &format!(", {{ name = {:?} }}", a.text("name").unwrap_or(""))))?;
            // Zeichnen, damit das Bild dazu entsteht
            (0..4).try_for_each(|_| s.e.draw(None, &Default::default()).map(drop))?;
            saves.finish();
            Ok(json!({"saved": saves.list().into_iter().find(|h| h.slot == slot)}))
        }
        "delete" => Ok(json!({"deleted": saves.delete(slot)})),
        _ => bail!("save: unknown action '{action}'. Available: list, show, load, write, delete"),
    }
}
