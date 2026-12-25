//! Die geteilten Dinge einer Welt: welche es sind, wem sie gehören und welche eigenen Werte sie tragen. Gilt mit und
//! ohne Verbindung, nur schickt ohne eine niemand etwas davon weg.
mod collect;
#[cfg(test)]
mod cost;
mod heir;
mod zones;

use super::{Deed, rules::Rules};
use crate::{
    scene::{EntityDesc, Scale},
    world::{Link, World},
};
use collect::Rest;
use glam::Vec3;
use skald_net::share::{Birth, Shelf, Texts, Value};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

pub use super::follow::plain;
pub use zones::{Name, thing_of, zone_of};

/// Schritte des Regals je Sekunde. Feiner als jedes Bild, damit auch ungleich lange Bilder ihren Platz haben
pub const FINE: f64 = 240.0;

#[derive(Clone)]
pub struct Live {
    pub sort: usize,
    pub net: u16,
    /// Eigene Werte aus `fields`
    pub own: Vec<Value>,
    pub owner: Option<usize>,
    pub figure: bool,
    pub birth: Birth,
    /// Zählt Sprünge an einen anderen Ort, damit niemand dazwischen etwas gleiten sieht
    leap: u8,
    last: Vec3,
    rest: Rest,
    /// Beim Mitspieler: Der Server sagt gerade nicht, wo es ist
    pub veiled: bool,
    /// Im letzten Bild stand es dort, wo es vermutlich ist, weil der nächste Stand auf sich warten ließ
    pub guess: bool,
    pub heft: Heft,
}
/// Was ein Ding beim Mitspieler wog, und ob es fallen konnte, bevor es hier nur noch folgte
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heft {
    pub mass: f32,
    pub falls: f32,
}
#[derive(Clone)]
pub struct Stage {
    pub rules: Arc<Rules>,
    /// Nach Nummer in der Welt
    pub live: BTreeMap<u32, Live>,
    pub nets: HashMap<u16, u32>,
    pub homes: HashMap<u32, (Link, bool)>,
    pub shelf: Shelf,
    pub state: Vec<Value>,
    state_id: u16,
    /// Beschreibungen erzeugter Dinge als JSON, jede nur einmal
    pub kinds: Vec<String>,
    known: HashMap<String, u32>,
    /// Dinge der Szene und ihrer Zonen, die es nicht mehr gibt, mit ihrem Namen auf der Leitung
    pub gone: Vec<u32>,
    /// Nummern davor stehen in der Szene, bei allen dieselben
    first: u32,
    /// Bei einem Mitspieler: zu weit weg und deshalb unsichtbar, und wie es davor war
    hidden: BTreeMap<u32, bool>,
    /// Dasselbe für das, was sie wogen. Sie stehen hier still, bis sie wiederkommen oder niemand mehr entscheidet
    pub far: BTreeMap<u32, Heft>,
    /// Sekunden seit dem Beginn dieser Welt
    pub secs: f64,
    /// Zeitpunkt des letzten Stands
    taken: f64,
}
/// Weiter kommt in einem Stand niemand von selbst, Meter je Sekunde
const JUMP: f32 = 60.0;

