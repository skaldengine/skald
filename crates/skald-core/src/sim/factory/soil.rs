//! Der Boden einer Fabrik: Erz liegt offen da, bis es abgebaut ist, und wo etwas steht, wächst nichts.
use crate::sim::paint::{Canvas, OVER, Paint, Rect, changes, cut, meets};
use glam::Vec2;
use skald_render::Plan;
use skald_sim::{
    Sim,
    factory::{col::*, wide},
    rule::CELLS,
    table::{X, Z},
};
use std::{collections::HashMap, sync::Arc};

/// Alle so viele Schritte nachsehen, ob irgendwo etwas zu Ende ging
const EVERY: u32 = 40;
/// Unter diesem Anteil von `max` ist nichts mehr zu sehen
const BARE: f32 = 0.05;

/// Schichten mit `look`
#[derive(Default)]
pub(in crate::sim) struct Veins {
    /// Spalte der Zellen, Streifen mit dem Material, größter Wert
    layers: Vec<(usize, u32, f32)>,
    /// Was beim letzten Mal in jeder Zelle zu sehen war, je Schicht hintereinander
    old: Vec<bool>,
    looked: u32,
}
impl Veins {
    /// `looks`: Materialien in der Reihenfolge der Streifen, der erste Streifen ist leer
    pub fn new(s: &Sim, looks: &[String]) -> Self {
        let one = |l: &skald_sim::Layer| {
            let k = looks.iter().position(|n| *n == l.desc.look)?;
            Some((l.col, k as u32 + 1, l.desc.max))
        };
        Self { layers: s.layers.iter().filter_map(one).collect(), ..Self::default() }
    }
    /// Zellen, die seit dem letzten Mal leer oder voll wurden, als ein Rechteck
    fn turned(&mut self, s: &Sim) -> Option<Rect> {
        let due = self.old.is_empty() || s.clock.tick.wrapping_sub(self.looked) >= EVERY;
        if self.layers.is_empty() || !due {
            return None;
        }
        self.looked = s.clock.tick;
        let (g, t) = (s.stage.ground, &s.stage.tables[CELLS]);
        let there = |(col, _, max): &(usize, u32, f32)| {
            let least = max * BARE;
            t.f(*col).iter().map(move |v| *v > least)
        };
        let now: Vec<bool> = self.layers.iter().flat_map(there).collect();
        let old = std::mem::replace(&mut self.old, now);
        let pad = Vec2::splat(g.cell * 1.5);
        let new = self.old.iter().enumerate().filter(|(k, v)| old.get(*k).is_none_or(|o| o != *v));
        let all = new.map(|(k, _)| g.mid(k % g.cells())).fold((Vec2::MAX, Vec2::MIN), |a, p| (a.0.min(p), a.1.max(p)));
        (all.0.x <= all.1.x).then(|| (all.0 - pad, all.1 + pad))
    }
    /// Was hier ohne jedes Teil zu sehen ist
    fn point(&self, s: &Sim, p: Vec2) -> u32 {
        let (g, t) = (s.stage.ground, &s.stage.tables[CELLS]);
        let q = ((p - g.from) / g.cell - 0.5).clamp(Vec2::ZERO, Vec2::new(g.w as f32 - 1.0, g.h as f32 - 1.0));
        let (x, z) = (q.x as usize, q.y as usize);
        let (x1, z1) = ((x + 1).min(g.w - 1), (z + 1).min(g.h - 1));
        let part = q - q.floor();
        let mut best = Plan::point(99.0, 0);
        for (col, strip, max) in &self.layers {
            let v = t.f(*col);
            let row = |z: usize| v[z * g.w + x] * (1.0 - part.x) + v[z * g.w + x1] * part.x;
            let much = (row(z) * (1.0 - part.y) + row(z1) * part.y) / max.max(1e-6);
            if much > 0.0 {
                // Am Rand eines Feldes nimmt es etwa ein Zehntel je Meter ab
                let new = Plan::point(((BARE - much) * 10.0).max(-2.0), *strip);
                if new & 4095 < best & 4095 {
                    best = new;
                }
            }
        }
        best
    }
}
impl Paint {
    /// Nachziehen, was gebaut wurde und was der Boden nicht mehr hergibt. Zurück kommen die neu gemalten Rechtecke
    pub(in crate::sim) fn fit_plant(&mut self, s: &Sim) -> Vec<Rect> {
        let Some(f) = &s.factory else { return vec![] };
        let mut open: Vec<Rect> = self.veins.turned(s).into_iter().collect();
        if self.seen.is_none() {
            open.push(self.plan.area());
        }
        if self.seen != Some((f.changed, 0)) {
            self.seen = Some((f.changed, 0));
            let pad = Vec2::splat(OVER + 1.0 / self.plan.per_m);
            let mut yards = HashMap::new();
            for table in [BELTS, ARMS, MACHINES, LINKS] {
                let t = &s.stage.tables[table];
                for r in t.each() {
                    let half = half(f, s, table, r) + pad;
                    let at = Vec2::new(t.f(X)[r], t.f(Z)[r]);
                    yards.insert((table as u32) << 28 | r as u32, (t.id(r).0 as u64, (at - half, at + half)));
                }
            }
            open.extend(changes(&self.yards, &yards));
            self.yards = yards;
        }
        if open.is_empty() {
            return open;
        }
        // Eine lange Linie ist ein Rechteck, nicht hundert
        if open.len() > 8 {
            open = vec![open.iter().fold((Vec2::MAX, Vec2::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)))];
        }
        let (grid, w) = (Arc::make_mut(&mut self.plan.grid), self.plan.w);
        let mut c = Canvas { grid, from: self.plan.from, per_m: self.plan.per_m, w, h: self.plan.h };
        let (mut lo, mut hi) = (u32::MAX, 0);
        for area in &open {
            let Some((a, b)) = c.points(*area) else { continue };
            (lo, hi) = (lo.min(a[1]), hi.max(b[1]));
            c.each(*area, |p, v| *v = self.veins.point(s, p));
            for (k, y) in self.yards.iter().filter(|y| meets(y.1.1, *area)) {
                let (table, r) = ((k >> 28) as usize, (k & ((1 << 28) - 1)) as usize);
                let (half, at) = (half(f, s, table, r), (y.1.0 + y.1.1) * 0.5);
                c.each(cut(y.1, *area), |q, v| {
                    // Unter einer Maschine auf Erz liegt weiter Erz, und darauf wächst ohnehin nichts
                    if *v >> 12 != 0 && Plan::distance(*v) < 0.4 {
                        return;
                    }
                    let o = (q - at).abs() - half;
                    let new = Plan::point(o.max(Vec2::ZERO).length() + o.max_element().min(0.0), 0);
                    if new & 4095 < *v & 4095 {
                        *v = new;
                    }
                });
            }
        }
        if lo <= hi {
            self.plan.changed(lo, hi);
            self.plan.open(&open);
        }
        open
    }
}
fn half(f: &skald_sim::Factory, s: &Sim, table: usize, r: usize) -> Vec2 {
    let [w, h] = wide(f.part(&s.stage, table, r).size, s.stage.tables[table].u(TURN)[r]);
    Vec2::new(w as f32, h as f32) * 0.5 * f.grid.g.cell
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_sim::{Deed, Flat, SimDesc, share::Wish};

    #[test]
    fn ore_shows_until_it_is_dug_and_nothing_grows_under_a_belt() {
        let text = r#"
            [ground]
            area = [-20, -20, 20, 20]
            cell = 2
            [goods.ore]
            [layer.ore]
            start = "clamp(120 - 10 * sqrt(x * x + z * z), 0, 100)"
            max = 100
            look = "rust"
            [recipe.ore]
            makes = { ore = 1 }
            seconds = 1
            [part.belt]
            is = "belt"
            [part.miner]
            recipes = ["ore"]
            digs = { ore = "ore" }
        "#;
        let mut s = Sim::new(SimDesc::read(&[("a".into(), text.into())], &[]).unwrap(), &Flat, 1).unwrap();
        let mut p = Paint::new(&s).unwrap();
        assert!(!p.fit(&s).is_empty() && p.fit(&s).is_empty());
        let strip = |p: &Paint, x: f32, z: f32| {
            let q = (Vec2::new(x, z) - p.plan.from) * p.plan.per_m;
            p.plan.grid[q.y as usize * p.plan.w as usize + q.x as usize] >> 12
        };
        assert_eq!((strip(&p, 0.0, 0.0), strip(&p, 18.0, 0.0)), (1, 0));
        assert!(!p.plan.free(Vec2::ZERO, 0.1) && p.plan.free(Vec2::new(18.0, 0.0), 0.1));
        let w = Wish::Road { kind: "belt".into(), points: vec![[16.5, 0.5], [16.5, 6.5]] };
        s.obey(Deed::Wish(w)).unwrap();
        assert!(!p.fit(&s).is_empty());
        assert!(!p.plan.free(Vec2::new(16.5, 3.5), 0.1) && p.plan.free(Vec2::new(12.0, 14.0), 0.1));
        assert_eq!(strip(&p, 0.0, 0.0), 1);
        let col = s.stage.tables[CELLS].col("ore").unwrap();
        s.stage.tables[CELLS].f_mut(col).fill(0.0);
        (0..EVERY + 1).for_each(|_| s.step());
        assert!(!p.fit(&s).is_empty());
        assert_eq!(strip(&p, 0.0, 0.0), 0);
    }
}
