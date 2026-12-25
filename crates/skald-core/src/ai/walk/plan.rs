//! Wege suchen: der Reihe nach und nur so viel je Bild, wie ein fester Vorrat erlaubt. Gezählt werden Vielecke, keine
//! Zeit, damit jeder Lauf gleich verläuft.
use super::{Goal, Mover, NEW, Phase, Walk};
use crate::{ai::Nav, world::World};
use glam::Vec3;
use skald_nav::{Danger, Field, Mesh, Path};
use std::collections::BTreeMap;

/// So viele Vielecke werden je Bild höchstens geöffnet
const BUDGET: usize = 3000;
/// Ab so vielen mit demselben Ziel lohnt sich eine Suche für alle
const MANY: usize = 5;
/// Nach so vielen Bildern sieht jeder nach, ob es inzwischen besser geht
const AGAIN: u32 = 300;
/// So oft wird ein Zwischenziel gesucht, das näher liegt, wenn man zum ersten nicht kommt
const SHORTER: u32 = 3;

fn since(asks: &mut Option<u32>, frame: u32) -> Option<u32> {
    if *asks == Some(NEW) {
        *asks = Some(frame);
    }
    *asks
}
impl Mover {
    /// Kacheln kamen oder gingen. Das geht nur den an, dessen Weg dort entlangführte oder noch nicht am Ziel endet
    fn outgrown(&mut self, mesh: &Mesh) -> bool {
        if self.grown == mesh.grown {
            return false;
        }
        self.grown = mesh.grown;
        let Some(p) = self.path.as_ref().filter(|p| p.whole) else { return true };
        p.legs[self.leg.min(p.legs.len())..].iter().any(|l| !mesh.has(l.poly))
    }
}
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
            let mesh = &nav.nets[m.net].mesh;
            let stale = m.outgrown(mesh) || m.version != mesh.version;
            let old = m.phase == Phase::Going && frame - m.planned > AGAIN + id % 60;
            if m.asks.is_none() && (moved || old || stale && m.phase != Phase::There) {
                m.asks = Some(frame);
            }
            queue.extend(since(&mut m.asks, frame).map(|since| (since, *id)));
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
        let mesh = &nav.nets[m.net].mesh;
        (m.version, m.grown, m.part) = (mesh.version, mesh.grown, false);
        let from = m.spot.filter(|s| mesh.valid(*s) && s.at.distance(e.pos) < 1.0);
        let from = from.or_else(|| nav.spot(m.net, e.pos));
        let mut to = nav.spot(m.net, goal);
        let mut plan = 0;
        if let Some(a) = from.filter(|a| nav.travels() && to.is_none_or(|b| !mesh.joined(*a, b))) {
            let f = nav.filter(&m.order.costs);
            if let Some(s) = nav.toward(w, m.net, (a, goal), &f, (&mut m.trek, 0)) {
                (to, m.part) = (Some(s), true);
            }
            // Eine Zelle des groben Plans ist schneller nachgesehen als ein Vieleck
            plan = m.trek.as_mut().map_or(0, |t| std::mem::take(&mut t.cost)) / 4;
        }
        let (Some(a), Some(b)) = (from, to) else {
            // Vielleicht liegt das Netz dort nur noch nicht
            (m.path, m.phase) = (None, if nav.grows() { Phase::Waiting } else { Phase::Blocked });
            return 1 + plan;
        };
        let fresh = |f: &Field| f.version == mesh.version && f.grown == mesh.grown;
        let shared = self.fields.get(&(m.net, b.poly)).filter(|f| fresh(&f.1) && m.order.costs.is_empty());
        if let Some((_, f)) = shared
            && f.distance(a).is_some()
        {
            let mut p = f.path(a);
            (p.end, p.whole) = (b.at, p.whole && !m.part);
            (m.path, m.leg) = (Some(p), 0);
            m.phase = Phase::Going;
            return 4 + plan;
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
        m.path = mesh.path(&mut scratch, a, b, &f);
        let mut cost = scratch.visited;
        // Dazwischen liegt vielleicht ein Fluss, zu tief für ihn: Über die nächste Brücke, und sei es Stück für Stück
        let whole = |p: &Option<Path>| p.as_ref().is_none_or(|p| p.whole);
        if nav.travels() && !whole(&m.path) {
            for k in u32::from(m.part)..=SHORTER {
                if cost > BUDGET {
                    break;
                }
                let Some(s) = nav.toward(w, m.net, (a, goal), &f, (&mut m.trek, k)) else { continue };
                let p = mesh.path(&mut scratch, a, s, &f);
                cost += scratch.visited;
                if whole(&p) {
                    (m.path, m.part) = (p, true);
                    break;
                }
            }
            plan += m.trek.as_mut().map_or(0, |t| std::mem::take(&mut t.cost)) / 4;
        }
        // Auch ein Zwischenziel kann unerreichbar sein. Wer schon so nah steht, wie es geht, bleibt dort
        let mut stuck = false;
        if let Some(p) = m.path.as_mut().filter(|_| m.part) {
            stuck = !p.whole && p.end.distance(a.at) < 1.0;
            p.whole = false;
        }
        nav.scratch = scratch;
        (m.leg, m.spot) = (0, Some(a));
        if m.phase != Phase::There || a.at.distance(b.at) > m.order.near + 0.4 {
            m.phase = match &m.path {
                Some(_) if !stuck => Phase::Going,
                Some(_) if nav.grows() => Phase::Waiting,
                _ => Phase::Blocked,
            };
        }
        cost.max(1) + plan
    }
    /// Viele wollen an denselben Ort: einmal für alle suchen
    fn crowd_fields(&mut self, nav: &mut Nav, w: &World, queue: &[(u32, u32)], frame: u32, left: &mut usize) {
        self.fields.retain(|_, f| frame - f.0 < 30);
        if queue.len() < MANY {
            return;
        }
        let one_way = nav.desc.link.iter().any(|l| !l.both);
        let mut count: BTreeMap<(usize, u32), (usize, skald_nav::Spot)> = BTreeMap::new();
        for (_, id) in queue {
            let m = &self.list[id];
            // Wo es Sprünge nur in eine Richtung gibt, stimmt der Rückweg nicht
            if one_way || !m.order.costs.is_empty() || nav.nets[m.net].desc.drop > 0.0 {
                continue;
            }
            let Some(s) = self.target(m, w).and_then(|p| nav.spot(m.net, p)) else { continue };
            count.entry((m.net, s.poly)).or_insert((0, s)).0 += 1;
        }
        for (k, (_, s)) in count.into_iter().filter(|c| c.1.0 >= MANY) {
            // Nach einem Umbau des Netzes gilt das alte Feld für niemanden mehr
            let mesh = &nav.nets[k.0].mesh;
            if self.fields.get(&k).is_some_and(|f| f.1.version == mesh.version && f.1.grown == mesh.grown) {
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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_asks_again_in_every_frame_does_not_push_ahead() {
        const ROOM: usize = 2;
        let mut asks: BTreeMap<u32, Option<u32>> = (1..=9).map(|id| (id, Some(NEW))).collect();
        let mut served: BTreeMap<u32, u32> = BTreeMap::new();
        for frame in 1..=90 {
            (1..=3).for_each(|id| _ = asks.get_mut(&id).unwrap().get_or_insert(NEW));
            let mut queue: Vec<_> = asks.iter_mut().filter_map(|(id, a)| Some((since(a, frame)?, *id))).collect();
            queue.sort_unstable();
            for (_, id) in queue.into_iter().take(ROOM) {
                asks.insert(id, None);
                *served.entry(id).or_default() += 1;
            }
        }
        assert!((4..=9).all(|id| served.get(&id) == Some(&1)), "somebody waits forever: {served:?}");
        assert!((1..=3).all(|id| served[&id] > 40), "those who ask often get less than their share: {served:?}");
    }
}
