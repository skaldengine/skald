//! Was ein Spiel zum Erzählen braucht, aus Textdateien: Gespräche, Tatsachen, Aufgaben, Gegenstände, Wissen, Fähigkeiten.
//! Hier wird gelesen und geprüft, den Ablauf machen die Bausteine `skald/dialogue`, `quests`, `bag`, `codex`, `skills`.
//! Alles, was sich im Spiel ändert, steht in `store` und damit im Spielstand.
mod desc;
mod facts;
mod kits;
pub mod talk;

pub use desc::{CastDesc, CodexDesc, ItemDesc, QuestDesc, SkillDesc, Spot, StepDesc};
pub use facts::{Fact, Facts, near};
pub use kits::{
    BagDesc, ChestDesc, FeatDesc, GiftDesc, HintDesc, Kits, LevelsDesc, MapDesc, Pile, PlaceDesc, RecipeDesc, ShopDesc,
    StockDesc,
};
pub use talk::Talk;

use crate::Folder;
use anyhow::{Context, Result, ensure};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Story {
    pub cast: BTreeMap<String, CastDesc>,
    pub talks: BTreeMap<String, Talk>,
    pub facts: Facts,
    pub quests: BTreeMap<String, QuestDesc>,
    pub items: BTreeMap<String, ItemDesc>,
    pub codex: BTreeMap<String, CodexDesc>,
    pub skills: BTreeMap<String, SkillDesc>,
    pub kits: Kits,
}
fn one<T: DeserializeOwned + Default>(a: &Folder, file: &str) -> Result<T> {
    if crate::files::exists(a.game.join(file)) { a.toml(file) } else { Ok(T::default()) }
}
fn folder<T: DeserializeOwned>(a: &Folder, dir: &str) -> Result<BTreeMap<String, T>> {
    a.list(dir, "toml").into_iter().map(|n| Ok((n.clone(), a.toml(&format!("{dir}/{n}.toml"))?))).collect()
}
impl Story {
    pub fn load(a: &Folder) -> Result<Self> {
        let mut s = Self {
            cast: one(a, "dialogue/cast.toml")?,
            facts: Facts::new(one(a, "facts.toml")?).context("facts.toml")?,
            quests: folder(a, "quests")?,
            items: one(a, "items.toml")?,
            codex: folder(a, "codex")?,
            skills: one(a, "skills.toml")?,
            ..Default::default()
        };
        s.kits = Kits::load(a, &s.items)?;
        for (n, q) in &s.quests {
            q.check().with_context(|| format!("quests/{n}.toml"))?;
        }
        let known = |k: &String| s.skills.contains_key(k);
        for (n, k) in &s.skills {
            ensure!(k.needs.iter().all(known), "skills.toml: '{n}' needs a skill that does not exist");
        }
        let names = s.speakers();
        for n in a.list("dialogue", "talk") {
            let t = Talk::parse(&n, &a.text(&format!("dialogue/{n}.talk"))?, &names)?;
            s.talks.insert(n, t);
        }
        for t in s.talks.values() {
            for (file, node) in t.away() {
                let to = s.talks.get(file);
                let to = to.with_context(|| format!("dialogue/{}.talk: there is no dialogue/{file}.talk", t.name))?;
                to.node(node).with_context(|| format!("dialogue/{}.talk", t.name))?;
            }
        }
        Ok(s)
    }
    /// Alle Sprecher, zuerst der Spieler
    pub fn speakers(&self) -> Vec<String> {
        let mut v: Vec<String> = self.cast.keys().cloned().collect();
        v.sort_by_key(|n| !self.cast[n].player);
        v
    }
    /// Alle Texte zum Übersetzen außer denen aus `texts/`: Schlüssel, wer oder was, Text
    pub fn texts(&self) -> Vec<(String, String, String)> {
        let mut out: Vec<(String, String, String)> = vec![];
        let mut put = |key: String, what: &str, text: &str| {
            if !text.is_empty() {
                out.push((key, what.into(), text.into()));
            }
        };
        for (n, c) in &self.cast {
            put(format!("cast.{n}"), "name", &c.name);
        }
        for (n, q) in &self.quests {
            put(format!("quest.{n}.title"), "quest", &q.title);
            put(format!("quest.{n}.text"), "journal", &q.text);
            put(format!("quest.{n}.after"), "journal", &q.after);
            for s in &q.step {
                put(format!("quest.{n}.{}", s.id), "objective", &s.text);
                put(format!("quest.{n}.{}.note", s.id), "journal", &s.note);
                put(format!("quest.{n}.{}.hint", s.id), "hint", &s.hint);
            }
        }
        for (n, i) in &self.items {
            put(format!("item.{n}.name"), "item", &i.name);
            put(format!("item.{n}.text"), "item", &i.text);
            // Überschriften der Tasche. Doppelte wirft der Aufrufer weg
            put(format!("ui.kind_{}", i.kind), "kind of item", &i.kind);
            i.stats.keys().for_each(|s| put(format!("ui.stat_{s}"), "value of an item", s));
            i.slot.iter().for_each(|s| put(format!("ui.slot_{s}"), "place for equipment", s));
        }
        for (n, c) in &self.codex {
            put(format!("codex.{n}.title"), "codex", &c.title);
            put(format!("codex.{n}.text"), "codex", &c.text);
            put(format!("codex.{n}.group"), "codex", &c.group);
        }
        for (n, s) in &self.skills {
            put(format!("skill.{n}.name"), "skill", &s.name);
            put(format!("skill.{n}.text"), "skill", &s.text);
            put(format!("ui.group_{}", s.group), "group of skills", &s.group);
        }
        self.kits.texts(&mut put);
        for t in self.talks.values() {
            out.extend(t.texts());
            for n in t.notes() {
                out.push((format!("choice.{n}"), "note beside an answer".into(), n.into()));
            }
        }
        out
    }
}
