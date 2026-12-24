//! Wege suchen: der Reihe nach und nur so viel je Bild, wie ein fester Vorrat erlaubt. Gezählt werden Vielecke, keine
//! Zeit, damit jeder Lauf gleich verläuft.
use super::{Goal, Mover, Phase, Walk};
use crate::{ai::Nav, world::World};
use glam::Vec3;
use skald_nav::Danger;
use std::collections::BTreeMap;

/// So viele Vielecke werden je Bild höchstens geöffnet
const BUDGET: usize = 3000;
/// Ab so vielen mit demselben Ziel lohnt sich eine Suche für alle
const MANY: usize = 5;
/// Nach so vielen Bildern sieht jeder nach, ob es inzwischen besser geht
const AGAIN: u32 = 300;

impl Walk {
    /// Ort, zu dem jemand gerade will
    pub(super) fn target(&self, m: &Mover, w: &World) -> Option<Vec3> {
        match m.order.goal {
            Goal::At(p) => Some(p),
            Goal::Entity(id) => w.get(id).map(|e| e.pos),
            Goal::Slot(id, off) => self.place(w, id, off),
        }
    }
    pub(super) fn plan(&mut self, nav: &mut Nav, w: &World, frame: u32) {
        let mut queue: Vec<(u32, u32)> = vec![];
        let goals: Vec<Option<Vec3>> = self.list.values().map(|m| self.target(m, w)).collect();
        for ((id, m), goal) in self.list.iter_mut().zip(&goals) {
            let Some(goal) = goal else {
                m.phase = Phase::Blocked;
                continue;
            };
            if m.phase == Phase::Hopping {
                continue;
            }
            let far = w.get(*id).map_or(0.0, |e| e.pos.distance(*goal));
            let moved = m.aim.distance(*goal) > (far * 0.12).max(0.35);
            let stale = m.version != nav.nets[m.net].mesh.version;
            let old = m.phase == Phase::Going && frame - m.planned > AGAIN + id % 60;
            if m.asks.is_none() && (moved || old || stale && m.phase != Phase::There) {
                m.asks = Some(frame);
            }
            queue.extend(m.asks.map(|since| (since, *id)));
        }
        queue.sort_unstable();
        let mut left = BUDGET;
        let mut done = 0;
        self.crowd_fields(nav, w, &queue, frame, &mut left);
        for (_, id) in &queue {
            if left == 0 {
                break;
            }
            let mut m = self.list.remove(id).unwrap();
            left = left.saturating_sub(self.route(&mut m, *id, nav, w, frame));
            self.list.insert(*id, m);
            done += 1;
        }
        self.load = (BUDGET - left, queue.len() - done);
    }
    /// Einen Weg suchen. Rückgabe: so viele Vielecke hat es gekostet
    fn route(&mut self, m: &mut Mover, id: u32, nav: &mut Nav, w: &World, frame: u32) -> usize {
        let (Some(e), Some(goal)) = (w.get(id), self.target(m, w)) else { return 0 };
        (m.asks, m.planned, m.aim) = (None, frame, goal);
        m.version = nav.nets[m.net].mesh.version;
        let from = m.spot.filter(|s| nav.nets[m.net].mesh.valid(*s) && s.at.distance(e.pos) < 1.0);
        let from = from.or_else(|| nav.spot(m.net, e.pos));
        let (Some(a), Some(b)) = (from, nav.spot(m.net, goal)) else {
            (m.path, m.phase) = (None, Phase::Blocked);
            return 1;
        };
        let shared = self.fields.get(&(m.net, b.poly)).filter(|f| f.1.version == m.version && m.order.costs.is_empty());
        if let Some((_, f)) = shared
            && f.distance(a).is_some()
        {
            let mut p = f.path(a);
            p.end = b.at;
            (m.path, m.leg) = (Some(p), 0);
            m.phase = Phase::Going;
            return 4;
        }
        let mut scratch = std::mem::take(&mut nav.scratch);
        let mut danger: Vec<Danger> = self.dangers.iter().map(|d| d.0).collect();
        if m.tries > 0 {
            // Hier ging es nicht weiter, vielleicht gibt es einen anderen Weg
            let ahead = m.corners.first().map_or(e.pos, |c| e.pos + (c.at - e.pos).clamp_length_max(1.2));
            danger.push(Danger { at: ahead, radius: 2.0, cost: 6.0 * m.tries as f32 });
        }
        let mut f = nav.filter(&m.order.costs);
        f.danger = &danger;
        m.path = nav.nets[m.net].mesh.path(&mut scratch, a, b, &f);
        let cost = scratch.visited;
        nav.scratch = scratch;
        (m.leg, m.spot) = (0, Some(a));
        if m.phase != Phase::There || a.at.distance(b.at) > m.order.near + 0.4 {
            m.phase = if m.path.is_some() { Phase::Going } else { Phase::Blocked };
        }
        cost.max(1)
    }
    /// Viele wollen an denselben Ort: einmal für alle suchen
    fn crowd_fields(&mut self, nav: &mut Nav, w: &World, queue: &[(u32, u32)], frame: u32, left: &mut usize) {
        self.fields.retain(|_, f| frame - f.0 < 30);
        if queue.len() < MANY {
            return;
        }
        let mut count: BTreeMap<(usize, u32), (usize, skald_nav::Spot)> = BTreeMap::new();
        for (_, id) in queue {
            let m = &self.list[id];
            // Wo es Sprünge nur in eine Richtung gibt, stimmt der Rückweg nicht
            if !m.order.costs.is_empty() || nav.nets[m.net].desc.drop > 0.0 {
                continue;
            }
            let Some(s) = self.target(m, w).and_then(|p| nav.spot(m.net, p)) else { continue };
            count.entry((m.net, s.poly)).or_insert((0, s)).0 += 1;
        }
        for (k, (_, s)) in count.into_iter().filter(|c| c.1.0 >= MANY) {
            // Nach einem Umbau des Netzes gilt das alte Feld für niemanden mehr
            if self.fields.get(&k).is_some_and(|f| f.1.version == nav.nets[k.0].mesh.version) {
                continue;
            }
            let mut scratch = std::mem::take(&mut nav.scratch);
            let f = nav.filter(&BTreeMap::new());
            let field = nav.nets[k.0].mesh.field(&mut scratch, s, &f, 120.0);
            *left = left.saturating_sub(scratch.visited);
            nav.scratch = scratch;
            self.fields.insert(k, (frame, field));
        }
    }
}
