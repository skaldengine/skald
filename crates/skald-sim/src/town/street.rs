//! Straßen der Stadt: Wer an einer geteilten oder abgerissenen wohnt oder unterwegs ist, findet sich danach zurecht.
use super::*;
use crate::{
    ground::{STEEP, WATER},
    roads::{Curve, Split, Spot},
    rule::CELLS,
};

/// Antwort auf die Frage nach einer Straße
#[derive(Clone, Debug, Default)]
pub struct Way {
    pub why: String,
    pub curve: Curve,
    pub money: f32,
}
/// Wer wohin unterwegs ist und von wo es weitergeht
type Travelers = Vec<(usize, u32, Spot, Vec2)>;

impl Town {
    /// Geht hier eine Straße entlang?
    pub fn way(&self, s: &Stage, kind: usize, points: &[Vec2]) -> Way {
        let curve = self.roads.snapped(&Curve::through(points));
        let desc = &self.roads.kinds[kind];
        let mut w = Way { money: (curve.len() * desc.cost).round(), curve, why: String::new() };
        let (c, limit) = (&s.tables[CELLS], self.desc.ground().slope);
        if w.curve.len() < 4.0 {
            w.why = "too short".into();
        }
        for p in w.curve.pts.iter().map(|p| Vec2::from(*p)) {
            let i = s.ground.at(p.x, p.y);
            if !s.ground.inside(p) {
                w.why = "outside the area".into();
            } else if c.f(WATER)[i] > 0.0 && !desc.bridge {
                w.why = "under water".into();
            } else if c.f(STEEP)[i] > limit * 1.3 {
                w.why = "too steep".into();
            }
            let hit = |h: usize| self.plan_of(s, h).dist(p) < desc.width * 0.5;
            let mut near = None;
            self.all.spots.each(p, 24.0, |h, _, _| {
                if near.is_none() && s.tables[HOUSES].is_live(h as usize) && hit(h as usize) {
                    near = Some(h as usize);
                }
            });
            if let Some(h) = near {
                w.why = format!("a {} is in the way", self.works(s, h).name);
            }
            if !w.why.is_empty() {
                return w;
            }
        }
        if self.books.money < w.money as f64 {
            w.why = format!("costs {:.0}, the town has {:.0}", w.money, self.books.money);
        }
        w
    }
    /// Ohne zu fragen und zu bezahlen
    pub(crate) fn pave(&mut self, s: &mut Stage, kind: usize, curve: &Curve) -> Result<Vec<u32>> {
        let on = self.stop_all(s);
        let done = self.roads.add(kind as u32, curve);
        let splits = done.as_ref().map(|d| d.1.clone()).unwrap_or_default();
        self.after(s, on, &splits);
        done.map(|d| d.0)
    }
    /// Mehrere auf einmal: So hält nur einmal alles an. Sagt zu jeder, ob es ging
    pub(super) fn pave_all(&mut self, s: &mut Stage, all: &[(usize, &Curve)]) -> Vec<bool> {
        if all.is_empty() {
            return vec![];
        }
        let on = self.stop_all(s);
        let mut splits = vec![];
        let mut one = |k: usize, c: &Curve| match self.roads.add(k as u32, c) {
            Ok((_, new)) => {
                splits.extend(new);
                true
            }
            Err(_) => false,
        };
        let done = all.iter().map(|(k, c)| one(*k, c)).collect();
        self.after(s, on, &splits);
        done
    }
    /// Der Bau einer Straße. Weniger als nichts: Das Geld kommt zurück
    pub(super) fn pay_road(&mut self, money: f32) {
        self.books.town("building", -money as f64);
        self.books.flow("built", -money);
    }
    pub fn tear_up(&mut self, s: &mut Stage, segs: &[u32]) {
        let on = self.stop_all(s);
        segs.iter().for_each(|g| self.roads.remove(*g));
        self.after(s, on, &[]);
    }
    /// Alle, die auf Straßen sind, mit ihrer Stelle. Karren in der Reihenfolge, in der sie fahren
    fn stop_all(&mut self, s: &Stage) -> Travelers {
        let mut out = vec![];
        let mut one = |t: usize, r: u32| {
            if let Some(p) = self.underway(s, t, r as usize) {
                out.push((t, r, p, self.roads.segs[p.seg as usize].curve.at(p.s)));
            }
        };
        s.tables[PEOPLE].each().for_each(|r| one(PEOPLE, r as u32));
        self.traffic.lanes.iter().flatten().for_each(|r| one(CARTS, *r));
        self.traffic.clear();
        out
    }
    fn after(&mut self, s: &mut Stage, on: Travelers, splits: &[Split]) {
        let shift = |mut p: Spot| {
            for d in splits {
                if p.seg == d.seg && p.s > d.at {
                    p = Spot { seg: d.new, s: p.s - d.at };
                }
            }
            p
        };
        for h in s.tables[HOUSES].each().collect::<Vec<_>>() {
            let old = self.spot(s, h).map(shift).filter(|p| self.roads.segs[p.seg as usize].live);
            let new = old.or_else(|| {
                let deep = self.works(s, h).desc.size[1];
                self.roads.nearest(self.at(s, HOUSES, h), deep * 0.5 + 9.0).map(|h| h.spot)
            });
            let t = &mut s.tables[HOUSES];
            (t.u_mut(SEG)[h], t.f_mut(AT)[h]) = new.map_or((0, 0.0), |p| (p.seg + 1, p.s));
        }
        self.stale = true;
        self.fresh(s);
        for (t, r, p, at) in on {
            let p = shift(p);
            let p = if self.roads.segs[p.seg as usize].live {
                Some(p)
            } else {
                self.roads.nearest(at, 60.0).map(|h| h.spot)
            };
            let to = self.house(s, t, r as usize, PLACE);
            match (p, to) {
                (Some(p), Some(to)) => self.take_road(s, t, r as usize, p, to),
                (None, Some(to)) => self.cross(s, t, r as usize, at, to),
                // Das Ziel steht nicht mehr
                (_, None) => {
                    s.tables[t].u_mut(EDGE)[r as usize] = DIRECT;
                    self.ring(s, t, r as usize, self.now.tick + 1);
                }
            }
        }
    }
}