impl Stage {
    /// Für eine frische Welt, bevor ihr Skript läuft. `lead`: Hier wird entschieden
    pub fn new(rules: &Arc<Rules>, w: &mut World, lead: bool) -> Self {
        let mut shelf = Shelf::new(rules.plans.clone(), FINE);
        let state_id = shelf.add(rules.plans.len() - 1, Birth::State).unwrap_or(0);
        let state = blank(&rules.state().fields[1..], &shelf.texts);
        let rules = rules.clone();
        let mut s = Self {
            rules,
            live: BTreeMap::new(),
            nets: HashMap::new(),
            homes: w.first_links(),
            shelf,
            state,
            state_id,
            kinds: vec![],
            known: HashMap::new(),
            gone: vec![],
            first: w.first_free(),
            hidden: BTreeMap::new(),
            far: BTreeMap::new(),
            secs: 0.0,
            taken: 0.0,
        };
        (w.others.births, w.others.zones) = (lead.then(Vec::new), Some(vec![]));
        w.others.everywhere = s.rules.roll();
        w.follow_server(!lead);
        if lead {
            s.gone = zones::missing(w, s.first);
            s.track_scene(w);
        }
        s
    }
    /// Alles aufnehmen, was mit der Szene und ihren Zonen kam und hier noch fehlt
    fn track_scene(&mut self, w: &World) {
        let names = zones::names(w);
        // Was erst im Spiel entstand, hat sonst niemand
        let all = w.entities.iter().filter(|e| e.id < self.first || names.contains_key(&e.id));
        let all = all.filter(|e| !self.live.contains_key(&e.id));
        let fit: Vec<_> = all.filter_map(|e| Some((e.id, self.rules.sort_of(e)?))).collect();
        for (id, sort) in fit {
            self.track(w, id, sort, Birth::Scene(names.get(&id).copied().unwrap_or(id)));
        }
    }
    fn track(&mut self, w: &World, ent: u32, sort: usize, birth: Birth) {
        let Some(net) = self.shelf.add(sort, birth) else { return };
        self.enter(ent, net, sort, birth, w.get(ent).map_or(Vec3::ZERO, |e| e.pos));
    }
    pub fn enter(&mut self, ent: u32, net: u16, sort: usize, birth: Birth, last: Vec3) {
        let own = blank(&self.rules.plans[sort].fields[self.rules.sorts[sort].own..], &self.shelf.texts);
        let (rest, guess) = (Rest::default(), false);
        let (owner, figure, veiled) = (None, false, false);
        let l =
            Live { sort, net, own, owner, figure, birth, leap: 0, last, rest, veiled, guess, heft: Heft::default() };
        self.hidden.remove(&ent);
        // Es kann bis eben anders geheißen haben
        if let Some(old) = self.live.insert(ent, l) {
            self.nets.remove(&old.net);
        }
        self.nets.insert(net, ent);
    }
    /// Kann es jemandem verborgen sein?
    pub fn can_hide(&self, l: &Live) -> bool {
        self.rules.plans[l.sort].veil.is_some()
    }
    pub fn forget(&mut self, ent: u32) -> Option<Live> {
        let l = self.live.remove(&ent)?;
        self.nets.remove(&l.net);
        Some(l)
    }
    /// Neue Dinge aufnehmen, verschwundene streichen
    pub fn adopt(&mut self, w: &mut World) {
        self.tend_zones(w);
        for (id, d) in w.others.births.as_mut().map(std::mem::take).unwrap_or_default() {
            if let Some(sort) = w.get(id).and_then(|e| self.rules.sort_of(e)) {
                // Rechnen alle selbst, braucht niemand eine Beschreibung
                let n = if self.rules.roll() { 0 } else { self.kind(*d) };
                self.track(w, id, sort, Birth::Made(n));
            }
        }
        let dead: Vec<u32> = self.live.keys().filter(|id| w.get(**id).is_none()).copied().collect();
        for id in dead {
            if let Some(l) = self.forget(id) {
                self.shelf.remove(l.net);
                self.gone.extend(if let Birth::Scene(n) = l.birth { Some(n) } else { None });
            }
        }
    }
    /// Ein Ding, das der vorige Server erzeugt hat
    pub fn take_over(&mut self, w: &World, ent: u32, sort: usize, d: EntityDesc) {
        let n = self.kind(d);
        self.track(w, ent, sort, Birth::Made(n));
    }
    /// Beschreibung ohne das, was ohnehin geteilt wird
    fn kind(&mut self, mut d: EntityDesc) -> u32 {
        (d.pos, d.rot, d.ground, d.save) = (Vec3::ZERO, [0.0; 3], false, false);
        let t = serde_json::to_string(&d).unwrap_or_default();
        *self.known.entry(t).or_insert_with_key(|t| {
            self.kinds.push(t.clone());
            self.kinds.len() as u32 - 1
        })
    }
    /// Ein Ding, das gerade erst entstand, sofort aufnehmen: Ein Skript will ihm einen Wert geben
    pub fn meet(&mut self, w: &mut World, ent: u32) -> Option<&mut Live> {
        if !self.live.contains_key(&ent) && w.others.births.as_ref().is_some_and(|b| b.iter().any(|b| b.0 == ent)) {
            self.adopt(w);
        }
        self.live.get_mut(&ent)
    }
    /// Wert runden und merken. `Ok(true)`: Er ist neu
    pub fn put(&mut self, ent: u32, field: usize, v: &Value, deeds: &mut Vec<Deed>) -> Result<bool, String> {
        let Some(l) = self.live.get_mut(&ent) else { return Ok(false) };
        let f = &self.rules.plans[l.sort].fields[self.rules.sorts[l.sort].own + field];
        let v = round(&f.kind, v)?;
        let new = l.own[field] != v;
        if new {
            l.rest.new = true;
            let old = std::mem::replace(&mut l.own[field], v.clone());
            deeds.push(Deed::Field { ent, field, new: v, old });
        }
        Ok(new)
    }
    pub fn put_state(&mut self, k: usize, v: &Value, deeds: &mut Vec<Deed>) -> Result<(), String> {
        let v = round(&self.rules.state().fields[k + 1].kind, v)?;
        if self.state[k] != v {
            let old = std::mem::replace(&mut self.state[k], v.clone());
            deeds.push(Deed::State { field: k, new: v, old });
        }
        Ok(())
    }
    pub fn field(&self, ent: u32, name: &str) -> Option<usize> {
        let l = self.live.get(&ent)?;
        let own = self.rules.sorts[l.sort].own;
        self.rules.plans[l.sort].fields[own..].iter().position(|f| f.name == name)
    }
    /// Eigenes Feld einer Sorte: seine Stelle und der Wert, mit dem es beginnt
    pub fn start(&self, sort: usize, name: &str) -> Option<(usize, Value)> {
        let own = &self.rules.plans[sort].fields[self.rules.sorts[sort].own..];
        let k = own.iter().position(|f| f.name == name)?;
        Some((k, blank(&own[k..=k], &self.shelf.texts).pop()?))
    }
    pub fn field_name(&self, ent: u32, k: usize) -> &str {
        self.live.get(&ent).map_or("", |l| &self.rules.plans[l.sort].fields[self.rules.sorts[l.sort].own + k].name)
    }
}
/// Werte, mit denen alles beginnt
fn blank(fields: &[skald_net::share::Field], texts: &Texts) -> Vec<Value> {
    let one = |f: &skald_net::share::Field| {
        let mut c = vec![0; f.kind.cells()];
        f.kind.blank(&mut c);
        f.kind.unpack(&c, texts)
    };
    fields.iter().map(one).collect()
}
/// So, wie er auf der anderen Seite ankommt
pub fn round(k: &skald_net::share::Kind, v: &Value) -> Result<Value, String> {
    let (mut c, mut texts) = (vec![0; k.cells()], Texts::default());
    k.pack(v, &mut texts, &mut c)?;
    Ok(k.unpack(&c, &texts))
}
const LARGEST: f64 = 1e9;

