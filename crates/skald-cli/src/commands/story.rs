//! `story`: was in der Geschichte gerade gilt, an einem Ort.
use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{dev::Dev, session::Session};
use anyhow::Result;
use serde_json::{Map, Value, json};

pub const STORY: Command = Command::new(
    "story",
    "What is true in the story right now: facts, quests, bag, skills, codex, running conversation and its choices.",
    &[may("filter", Text, "Only facts with this in their name"), may("changed", Bool, "Only facts that have changed")],
    story,
);

fn story(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    // Nur nachsehen, deshalb nicht in die Aufzeichnung
    let talk = s.e.game.script.eval(
        "local D = require('skald/dialogue')
        return D.now and { talk = D.now.file, line = D.history[#D.history], choices = D.choices() }",
    )?;
    let w = s.e.game.world.borrow();
    let (want, changed) = (a.text("filter").unwrap_or(""), a.yes("changed"));
    let mut facts = Map::new();
    for (k, f) in w.story.facts.0.iter().filter(|(k, _)| k.contains(want)) {
        let v = w.story.facts.get(&w.store, k).cloned().unwrap_or_default();
        if !changed || v != f.value {
            facts.insert(k.clone(), v);
        }
    }
    let talk = serde_json::from_str(&talk).unwrap_or(if talk == "nil" { Value::Null } else { talk.into() });
    let of = |k: &str| w.store.get(k).cloned().unwrap_or_default();
    Ok(json!({
        "facts": facts, "quests": of("quests"), "following": of("_follow"), "bag": of("bag"), "skills": of("skills"),
        "codex": of("codex"), "language": w.texts.language(),
        "conversation": talk,
        "visited": w.store.get("_talks").map(|t| t["seen"].clone()),
    }))
}
