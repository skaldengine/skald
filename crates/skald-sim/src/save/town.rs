//! Was von einer Stadt nicht in Spalten steht, und wie sie nach dem Laden weiterlebt.
use crate::{
    Clock,
    ground::Ground,
    roads::{Roads, Round, Traffic},
    rule::Stage,
    table::{Id, X, Z},
    town::{Books, Town, col, undo::Log},
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct TownHead {
    goods: Vec<String>,
    /// Arten der Straßen in der Reihenfolge, nach der `roads` sie zählt
    #[serde(default)]
    road_names: Vec<String>,
    /// Ohne ihre Punkte, die stehen am Ende in zwei Spalten. Bis Format 2 waren sie hier
    roads: Roads,
    /// Punkte je Straße
    #[serde(default)]
    pub points: Vec<u32>,
    traffic: Traffic,
    books: Books,
    /// Wo die Wege Staus schon kennen, und die offenen Stellen der letzten Zählung
    #[serde(default)]
    round: Round,
    #[serde(default)]
    vacant: Vec<u32>,
    zones: Vec<(u8, u32)>,
    zone_names: Vec<String>,
    /// Was sich zurücknehmen lässt, und die Arten der Häuser, von denen dort nur Nummern stehen
    #[serde(default)]
    undo: Log,
    #[serde(default)]
    works: Vec<String>,
}
impl TownHead {
    /// Der Kopf und die Punkte aller Straßen, x und z
    pub fn of(t: &Town) -> (Self, [Vec<f32>; 2]) {
        let mut roads = t.roads.clone();
        let (mut points, mut at) = (vec![], [vec![], vec![]]);
        for g in &mut roads.segs {
            let p = std::mem::take(&mut g.curve.pts);
            points.push(p.len() as u32);
            p.iter().for_each(|p| (0..2).for_each(|k| at[k].push(p[k])));
        }
        let head = Self {
            goods: t.list.goods.clone(),
            road_names: roads.names.clone(),
            roads,
            points,
            traffic: t.traffic.clone(),
            books: t.books.clone(),
            round: t.routes.round(),
            vacant: t.vacant().to_vec(),
            zones: runs(&t.zones),
            zone_names: t.list.zones.iter().map(|z| z.0.clone()).collect(),
            undo: t.undo.clone(),
            works: t.list.works.iter().map(|w| w.name.clone()).collect(),
        };
        (head, at)
    }
    /// Die Punkte wieder an ihre Straßen
    pub fn lay(&mut self, x: &[u32], z: &[u32]) -> Result<()> {
        let mut at = 0;
        for (g, n) in self.roads.segs.iter_mut().zip(&self.points) {
            let n = *n as usize;
            let part = at..at + n;
            let (Some(x), Some(z)) = (x.get(part.clone()), z.get(part)) else { break };
            g.curve.pts = x.iter().zip(z).map(|(x, z)| [f32::from_bits(*x), f32::from_bits(*z)]).collect();
            at += n;
        }
        ensure!(self.roads.segs.iter().all(|g| !g.live || g.curve.pts.len() > 1), "the saved streets are damaged");
        Ok(())
    }
    /// `was`: der Boden von damals. Was es nicht mehr gibt, kommt nach `lost`
    pub fn enter(mut self, t: &mut Town, s: &mut Stage, clock: &Clock, was: Option<Ground>, lost: &mut Vec<String>) {
        let served = s.tables[col::HOUSES].f(col::SERVED).to_vec();
        for g in self.goods.iter().filter(|g| t.list.good(g).is_none()) {
            lost.push(format!("everything of '{g}': there is no [goods.{g}] any more"));
        }
        t.books = self.books.sorted(&self.goods, &t.list);
        // Länge der Karren und Dauer eines Schrittes stehen in der Beschreibung von heute
        let now = (t.traffic.length, t.traffic.tick);
        t.traffic = self.traffic;
        t.traffic.fit(&self.roads);
        (t.traffic.length, t.traffic.tick) = now;
        let zone = |n: &String| t.list.zones.iter().position(|z| z.0 == *n).map_or(0, |z| z as u8 + 1);
        let zones: Vec<u8> = std::iter::once(0).chain(self.zone_names.iter().map(zone)).collect();
        for n in self.zone_names.iter().filter(|n| zone(n) == 0) {
            lost.push(format!("all zones '{n}': there is no [zone.{n}] any more"));
        }
        let mut old = unruns(&self.zones);
        if was.is_none() && old.len() != s.ground.cells() {
            // Ein alter Stand sagt nicht, wo seine Zellen lagen
            old.clear();
        }
        let old = |c: usize| old.get(c).and_then(|z| zones.get(*z as usize)).copied().unwrap_or(0);
        let g = s.ground;
        t.zones = (0..g.cells()).map(|c| was.map_or(Some(c), |w| w.under(&g, c)).map_or(0, old)).collect();
        let same = was.is_none_or(|w| w == g);
        let known = self.undo.sorted(&self.works, &self.road_names, &zones, same, t);
        t.undo = if known { self.undo } else { Log::default() };
        if !self.roads.segs.is_empty() && t.roads.kinds.is_empty() {
            lost.push("all streets: there is no [road.…] any more".into());
            t.without_roads(s, clock.tick);
            self.roads = Roads::default();
            t.traffic = Traffic::new(now.0, now.1);
            t.undo = Log::default();
        }
        (self.roads.kinds, self.roads.names) = (std::mem::take(&mut t.roads.kinds), std::mem::take(&mut t.roads.names));
        for n in self.roads.rename(&self.road_names) {
            lost.push(format!("the look of the streets '{n}': there is no [road.{n}] any more"));
        }
        t.roads = self.roads;
        t.roads.sort_in(&g);
        t.wake_up(s, clock, &self.goods);
        t.go_on_as_before(s, self.round, self.vacant, served);
    }
}
impl Town {
    /// Was nur jede Stunde gezählt wird, gilt weiter bis zur nächsten vollen: Sonst ginge es anders aus als ohne Laden
    fn go_on_as_before(&mut self, s: &mut Stage, round: Round, vacant: Vec<u32>, served: Vec<f32>) {
        self.routes.resume(&self.roads, round);
        self.set_vacant(s, vacant);
        s.tables[col::HOUSES].f_mut(col::SERVED).copy_from_slice(&served);
    }
    /// Nach dem Laden: Listen, Wecker und Wege aus den Spalten
    fn wake_up(&mut self, s: &mut Stage, clock: &Clock, goods: &[String]) {
        self.reset(s, clock);
        let new: Vec<u32> = goods.iter().map(|g| self.list.good(g).map_or(0, |g| g as u32 + 1)).collect();
        for g in s.tables[col::CARTS].u_mut(col::GOOD).iter_mut().filter(|g| **g > 0) {
            *g = new.get(*g as usize - 1).copied().unwrap_or(0);
        }
        // Rezepte und Bedürfnisse, die es nicht mehr gibt. Beides wird bald neu gewählt
        for h in s.tables[col::HOUSES].each().collect::<Vec<_>>() {
            let r = s.tables[col::HOUSES].u(col::RECIPE)[h] as usize;
            if r > 0 && !self.works(s, h).recipes.contains(&(r - 1)) {
                s.tables[col::HOUSES].u_mut(col::RECIPE)[h] = 0;
            }
        }
        let needs = self.list.needs.len() as u32;
        s.tables[col::PEOPLE].u_mut(col::WHY).iter_mut().filter(|w| **w > needs).for_each(|w| *w = 0);
        let lost = |s: &Stage, r: usize| s.tables[col::CARTS].u(col::GOOD)[r] == 0;
        for r in s.tables[col::CARTS].each().collect::<Vec<_>>() {
            let gone = s.tables[col::HOUSES].at(Id(s.tables[col::CARTS].u(col::OWNER)[r])).is_none();
            if gone || s.tables[col::CARTS].u(col::TASK)[r] != col::IDLE && lost(s, r) {
                self.call_off(s, r);
            }
        }
    }
    /// Wer unterwegs war, geht von dort quer hinüber
    fn without_roads(&mut self, s: &mut Stage, now: u32) {
        for t in [col::PEOPLE, col::CARTS] {
            let t = &mut s.tables[t];
            for r in t.each().collect::<Vec<_>>() {
                if ![0, col::DIRECT].contains(&t.u(col::EDGE)[r]) {
                    let (x, z) = (t.f(X)[r], t.f(Z)[r]);
                    (t.u_mut(col::EDGE)[r], t.u_mut(col::SINCE)[r]) = (col::DIRECT, now);
                    (t.f_mut(col::FROM)[r], t.f_mut(col::TO)[r]) = (x, z);
                }
            }
        }
        s.tables[col::HOUSES].u_mut(col::SEG).fill(0);
    }
}
fn runs(v: &[u8]) -> Vec<(u8, u32)> {
    v.chunk_by(|a, b| a == b).map(|c| (c[0], c.len() as u32)).collect()
}
fn unruns(v: &[(u8, u32)]) -> Vec<u8> {
    let most = Ground::MOST;
    v.iter().flat_map(|(b, k)| std::iter::repeat_n(*b, *k as usize)).take(most).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roads::Curve;
    #[test]
    fn points_find_their_street_again() {
        let mut roads = crate::roads::tests::grid(3);
        let was: Vec<Curve> = roads.segs.iter().map(|g| g.curve.clone()).collect();
        let (mut x, mut z, mut points) = (vec![], vec![], vec![]);
        for g in &mut roads.segs {
            points.push(g.curve.pts.len() as u32);
            g.curve.pts.drain(..).for_each(|p| (x.push(p[0].to_bits()), z.push(p[1].to_bits())).0);
        }
        let text = serde_json::json!({ "goods": [], "roads": roads, "points": points, "traffic": Traffic::default(),
            "books": Books::default(), "zones": [[0, 3], [2, 1]], "zone_names": [] });
        let mut h: TownHead = serde_json::from_value(text).unwrap();
        h.lay(&x, &z).unwrap();
        assert!(h.roads.segs.iter().map(|g| &g.curve).eq(&was));
        assert_eq!((unruns(&h.zones), runs(&[0, 0, 0, 2])), (vec![0, 0, 0, 2], h.zones.clone()));
        // Abgeschnitten
        assert!(h.lay(&x[..9], &z).is_ok());
        h.roads.segs.iter_mut().for_each(|g| g.curve.pts.clear());
        assert!(h.lay(&x[..9], &z).is_err());
    }
}
