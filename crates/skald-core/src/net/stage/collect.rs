//! Der Stand aller Dinge kommt ins Regal. Was stillsteht und nichts Neues hat, wird dabei nur kurz angesehen.
use super::{FINE, JUMP, Live, Name, Stage, zones};
use crate::{
    net::{
        cells::{Art, F, Tie, is_solid, same_since, value},
        rules::Whom,
    },
    scene::object::Place,
    world::{Entity, World},
};
use glam::Vec3;
use skald_net::share::Value;
use std::cell::OnceCell;

/// Alles, was sich an einem Ding ohne eigene Werte ändern kann. Figuren ruhen nie, auch nicht die aus Teilen
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    at: Place,
    tie: Tie,
    shine: (f32, f32, [f32; 4], Option<f32>),
    on: (bool, bool),
    whose: (Option<usize>, bool),
    /// Sein Bild in 2D
    art: Option<Art>,
}
impl Look {
    fn of(e: &Entity, l: &Live, tie: Tie, now: f64) -> Option<Self> {
        let bones = e.sprite.as_ref().is_some_and(|s| s.rig.is_some());
        (e.char.is_none() && !bones).then(|| Self {
            at: tie.place(e.world_place()),
            tie,
            shine: (e.dissolve, e.glow, e.tint, e.light.as_ref().map(|l| l.strength())),
            on: (e.visible, is_solid(e).unwrap_or(false)),
            whose: (l.owner, l.figure),
            art: e.sprite.as_ref().map(|s| Art::of(s, now)),
        })
    }
}
/// Wie es im letzten Stand war
#[derive(Clone, Default)]
pub struct Rest {
    look: Option<Look>,
    /// Schon zweimal gleich, also steht auch das Tempo null im Regal
    calm: bool,
    /// Ein eigener Wert ist neu
    pub new: bool,
}
impl Stage {
    /// Wert des Feldes `team` dieses Dings
    pub fn team(&self, ent: u32) -> Option<&Value> {
        let l = self.live.get(&ent)?;
        Some(&l.own[self.rules.sorts[l.sort].team? - self.rules.sorts[l.sort].own])
    }
    /// `figures`: Figur je Platz, bei Zuschauern die, der sie zusehen
    pub fn collect(&mut self, w: &World, figures: &[(usize, u32)]) {
        self.shelf.now = (self.secs * FINE).round() as u32 + 2;
        let dt = (self.secs - std::mem::replace(&mut self.taken, self.secs)).max(1e-3) as f32;
        let teams: Vec<(usize, Value)> =
            figures.iter().filter_map(|(k, e)| Some((*k, self.team(*e)?.clone()))).collect();
        // Wer zusieht, erfährt auch, was nur der Besitzer wissen darf
        let whose = |e: u32| self.live.get(&e).and_then(|l| l.owner);
        let sees: Vec<(usize, usize)> = figures.iter().filter_map(|(k, e)| Some((*k, whose(*e)?))).collect();
        let nets: &dyn Fn(u32) -> Option<u16> = &|id| self.live.get(&id).map(|l| l.net);
        let zones = OnceCell::new();
        let name = |id: u32| match nets(id) {
            _ if id < self.first => Some(Name::Scene(id)),
            Some(net) => Some(Name::Net(net)),
            None => zones.get_or_init(|| zones::names(w)).get(&id).copied().map(Name::Scene),
        };
        let (mut puts, mut carried) = (vec![], vec![]);
        for (ent, l) in &self.live {
            let (Some(e), Some(t)) = (w.get(*ent), self.shelf.get(l.net)) else { continue };
            let (plan, sort) = (&self.rules.plans[l.sort], &self.rules.sorts[l.sort]);
            let link = w.tree.link(*ent);
            let follows = link.parent.is_some() && w.hung(*ent).is_some();
            let tie = Tie::of((link, follows), self.homes.get(ent).copied(), name);
            let look = Look::of(e, l, tie, self.secs);
            let same = look.is_some() && look == l.rest.look;
            // Wer zu einer Gruppe gehört, kann sich ändern, ohne dass sich hier etwas tut
            if same && l.rest.calm && !l.rest.new && sort.whom == Whom::All {
                if e.pos != l.last {
                    self.shelf.place(l.net, e.pos, u64::MAX, l.owner);
                    carried.push((*ent, e.pos));
                }
                continue;
            }
            let way = e.pos - l.last;
            let leap = !tie.follows() && way.length() > (JUMP * dt).max(1.0);
            let vel = if leap { Vec3::ZERO } else { way / dt };
            let count = (l.leap + leap as u8) % 16;
            let mut c = t.now().to_vec();
            // Bewegungen: wo ihr Beginn und ihr Name stehen, und wie beide im letzten Stand waren
            let at = |f: F| sort.parts[f as usize].map(|k| plan.fields[k].at);
            let old = [(F::Since, F::Clip), (F::OverSince, F::Over)]
                .map(|(a, b)| at(a).zip(at(b)).map(|(a, b)| (a, b, c[a], c[b])));
            c[plan.fields[0].at] = l.owner.map_or(0, |k| k as i32 + 1);
            c[plan.fields[1].at] = l.figure as i32;
            puts.push((*ent, e.pos, count, Rest { look, calm: same, new: false }));
            for f in F::ALL {
                let Some(k) = sort.parts[f as usize] else { continue };
                if let Some(v) = value(f, e, &tie, (vel, count), self.secs, nets) {
                    // Ein Wert der Engine passt immer in sein Feld
                    let f = &plan.fields[k];
                    let _ = f.kind.pack(&v, &mut self.shelf.texts, &mut c[f.span()]);
                }
            }
            for (since, name, was, clip) in old.into_iter().flatten() {
                if clip == c[name] && same_since(was, c[since]) {
                    c[since] = was;
                }
            }
            for (f, v) in plan.fields[sort.own..].iter().zip(&l.own) {
                let _ = f.kind.pack(v, &mut self.shelf.texts, &mut c[f.span()]);
            }
            let mine = l.owner.map_or(0, |k| sees.iter().filter(|s| s.1 == k).fold(1 << k, |m, s| m | 1u64 << s.0));
            let who = match sort.whom {
                Whom::All => u64::MAX,
                Whom::Owner => mine,
                Whom::Team => {
                    let team = &l.own[sort.team.unwrap_or(sort.own) - sort.own];
                    teams.iter().filter(|t| t.1 == *team).fold(mine, |m, t| m | 1 << t.0)
                }
            };
            self.shelf.put(l.net, &c);
            self.shelf.place(l.net, e.pos, who, l.owner);
        }
        for (ent, pos) in carried {
            if let Some(l) = self.live.get_mut(&ent) {
                l.last = pos;
            }
        }
        for (ent, pos, count, rest) in puts {
            if let Some(l) = self.live.get_mut(&ent) {
                (l.last, l.leap, l.rest) = (pos, count, rest);
            }
        }
        let plan = self.rules.state();
        let mut c = plan.blank();
        for (f, v) in plan.fields[1..].iter().zip(&self.state) {
            let _ = f.kind.pack(v, &mut self.shelf.texts, &mut c[f.span()]);
        }
        self.shelf.put(self.state_id, &c);
        self.shelf.tidy();
    }
}