fn plain_all(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::String(s) => plain(s),
        serde_json::Value::Number(n) => n.as_f64().is_some_and(|n| n.abs() <= LARGEST),
        serde_json::Value::Array(a) => a.iter().all(plain_all),
        serde_json::Value::Object(o) => o.values().all(plain_all),
        _ => true,
    }
}
/// Darf ein Server das nennen? Was zu einer Datei führt, bleibt im Ordner des Spiels. Namen, Marken und die Angaben der
/// Bauteile sind freier Text: `team:red` und `Press E …` sind erlaubt
fn allowed(d: &serde_json::Value) -> bool {
    let free = |k: &str| matches!(k, "name" | "tags" | "parts");
    d.as_object().is_some_and(|o| o.iter().all(|(k, v)| free(k) || plain_all(v)))
}
/// Beschreibung beim Mitspieler
pub fn led(t: &str) -> Option<EntityDesc> {
    // Der Server darf nur nennen, was es hier im Spiel gibt
    if !allowed(&serde_json::from_str(t).ok()?) {
        return None;
    }
    let mut d: EntityDesc = serde_json::from_str(t).ok()?;
    d.scale = match d.scale {
        Scale::One(s) if s.is_finite() => Scale::One(s),
        Scale::Each(s) => Scale::Each(s),
        Scale::Flat(s) => Scale::Flat(s),
        Scale::One(_) => Scale::One(1.0),
    };
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_server_names_only_files_of_the_game_but_may_write_any_text() {
        let sent = |d: &EntityDesc| led(&serde_json::to_string(d).unwrap());
        let sign = serde_json::json!({ "sign": { "text": "Press E: open ..." } });
        let d = EntityDesc {
            name: "Door: north".into(),
            tags: vec!["team:red".into()],
            parts: sign.as_object().unwrap().clone(),
            ..Default::default()
        };
        assert_eq!(sent(&d).unwrap().name, d.name);
        for bad in ["../x", "C:/x", "\\\\host\\x", "/x"] {
            assert!(sent(&EntityDesc { character: Some(bad.into()), ..Default::default() }).is_none(), "{bad}");
        }
        assert!(led("null").is_none() && led("[]").is_none());
        for (size, fits) in [("0.5", true), ("[1, 2, 3]", true), ("1e39", false), ("[1, -1e12, 1]", false)] {
            assert_eq!(led(&format!("{{\"scale\": {size}}}")).is_some(), fits, "{size}");
        }
    }
}
