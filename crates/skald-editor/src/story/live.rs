//! Stand der Geschichte im laufenden Spiel, ein paar Mal je Sekunde nachgesehen.
use crate::editor::{Ask, Cx};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Now {
    at: Option<Instant>,
    /// Laufendes Gespräch und sein Knoten
    pub talk: String,
    pub node: String,
    /// `camp/gate`: schon besucht
    pub seen: BTreeSet<String>,
    pub quests: Value,
    pub facts: BTreeMap<String, Value>,
}
const ASK: &str = "local D = require('skald/dialogue')
local t = D.now
if not t then return {} end
for i = math.min(t.pc, #t.talk.ops), 1, -1 do
    local o = t.talk.ops[i]
    if o.op == 'node' then return { talk = t.file, node = o.name } end
end
return { talk = t.file }";

pub fn watch(cx: &mut Cx) {
    let now = &mut cx.ed.story.now;
    if !cx.ed.play.on() {
        if now.at.is_some() {
            *now = Now::default();
        }
        return;
    }
    let (Some(l), true) = (&cx.live, now.at.is_none_or(|t| t.elapsed() > Duration::from_millis(200))) else { return };
    now.at = Some(Instant::now());
    let talk = l.game.script.json(ASK).unwrap_or_default();
    let text = |k: &str| talk[k].as_str().unwrap_or_default().to_string();
    (now.talk, now.node) = (text("talk"), text("node"));
    let w = l.game.world.borrow();
    let seen = w.store.get("_talks").and_then(|t| t["seen"].as_object());
    now.seen = seen.into_iter().flatten().map(|s| s.0.clone()).collect();
    now.quests = w.store.get("quests").cloned().unwrap_or_default();
    let all = w.story.facts.0.keys();
    now.facts = all.filter_map(|k| Some((k.clone(), w.story.facts.get(&w.store, k)?.clone()))).collect();
}
/// Im laufenden Spiel ausführen, oder es dafür erst starten
pub fn run(cx: &mut Cx, code: String) {
    if !cx.ed.play.on() {
        cx.ed.ask(Ask::Play(cx.ed.play.start));
    }
    cx.ed.ask(Ask::Code(code));
    cx.ed.show.push("viewport".into());
}
pub fn play(cx: &mut Cx, talk: &str, node: &str) {
    run(cx, format!("go(function() require('skald/dialogue').play('{talk}/{node}') end)"));
}
/// Eine Tatsache im laufenden Spiel ändern, wie `facts.x = …` in einem Skript
pub fn set(cx: &mut Cx, name: &str, v: &Value) {
    let v = if v.is_string() { format!("{v}") } else { v.to_string() };
    run(cx, format!("facts.{name} = {v}"));
    cx.ed.story.now.at = None;
}
