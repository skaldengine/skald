//! Alle Läufe zusammen: gleiche Befunde einmal, mit der kürzesten Aufzeichnung, dazu Zahlen und der Vergleich mit gestern.
use super::{
    cover::{Cover, FIELD, Sum},
    finding::{Finding, Kind},
    ground,
    plan::Known,
    run::{Outcome, Run},
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use skald_core::assets::Assets;
use std::{collections::BTreeMap, path::Path};

/// So viele Bilder läuft eine Aufzeichnung nach dem Befund noch weiter
const AFTER: usize = 90;

/// Ein Befund aus allen Läufen
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Item {
    pub id: usize,
    #[serde(flatten)]
    pub finding: Finding,
    pub title: String,
    pub weight: u8,
    /// So viele Läufe haben ihn, und welcher zeigt ihn
    pub runs: usize,
    pub run: usize,
    pub style: String,
    pub replay: String,
    pub picture: Option<String>,
    /// Kam beim Nachspielen dasselbe heraus?
    pub reproduced: Option<bool>,
    /// Warum er so sein darf, aus `[[known]]`
    pub known: Option<String>,
    /// Beim letzten Mal gab es ihn noch nicht
    pub new: bool,
}
#[derive(Default)]
pub struct All {
    pub items: Vec<Item>,
    pub cover: Cover,
    pub runs: Vec<Value>,
    pub stats: Vec<Stat>,
    pub deaths: Vec<(String, [f32; 3], usize)>,
}
/// Zahlen eines Laufs für die Auswertung nach Art und Variante
pub struct Stat {
    pub style: String,
    pub variant: String,
    pub won: bool,
    pub t: f32,
    pub deaths: usize,
    pub hurt: f32,
    pub healed: f32,
    pub foe: Option<f32>,
}
impl All {
    /// Einen Lauf dazunehmen. Schreibt Aufzeichnungen sofort, damit sie nicht im Speicher liegen
    pub fn add(&mut self, r: Run, dir: &Path) -> Result<()> {
        self.cover.add(&r.cover);
        let won = matches!(r.outcome, Outcome::Won | Outcome::Goals);
        for f in &r.found {
            let old = self.items.iter().position(|i| i.finding.same(f));
            let k = old.unwrap_or_else(|| {
                let id = self.items.len() + 1;
                self.items.push(Item {
                    id,
                    finding: Finding { frame: usize::MAX, ..f.clone() },
                    title: f.kind.title().into(),
                    weight: f.kind.weight(),
                    runs: 0,
                    run: r.number,
                    style: r.style.into(),
                    replay: format!("{id}.replay"),
                    picture: None,
                    reproduced: None,
                    known: None,
                    new: true,
                });
                id - 1
            });
            let i = &mut self.items[k];
            i.runs += 1;
            // Die kürzeste Aufzeichnung ist die nützlichste
            if f.frame < i.finding.frame {
                (i.finding, i.run, i.style) = (f.clone(), r.number, r.style.into());
                let mut cut = r.replay.clone();
                cut.frames.truncate(f.frame + AFTER);
                cut.evals.retain(|e| e.0 <= cut.frames.len());
                cut.save(&dir.join(&i.replay))?;
            }
        }
        self.deaths.extend(r.deaths.iter().map(|(s, p, _)| (s.clone(), p.to_array(), r.number)));
        self.stats.push(Stat {
            style: r.style.into(),
            variant: r.variant.clone(),
            won,
            t: r.t,
            deaths: r.deaths.len(),
            hurt: r.hurt,
            healed: r.healed,
            foe: r.foe,
        });
        self.runs.push(json!({
            "run": r.number, "seed": r.seed, "style": r.style, "device": r.device, "variant": r.variant,
            "outcome": r.outcome, "seconds": round(r.t), "deaths": r.deaths.len(), "damage": round(r.hurt),
            "healed": round(r.healed), "foe_left": r.foe.map(|f| round(f * 100.0)), "goals": r.goals, "findings": r.found.len(),
            "measured": { "frame_ms": r.cost, "slowest_at": { "scene": r.slow.0, "second": round(r.slow.1) },
                          "seconds": round(r.secs) },
        }));
        Ok(())
    }
    /// Was erst aus allen Läufen hervorgeht: Hat auch nur einer das Ziel erreicht, ist es nicht unerreichbar
    pub fn settle(&mut self, reached: &dyn Fn(&str) -> bool, known: &[Known], dir: &Path) {
        self.items.retain(|i| {
            let keep = !(matches!(i.finding.kind, Kind::Unreachable | Kind::NoAnswer) && reached(&i.finding.about));
            if !keep {
                let _ = std::fs::remove_file(dir.join(&i.replay));
            }
            keep
        });
        for i in &mut self.items {
            i.known = known.iter().find(|k| k.is(&i.finding)).map(|k| k.why.clone());
        }
        self.items.sort_by_key(|i| {
            (i.known.is_some(), std::cmp::Reverse(i.weight), i.finding.kind, std::cmp::Reverse(i.runs), i.id)
        });
    }
    /// Gewinnquote, Schaden und Heilung je Art und Variante
    pub fn balance(&self) -> Vec<Value> {
        let mut by: BTreeMap<(&str, &str), Vec<&Stat>> = BTreeMap::new();
        self.stats.iter().for_each(|s| by.entry((&s.variant, &s.style)).or_default().push(s));
        let row = |((v, st), l): (&(&str, &str), &Vec<&Stat>)| {
            let n = l.len() as f32;
            let mean = |f: &dyn Fn(&Stat) -> f32| round(l.iter().map(|s| f(s)).sum::<f32>() / n);
            let foe: Vec<f32> = l.iter().filter_map(|s| s.foe).collect();
            let foe = (!foe.is_empty()).then(|| round(foe.iter().sum::<f32>() / foe.len() as f32 * 100.0));
            json!({ "variant": v, "style": st, "runs": l.len(), "finished": mean(&|s| s.won as u8 as f32 * 100.0),
                    "deaths": mean(&|s| s.deaths as f32), "damage": mean(&|s| s.hurt), "healed": mean(&|s| s.healed),
                    "foe_left": foe, "seconds": mean(&|s| s.t) })
        };
        by.iter().map(row).collect()
    }
}
fn round(v: f32) -> f64 {
    (v as f64 * 10.0).round() / 10.0
}
/// Befunde vom letzten Mal, die es nicht mehr gibt. Markiert zugleich, was neu ist
pub fn compare(items: &mut [Item], old: Option<Value>) -> Option<Vec<Item>> {
    let old: Vec<Item> = serde_json::from_value(old?.get("findings")?.clone()).ok()?;
    items.iter_mut().for_each(|i| i.new = !old.iter().any(|o| o.finding.same(&i.finding)));
    Some(old.into_iter().filter(|o| !items.iter().any(|i| i.finding.same(&o.finding))).collect())
}
/// Was es im Spiel gibt, damit man sieht, was noch keiner benutzt hat
fn missing(a: &Assets, s: &Sum) -> Value {
    // Sie gehen mit dem Stick, Richtungen sind für sie keine Tasten
    const STEER: [&str; 5] = ["left", "right", "up", "down", "walk"];
    let acts = &a.desk.settings.actions.list;
    let open = |n: &String| !s.actions.contains(n) && !STEER.contains(&n.as_str());
    let acts: Vec<_> = acts.iter().filter(|x| x.group != "menu" && open(&x.name)).map(|x| &x.name).collect();
    let story = skald_core::story::Story::load(a).unwrap_or_default();
    let nodes = story.talks.iter().flat_map(|(n, t)| t.nodes.keys().map(move |k| format!("talk {n}/{k}")));
    let steps = story.quests.iter().flat_map(|(n, q)| q.step.iter().map(move |s| format!("quest {n}.{}=done", s.id)));
    let story: Vec<_> = nodes.chain(steps).filter(|n| !s.story.contains(n)).collect();
    json!({ "actions": acts, "story": story })
}
pub struct Head<'a> {
    pub game: &'a str,
    pub seed: u64,
    pub secs: f32,
}
/// Karten zeichnen und alles als JSON zusammenstellen
pub fn build(a: &Assets, all: &All, gone: Option<Vec<Item>>, h: &Head, dir: &Path) -> Result<Value> {
    let sum = all.cover.sum();
    let mut maps = serde_json::Map::new();
    for (scene, places) in &sum.places {
        let file = format!("map_{scene}.png");
        let r = ground::draw(a, scene, places, FIELD, &dir.join(&file))?;
        maps.insert(scene.clone(), json!({ "file": file, "left": r[0], "top": r[1], "edge": r[2], "field": FIELD }));
    }
    Ok(json!({
        "game": h.game, "seed": h.seed, "seconds": round(h.secs),
        "findings": all.items, "gone": gone, "runs": all.runs, "balance": all.balance(), "deaths": all.deaths,
        "coverage": { "places": sum.places, "actions": sum.actions, "story": sum.story, "missing": missing(a, &sum) },
        "maps": maps,
    }))
}
