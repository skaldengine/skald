//! Ein kopiertes Stück Stadt einfügen. Vorher lässt sich fragen, was davon passt und was es kostet: Beides rechnet
//! dieselbe Funktion, darum stimmt die Vorschau.
use super::{place::FRONT, street::Way, undo::Step, *};
use crate::{deed::named, roads::Curve};
use anyhow::{bail, ensure};
use std::collections::BTreeMap;

/// Näher als das an einer vorhandenen Straße: Sie liegt schon da, Meter
const SAME: f32 = 2.0;
/// Weiter ist kein Haus von seiner Straße weg, Meter hinter der Hauswand
const REACH: f32 = 40.0;

/// Was geschähe, wenn man es hier einfügt
#[derive(Clone, Debug, Default)]
pub struct Trial {
    /// Leer = es geht. Was im Weg steht, bleibt weg und steht bei den einzelnen
    pub why: String,
    /// Kosten von allem, was passt
    pub money: f32,
    pub goods: Vec<(usize, f32)>,
    /// Geld am Tag
    pub upkeep: f32,
    pub roads: Vec<(usize, Way)>,
    pub zones: Vec<(usize, Vec<Vec2>)>,
    pub houses: Vec<Fit>,
}
impl Trial {
    pub fn ok(&self) -> bool {
        self.why.is_empty()
    }
    /// So viele Straßen und Häuser passen, und so viele sind es
    pub fn fits(&self) -> (usize, usize) {
        (self.reasons().filter(|w| w.is_empty()).count(), self.reasons().count())
    }
    fn reasons(&self) -> impl Iterator<Item = &String> {
        self.roads.iter().map(|r| &r.1.why).chain(self.houses.iter().map(|h| &h.why))
    }
}
/// Eine Straße, die mit eingefügt wird
struct New<'a> {
    curve: &'a Curve,
    half: f32,
    lo: Vec2,
    hi: Vec2,
}
impl New<'_> {
    fn close(&self, p: Vec2, r: f32) -> bool {
        p.cmpge(self.lo - r).all() && p.cmple(self.hi + r).all()
    }
}
impl Town {
    pub fn try_paste(&self, s: &Stage, p: &Piece, at: Vec2, yaw: f32) -> Result<Trial> {
        ensure!(at.is_finite() && yaw.is_finite(), "this is no place: something was divided by zero");
        p.check()?;
        let p = p.turned(at, yaw);
        let line = |all: &[[f32; 2]]| all.iter().map(|p| Vec2::from(*p)).collect::<Vec<Vec2>>();
        let mut t = Trial::default();
        for r in &p.roads {
            let k = named(self.roads.names.iter(), "road", &r.kind)?;
            let mut w = self.way(s, k, &line(&r.points));
            if w.why.starts_with("costs") {
                // Geld zählt unten für alles zusammen
                w.why.clear();
            }
            let there = |p: &[f32; 2]| self.roads.nearest((*p).into(), SAME).is_some();
            if w.why.is_empty() && w.curve.pts.iter().all(there) {
                w.why = "there is a street already".into();
            }
            t.roads.push((k, w));
        }
        for z in &p.zones {
            t.zones.push((named(self.list.zones.iter().map(|z| &z.0), "zone", &z.kind)?, line(&z.area)));
        }
        t.houses = self.try_houses(s, &p, &t.roads)?;
        self.add_up(s, &mut t);
        Ok(t)
    }
    fn try_houses(&self, s: &Stage, p: &Piece, roads: &[(usize, Way)]) -> Result<Vec<Fit>> {
        let mut new: Vec<New> = vec![];
        for (k, w) in roads.iter().filter(|r| r.1.why.is_empty()) {
            let (lo, hi) = w.curve.bounds();
            new.push(New { curve: &w.curve, half: self.roads.kinds[*k].width * 0.5, lo, hi });
        }
        let mut plans: Vec<Plan> = vec![];
        let mut out = vec![];
        for b in &p.buildings {
            let kind = named(self.list.works.iter().map(|w| &w.name), "building", &b.kind)?;
            let w = &self.list.works[kind];
            let (at, yaw, size) = (Vec2::from(b.pos), b.yaw.unwrap_or(0.0), w.size());
            let mut f = Fit { kind, at, yaw, money: w.desc.cost.money(), ..Fit::default() };
            let (own, reach, wide) = (Plan::new(at, size, yaw), size.y * 0.5 + REACH, size.length() * 0.5);
            let street = || {
                let near = |n: &New| n.close(at, reach) && n.curve.nearest(at).1 <= reach;
                w.desc.far || self.roads.nearest(at, reach).is_some() || new.iter().any(near)
            };
            let cut = |n: &New| {
                let far = n.half + FRONT * 0.5;
                n.close(at, wide + far) && n.curve.pts.iter().any(|q| own.dist((*q).into()) < far)
            };
            let hits = |p: &Plan| p.at.distance(at) < wide + p.half.length() && p.hits(&own);
            f.why = if !street() {
                format!("a {} needs a street", w.name)
            } else if let Some(why) = self.blocked(s, kind, &f) {
                why
            } else if new.iter().any(cut) {
                "a street is in the way".into()
            } else if plans.iter().any(hits) {
                "another building is in the way".into()
            } else {
                plans.push(own);
                String::new()
            };
            out.push(f);
        }
        Ok(out)
    }
    /// Was alles zusammen kostet, und ob die Stadt es hat
    fn add_up(&self, s: &Stage, t: &mut Trial) {
        t.money = t.roads.iter().filter(|r| r.1.why.is_empty()).map(|r| r.1.money).sum();
        let mut goods = BTreeMap::new();
        for f in t.houses.iter().filter(|f| f.ok()) {
            let w = &self.list.works[f.kind];
            t.money += f.money;
            t.upkeep += w.desc.upkeep;
            w.cost.iter().for_each(|(g, n)| *goods.entry(*g).or_insert(0.0) += *n);
        }
        t.goods = goods.into_iter().collect();
        if t.fits().0 == 0 && t.zones.is_empty() {
            let why = t.reasons().next().cloned();
            t.why = why.unwrap_or_else(|| "there is nothing in this copy".into());
        } else if t.money > 0.0 && (self.books.money as f32) < t.money {
            t.why = format!("costs {:.0}, the town has {:.0}", t.money, self.books.money);
        } else {
            t.why = t.goods.iter().find_map(|(g, n)| self.too_few(s, *g, *n)).unwrap_or_default();
        }
    }
    /// Alles einfügen, was passt, als ein einziger Schritt zum Zurücknehmen. Gibt zurück, wie vieles es war
    pub fn paste(&mut self, s: &mut Stage, p: &Piece, at: Vec2, yaw: f32) -> Result<usize> {
        self.fresh(s);
        let t = self.try_paste(s, p, at, yaw)?;
        ensure!(t.ok(), "{}", t.why);
        let mut n = 0;
        self.undo.begin();
        let ways: Vec<(usize, Way)> = t.roads.into_iter().filter(|r| r.1.why.is_empty()).collect();
        let done = self.pave_all(s, &ways.iter().map(|(k, w)| (*k, &w.curve)).collect::<Vec<_>>());
        for (kind, w) in ways.into_iter().zip(done).filter_map(|(w, done)| done.then_some(w)) {
            self.pay_road(w.money);
            self.undo.add(Step::Road { kind, curve: w.curve, built: true });
            n += 1;
        }
        for (k, area) in &t.zones {
            n += (self.mark(s, Some(*k), area) > 0) as usize;
        }
        for mut f in t.houses.into_iter().filter(Fit::ok) {
            let reach = self.list.works[f.kind].size().y * 0.5 + REACH;
            f.spot = self.roads.nearest(f.at, reach).map(|h| h.spot);
            // Die Tabelle ist voll
            let Some(h) = self.put_up(s, &f) else { break };
            self.bill(s, f.kind, 1.0);
            let id = s.tables[HOUSES].id(h);
            self.undo.add(Step::House { kind: f.kind, at: f.at, yaw: f.yaw, id, built: true });
            self.tell(s, "built", HOUSES, h);
            n += 1;
        }
        self.undo.close();
        self.fresh(s);
        if n == 0 {
            bail!("all of this is here already");
        }
        Ok(n)
    }
}
