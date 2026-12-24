//! Straßen und Höfe auf den Boden malen: ein Gitter mit dem Abstand zum nächsten Rand. Wer baut oder abreißt, ändert
//! nur die Umgebung davon. Für eine Fabrik siehe `factory/soil.rs`.
use super::factory::Veins;
use glam::Vec2;
use skald_render::{Plan, Strip};
use skald_sim::{Sim, table::X, table::Z, town::col::HOUSES};
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

/// Größere Gitter bekommen gröbere Punkte
const MOST: f32 = 4.2e6;
/// So weit über den Rand hinaus stehen Abstände im Gitter
pub(super) const OVER: f32 = 2.5;

pub(super) type Rect = (Vec2, Vec2);
/// Was gemalt ist: woran man es wiedererkennt und wo es liegt
pub(super) type Done = (u64, Rect);

pub(super) struct Paint {
    pub plan: Plan,
    /// Straßen und Höfe nach Nummer
    roads: HashMap<u32, Done>,
    pub(super) yards: HashMap<u32, Done>,
    pub(super) seen: Option<(u32, u32)>,
    /// Schichten einer Fabrik, die man auf dem Boden sieht
    pub(super) veins: Veins,
    /// Hofmaterial je Hausart plus eins, 0 = keiner, und wie weit der Hof über das Haus hinausreicht
    of_kind: Vec<(u32, f32)>,
    /// So viele Streifen gehören Höfen, danach kommen die Straßen
    first: u32,
}
impl Paint {
    pub fn new(s: &Sim) -> Option<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        if s.town.is_none() && s.factory.is_none() {
            return None;
        }
        let g = s.stage.ground;
        let size = Vec2::new(g.w as f32, g.h as f32) * g.cell;
        let per_m = if size.x * size.y > MOST { (MOST / (size.x * size.y)).sqrt().max(0.25) } else { 1.0 };
        let (w, h) = ((size.x * per_m).ceil() as u32 + 1, (size.y * per_m).ceil() as u32 + 1);
        let looks = s.desc.materials();
        let find = |n: &String| looks.iter().position(|l| l == n).map(|k| k as u32);
        let mut strips = vec![Strip { look: None, half_width: 0.0, rut: 0.0, color: 0 }];
        // Für jedes Material ein Hof
        strips.extend((0..looks.len() as u32).map(|k| Strip { look: Some(k), half_width: 0.0, rut: 0.0, color: 0 }));
        let works = s.town.iter().flat_map(|t| &t.list.works);
        Some(Self {
            of_kind: works.map(|w| (find(&w.desc.yard).map_or(0, |k| k + 1), w.desc.yard_width)).collect(),
            veins: Veins::new(s, &looks),
            first: strips.len() as u32,
            plan: Plan {
                id: NEXT.fetch_add(1, Ordering::Relaxed),
                from: g.from,
                per_m,
                w,
                h,
                grid: Arc::new(vec![Plan::point(99.0, 0); (w * h) as usize]),
                strips,
                looks,
                ..Default::default()
            },
            roads: HashMap::new(),
            yards: HashMap::new(),
            seen: None,
        })
    }
    /// Nachziehen, was sich geändert hat. Zurück kommen die neu gemalten Rechtecke
    pub fn fit(&mut self, s: &Sim) -> Vec<Rect> {
        let Some(t) = &s.town else { return self.fit_plant(s) };
        if self.seen == Some((t.roads.version, t.changed)) {
            return vec![];
        }
        self.seen = Some((t.roads.version, t.changed));
        let pad = Vec2::splat(OVER + 1.0 / self.plan.per_m);
        let roads: HashMap<u32, Done> = t
            .roads
            .live()
            .map(|(k, g)| {
                let (a, b) = g.curve.bounds();
                let p = g.curve.pts[0];
                let mark =
                    (p[0].to_bits() as u64) << 32 ^ p[1].to_bits() as u64 ^ (g.curve.len().to_bits() as u64) << 7;
                let wide = Vec2::splat(t.roads.desc(k).width * 0.5) + pad;
                (k, (mark ^ g.kind as u64, (a - wide, b + wide)))
            })
            .collect();
        let h = &s.stage.tables[HOUSES];
        let yard = |r: usize| self.of_kind[h.u(skald_sim::town::col::KIND)[r] as usize];
        let yards: HashMap<u32, Done> = h
            .each()
            .map(|r| {
                let half = Vec2::splat(t.works(&s.stage, r).size().length() * 0.5 + yard(r).1) + pad;
                let at = Vec2::new(h.f(X)[r], h.f(Z)[r]);
                (r as u32, (h.id(r).0 as u64, (at - half, at + half)))
            })
            .collect();
        let mut open = changes(&self.roads, &roads);
        open.extend(changes(&self.yards, &yards));
        let all = open.len() > 200;
        if all {
            open = vec![(
                self.plan.from,
                self.plan.from + Vec2::new(self.plan.w as f32, self.plan.h as f32) / self.plan.per_m,
            )];
        }
        let (grid, w) = (Arc::make_mut(&mut self.plan.grid), self.plan.w);
        let mut c = Canvas { grid, from: self.plan.from, per_m: self.plan.per_m, w, h: self.plan.h };
        let (mut lo, mut hi) = (u32::MAX, 0);
        for area in &open {
            let Some((a, b)) = c.points(*area) else { continue };
            (lo, hi) = (lo.min(a[1]), hi.max(b[1]));
            c.each(*area, |_, v| *v = Plan::point(99.0, 0));
            for (r, y) in yards.iter().filter(|y| meets(y.1.1, *area)) {
                let (k, wide) = yard(*r as usize);
                // Ohne Hof bleibt der Boden, wie er ist, aber wachsen darf dort nichts
                let (p, wide) = (t.plan_of(&s.stage, *r as usize), if k > 0 { wide } else { 0.0 });
                c.stamp(cut(y.1, *area), k, |q| p.edge(q) - wide);
            }
            for (k, _) in roads.iter().filter(|r| meets(r.1.1, *area)) {
                let g = &t.roads.segs[*k as usize];
                let half = t.roads.desc(*k).width * 0.5;
                for e in g.curve.pts.windows(2) {
                    let (a, b) = (Vec2::from(e[0]), Vec2::from(e[1]));
                    let wide = Vec2::splat(half) + pad;
                    let part = cut((a.min(b) - wide, a.max(b) + wide), *area);
                    let d = b - a;
                    let long = d.length_squared().max(1e-6);
                    c.stamp(part, self.first + k, |q| {
                        (q - a - d * ((q - a).dot(d) / long).clamp(0.0, 1.0)).length() - half
                    });
                }
            }
        }
        if lo <= hi {
            self.plan.changed(lo, hi);
            self.plan.open(&open);
        }
        self.plan.strips.truncate(self.first as usize);
        let none = Strip { look: None, half_width: 0.0, rut: 0.0, color: 0 };
        self.plan.strips.resize(self.first as usize + t.roads.segs.len(), none);
        for (k, g) in t.roads.live() {
            let d = &t.roads.kinds[g.kind as usize];
            let look = self.plan.looks.iter().position(|l| *l == d.look).map(|k| k as u32);
            self.plan.strips[(self.first + k) as usize] =
                Strip { look, half_width: d.width * 0.5, rut: d.rut, color: 0 };
        }
        (self.roads, self.yards) = (roads, yards);
        open
    }
    /// Streifen einer Straße, um ihre Farbe zu ändern
    pub fn road(&mut self, seg: u32) -> Option<&mut Strip> {
        self.plan.strips.get_mut((self.first + seg) as usize)
    }
    /// Abstand zum nächsten Rand, wie ihn der Shader sieht
    #[cfg(test)]
    pub fn at(&self, p: Vec2) -> f32 {
        let q = ((p - self.plan.from) * self.plan.per_m).round();
        if q.x < 0.0 || q.y < 0.0 || q.x >= self.plan.w as f32 || q.y >= self.plan.h as f32 {
            return 99.0;
        }
        Plan::distance(self.plan.grid[q.y as usize * self.plan.w as usize + q.x as usize])
    }
}
/// Rechtecke von allem, was neu oder weg ist
pub(super) fn changes(old: &HashMap<u32, Done>, new: &HashMap<u32, Done>) -> Vec<Rect> {
    let gone = old.iter().filter(|(k, d)| new.get(k).is_none_or(|n| n.0 != d.0));
    let come = new.iter().filter(|(k, d)| old.get(k).is_none_or(|o| o.0 != d.0));
    let mut v: Vec<Rect> = gone.chain(come).map(|(_, d)| d.1).collect();
    v.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));
    v
}
pub(super) fn meets(a: Rect, b: Rect) -> bool {
    a.0.cmple(b.1).all() && b.0.cmple(a.1).all()
}
pub(super) fn cut(a: Rect, b: Rect) -> Rect {
    (a.0.max(b.0), a.1.min(b.1))
}
pub(super) struct Canvas<'a> {
    pub grid: &'a mut Vec<u32>,
    pub from: Vec2,
    pub per_m: f32,
    pub w: u32,
    pub h: u32,
}
impl Canvas<'_> {
    /// Erster und letzter Punkt in diesem Rechteck
    pub fn points(&self, r: Rect) -> Option<([u32; 2], [u32; 2])> {
        let (a, b) = (((r.0 - self.from) * self.per_m).ceil(), ((r.1 - self.from) * self.per_m).floor());
        let last = Vec2::new(self.w as f32 - 1.0, self.h as f32 - 1.0);
        let (a, b) = (a.max(Vec2::ZERO), b.min(last));
        a.cmple(b).all().then_some(([a.x as u32, a.y as u32], [b.x as u32, b.y as u32]))
    }
    pub fn each(&mut self, r: Rect, mut f: impl FnMut(Vec2, &mut u32)) {
        let Some((a, b)) = self.points(r) else { return };
        for y in a[1]..=b[1] {
            let row = (y * self.w) as usize;
            for x in a[0]..=b[0] {
                f(self.from + Vec2::new(x as f32, y as f32) / self.per_m, &mut self.grid[row + x as usize]);
            }
        }
    }
    /// Wer dem Punkt am nächsten ist, dem gehört er
    fn stamp(&mut self, r: Rect, strip: u32, d: impl Fn(Vec2) -> f32) {
        self.each(r, |p, v| {
            let new = Plan::point(d(p), strip);
            if new & 4095 < *v & 4095 {
                *v = new;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_sim::{Flat, SimDesc};
    fn town() -> Sim {
        let text = r#"
            [ground]
            area = [-60, -60, 60, 60]
            [building.hut]
            homes = 1
            yard = "soil"
            [building.shed]
            homes = 1
            [road.lane]
            width = 6
            look = "gravel"
            rut = 0.8
            [start]
            money = 90000
            [[start.road]]
            kind = "lane"
            points = [[-50, 0], [50, 0]]
        "#;
        Sim::new(SimDesc::read(&[("a".into(), text.into())], &[]).unwrap(), &Flat, 1).unwrap()
    }
    #[test]
    fn building_paints_only_around_it() {
        let mut s = town();
        let mut p = Paint::new(&s).unwrap();
        assert!(!p.fit(&s).is_empty() && p.fit(&s).is_empty());
        assert!((p.at(Vec2::new(10.0, 0.0)) + 3.0).abs() < 0.02 && (p.at(Vec2::new(10.0, 4.0)) - 1.0).abs() < 0.02);
        let before = p.plan.grid.clone();
        let (t, stage) = (s.town.as_mut().unwrap(), &mut s.stage);
        t.fresh(stage);
        let id = t.build(stage, 0, Vec2::new(0.0, 9.0), 0.0).unwrap();
        let v = p.plan.version;
        assert_eq!(p.fit(&s).len(), 1);
        let (a, b) = p.plan.since(v).unwrap();
        assert!(b - a < 30, "{a} to {b}");
        let at = s.town.as_ref().unwrap().plan_of(&s.stage, id.row()).at;
        assert!(p.at(at) < -1.0);
        let (t, stage) = (s.town.as_mut().unwrap(), &mut s.stage);
        t.demolish(stage, id).unwrap();
        p.fit(&s);
        assert!(*before == *p.plan.grid, "gone without a trace");
        // Ein Haus ohne Hof: kein anderer Boden, aber auch kein Busch
        let (t, stage) = (s.town.as_mut().unwrap(), &mut s.stage);
        t.fresh(stage);
        let id = t.build(stage, 1, Vec2::new(0.0, 9.0), 0.0).unwrap();
        p.fit(&s);
        let at = s.town.as_ref().unwrap().plan_of(&s.stage, id.row()).at;
        assert!(!p.plan.free(at, 0.1) && p.plan.free(at + Vec2::Y * 20.0, 0.1));
    }
}
