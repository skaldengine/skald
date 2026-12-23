//! Die geteilten Dinge einer Welt: welche es sind, wem sie gehören und welche eigenen Werte sie tragen. Gilt mit und
//! ohne Verbindung, nur schickt ohne eine niemand etwas davon weg.
use super::{
    Deed,
    cells::{F, same_since, value},
    follow::plain,
    rules::{Rules, Whom},
};
use crate::{
    scene::{EntityDesc, Scale},
    world::World,
};
use glam::Vec3;
use skald_net::share::{Birth, Shelf, Texts, Value};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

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
    /// Im letzten Bild stand es dort, wo es vermutlich ist, weil der nächste Stand auf sich warten ließ
    pub guess: bool,
}
#[derive(Clone)]
pub struct Stage {
    pub rules: Arc<Rules>,
    /// Nach Nummer in der Welt
    pub live: BTreeMap<u32, Live>,
    pub nets: HashMap<u16, u32>,
    pub shelf: Shelf,
    pub state: Vec<Value>,
    state_id: u16,
    /// Beschreibungen erzeugter Dinge als JSON, jede nur einmal
    pub kinds: Vec<String>,
    known: HashMap<String, u32>,
    /// Dinge der Szene, die es nicht mehr gibt
    pub gone: Vec<u32>,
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
            shelf,
            state,
            state_id,
            kinds: vec![],
            known: HashMap::new(),
            gone: vec![],
            secs: 0.0,
            taken: 0.0,
        };
        w.births = lead.then(Vec::new);
        if lead {
            let fit = w.entities.iter().filter_map(|e| Some((e.id, s.rules.sort_of(e)?)));
            for (id, sort) in fit.collect::<Vec<_>>() {
                s.track(w, id, sort, Birth::Scene(id));
            }
        }
        s
    }
    fn track(&mut self, w: &World, ent: u32, sort: usize, birth: Birth) {
        let Some(net) = self.shelf.add(sort, birth) else { return };
        self.enter(ent, net, sort, birth, w.get(ent).map_or(Vec3::ZERO, |e| e.pos));
    }
    pub fn enter(&mut self, ent: u32, net: u16, sort: usize, birth: Birth, last: Vec3) {
        let own = blank(&self.rules.plans[sort].fields[self.rules.sorts[sort].own..], &self.shelf.texts);
        self.live.insert(ent, Live { sort, net, own, owner: None, figure: false, birth, leap: 0, last, guess: false });
        self.nets.insert(net, ent);
    }
    pub fn forget(&mut self, ent: u32) -> Option<Live> {
        let l = self.live.remove(&ent)?;
        self.nets.remove(&l.net);
        Some(l)
    }
    /// Neue Dinge aufnehmen, verschwundene streichen
    pub fn adopt(&mut self, w: &mut World) {
        for (id, d) in w.births.as_mut().map(std::mem::take).unwrap_or_default() {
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
                self.gone.extend(matches!(l.birth, Birth::Scene(_)).then_some(id));
            }
        }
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
        if !self.live.contains_key(&ent) && w.births.as_ref().is_some_and(|b| b.iter().any(|b| b.0 == ent)) {
            self.adopt(w);
        }
        self.live.get_mut(&ent)
    }
    /// Wert runden und merken. `Ok(true)`: Er ist neu
    pub fn put(&mut self, ent: u32, field: usize, v: &Value, deeds: &mut Vec<Deed>) -> Result<bool, String> {
        let Some(l) = self.live.get_mut(&ent) else { return Ok(false) };
        let f = &self.rules.plans[l.sort].fields[self.rules.sorts[l.sort].own + field];
        let v = round(&f.kind, v, &mut self.shelf.texts)?;
        let new = l.own[field] != v;
        if new {
            let old = std::mem::replace(&mut l.own[field], v.clone());
            deeds.push(Deed::Field { ent, field, new: v, old });
        }
        Ok(new)
    }
    pub fn put_state(&mut self, k: usize, v: &Value, deeds: &mut Vec<Deed>) -> Result<(), String> {
        let v = round(&self.rules.state().fields[k + 1].kind, v, &mut self.shelf.texts)?;
        if self.state[k] != v {
            let old = std::mem::replace(&mut self.state[k], v.clone());
            deeds.push(Deed::State { field: k, new: v, old });
        }
        Ok(())
    }
    /// Der Stand aller Dinge kommt ins Regal. `figures`: Figur je Platz
    pub fn collect(&mut self, w: &World, figures: &[(usize, u32)]) {
        self.shelf.now = (self.secs * FINE).round() as u32 + 2;
        let dt = (self.secs - std::mem::replace(&mut self.taken, self.secs)).max(1e-3) as f32;
        let team = |ent: u32| {
            let l = self.live.get(&ent)?;
            Some(&l.own[self.rules.sorts[l.sort].team? - self.rules.sorts[l.sort].own])
        };
        let teams: Vec<(usize, Value)> = figures.iter().filter_map(|(k, e)| Some((*k, team(*e)?.clone()))).collect();
        let nets: &dyn Fn(u32) -> Option<u16> = &|id| self.live.get(&id).map(|l| l.net);
        let mut puts = Vec::with_capacity(self.live.len());
        for (ent, l) in &self.live {
            let (Some(e), Some(t)) = (w.get(*ent), self.shelf.get(l.net)) else { continue };
            let (plan, sort) = (&self.rules.plans[l.sort], &self.rules.sorts[l.sort]);
            let way = e.pos - l.last;
            let leap = way.length() > (JUMP * dt).max(1.0);
            let vel = if leap { Vec3::ZERO } else { way / dt };
            let count = (l.leap + leap as u8) % 16;
            let mut c = t.now().to_vec();
            let old = sort.parts[F::Since as usize].map(|k| (plan.fields[k].at, c[plan.fields[k].at]));
            let mut clip = sort.parts[F::Clip as usize].map(|k| c[plan.fields[k].at]);
            c[plan.fields[0].at] = l.owner.map_or(0, |k| k as i32 + 1);
            c[plan.fields[1].at] = l.figure as i32;
            puts.push((*ent, l.net, e.pos, leap, count));
            for f in F::ALL {
                let Some(k) = sort.parts[f as usize] else { continue };
                if let Some(v) = value(f, e, vel, count, self.secs, nets) {
                    // Ein Wert der Engine passt immer in sein Feld
                    let f = &plan.fields[k];
                    let _ = f.kind.pack(&v, &mut self.shelf.texts, &mut c[f.span()]);
                }
            }
            if let (Some((at, was)), Some(k)) = (old, sort.parts[F::Clip as usize]) {
                clip = clip.filter(|n| *n == c[plan.fields[k].at]);
                if clip.is_some() && same_since(was, c[at]) {
                    c[at] = was;
                }
            }
            for (f, v) in plan.fields[sort.own..].iter().zip(&l.own) {
                let _ = f.kind.pack(v, &mut self.shelf.texts, &mut c[f.span()]);
            }
            let who = match sort.whom {
                Whom::All => u64::MAX,
                Whom::Owner => l.owner.map_or(0, |k| 1 << k),
                Whom::Team => {
                    let mine = &l.own[sort.team.unwrap_or(sort.own) - sort.own];
                    teams.iter().filter(|t| t.1 == *mine).fold(l.owner.map_or(0, |k| 1 << k), |m, t| m | 1 << t.0)
                }
            };
            let (net, owner, pos) = (l.net, l.owner, e.pos);
            self.shelf.put(net, &c);
            if let Some(t) = self.shelf.get_mut(net) {
                (t.pos, t.who, t.owner) = (pos, who, owner);
            }
        }
        for (ent, _, pos, _, count) in puts {
            if let Some(l) = self.live.get_mut(&ent) {
                (l.last, l.leap) = (pos, count);
            }
        }
        let plan = self.rules.state();
        let mut c = plan.blank();
        for (f, v) in plan.fields[1..].iter().zip(&self.state) {
            let _ = f.kind.pack(v, &mut self.shelf.texts, &mut c[f.span()]);
        }
        self.shelf.put(self.state_id, &c);
    }
    pub fn field(&self, ent: u32, name: &str) -> Option<usize> {
        let l = self.live.get(&ent)?;
        let own = self.rules.sorts[l.sort].own;
        self.rules.plans[l.sort].fields[own..].iter().position(|f| f.name == name)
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
pub fn round(k: &skald_net::share::Kind, v: &Value, texts: &mut Texts) -> Result<Value, String> {
    let mut c = vec![0; k.cells()];
    k.pack(v, texts, &mut c)?;
    Ok(k.unpack(&c, texts))
}
fn plain_all(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::String(s) => plain(s),
        serde_json::Value::Array(a) => a.iter().all(plain_all),
        serde_json::Value::Object(o) => o.values().all(plain_all),
        _ => true,
    }
}
/// Beschreibung beim Mitspieler: Lose Körper bewegt nur der Server
pub fn led(t: &str) -> Option<EntityDesc> {
    // Der Server darf nur nennen, was es hier im Spiel gibt
    if !plain_all(&serde_json::from_str(t).ok()?) {
        return None;
    }
    let mut d: EntityDesc = serde_json::from_str(t).ok()?;
    d.mass = 0.0;
    d.scale = match d.scale {
        Scale::One(s) if s.is_finite() => Scale::One(s),
        Scale::Each(s) => Scale::Each(s),
        Scale::Flat(s) => Scale::Flat(s),
        Scale::One(_) => Scale::One(1.0),
    };
    Some(d)
}
