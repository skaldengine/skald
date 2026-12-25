//! Wer ist in der Nähe? Ein Raster, nach dem alle Zeilen sortiert werden. Der Aufbau zählt nur und verteilt dann,
//! die Suche liest am Stück.
use crate::table::{Table, X, Z};
use glam::Vec2;
use skald_work::gather;

#[derive(Clone, Debug, Default)]
pub struct Spots {
    from: Vec2,
    cell: f32,
    w: i32,
    h: i32,
    /// Erster Eintrag jeder Zelle, am Ende die Anzahl
    start: Vec<u32>,
    /// Zeile und Ort, nach Zellen sortiert
    pub rows: Vec<u32>,
    pub at: Vec<Vec2>,
}
impl Spots {
    /// `cell`: am besten so groß wie der übliche Umkreis der Suchen
    pub fn build(&mut self, t: &Table, cell: f32) {
        let (x, z) = (t.f(X), t.f(Z));
        self.build_from(t.live(), x, z, cell);
    }
    pub fn build_from(&mut self, live: &[u32], x: &[f32], z: &[f32], cell: f32) {
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        let here = |r: usize| live[r] != 0 && x[r].is_finite() && z[r].is_finite();
        for r in (0..live.len()).filter(|r| here(*r)) {
            let p = Vec2::new(x[r], z[r]);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        if lo.x > hi.x {
            (lo, hi) = (Vec2::ZERO, Vec2::ZERO);
        }
        // Verirrt sich einer weit hinaus, werden die Zellen größer statt unzählbar
        let wide = (hi - lo).max_element();
        // Stehen sie weit verstreut, wären die meisten Zellen leer: etwa eine je Ding genügt
        let (size, some) = (hi - lo, live.len().max(64) as f32);
        self.cell = cell.max(0.1).max(wide / 2000.0).max((size.x * size.y / some).sqrt() * 0.8);
        self.from = lo;
        self.w = ((hi.x - lo.x) / self.cell) as i32 + 1;
        self.h = ((hi.y - lo.y) / self.cell) as i32 + 1;
        let n = (self.w * self.h) as usize;
        self.start.clear();
        self.start.resize(n + 1, 0);
        let cell_of = |r: usize| {
            let p = (Vec2::new(x[r], z[r]) - self.from) / self.cell;
            (p.y as i32 * self.w + p.x as i32) as u32
        };
        let own: Vec<u32> = gather(live.len(), 8192, |some, out| {
            out.extend(some.map(|r| if here(r) { cell_of(r) } else { u32::MAX }));
        });
        own.iter().filter(|c| **c != u32::MAX).for_each(|c| self.start[*c as usize + 1] += 1);
        for i in 0..n {
            self.start[i + 1] += self.start[i];
        }
        let count = self.start[n] as usize;
        self.rows.resize(count, 0);
        self.at.resize(count, Vec2::ZERO);
        let mut next = self.start.clone();
        for (r, c) in own.iter().enumerate().filter(|c| *c.1 != u32::MAX) {
            let k = &mut next[*c as usize];
            self.rows[*k as usize] = r as u32;
            self.at[*k as usize] = Vec2::new(x[r], z[r]);
            *k += 1;
        }
    }
    /// Jeden im Umkreis `r` besuchen: Zeile, Ort, Quadrat des Abstands
    #[inline]
    pub fn each(&self, p: Vec2, r: f32, mut f: impl FnMut(u32, Vec2, f32)) {
        if self.rows.is_empty() {
            return;
        }
        let (a, b) = ((p - r - self.from) / self.cell, (p + r - self.from) / self.cell);
        let (i0, i1) = ((a.x.floor() as i32).max(0), (b.x.floor() as i32).min(self.w - 1));
        let (j0, j1) = ((a.y.floor() as i32).max(0), (b.y.floor() as i32).min(self.h - 1));
        if i0 > i1 {
            return;
        }
        for j in j0..=j1 {
            // Zellen einer Reihe liegen hintereinander
            let from = self.start[(j * self.w + i0) as usize] as usize;
            let to = self.start[(j * self.w + i1) as usize + 1] as usize;
            for k in from..to {
                let d = self.at[k].distance_squared(p);
                if d <= r * r {
                    f(self.rows[k], self.at[k], d);
                }
            }
        }
    }
    /// Der Nächste, für den `good` gilt. Bei gleichem Abstand die kleinere Zeile
    pub fn nearest(&self, p: Vec2, r: f32, mut good: impl FnMut(u32) -> bool) -> Option<(u32, f32)> {
        // Erst eng suchen: Meist ist schon jemand da
        let mut reach = r.min(self.cell);
        loop {
            let mut best: Option<(f32, u32)> = None;
            self.each(p, reach, |k, _, d| {
                if best.is_none_or(|b| (d, k) < b) && good(k) {
                    best = Some((d, k));
                }
            });
            // `r` kommt aus einer Regel und ist womöglich keine Zahl
            if best.is_some() || reach >= r || r.is_nan() {
                return best.map(|b| (b.1, b.0.sqrt()));
            }
            reach = (reach * 2.5).min(r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chance::Dice;
    #[test]
    fn who_stands_nowhere_does_not_stop_the_others_from_being_found() {
        let mut t = Table::new("t");
        for (x, z) in [(1.0, 2.0), (f32::NAN, 0.0), (0.0, f32::INFINITY), (3.0, f32::NAN), (4.0, 2.0)] {
            let r = t.spawn().unwrap().row();
            (t.f_mut(X)[r], t.f_mut(Z)[r]) = (x, z);
        }
        let mut s = Spots::default();
        s.build(&t, 4.0);
        let mut got = vec![];
        s.each(Vec2::new(2.0, 2.0), 5.0, |k, _, _| got.push(k));
        got.sort();
        assert_eq!((got, s.nearest(Vec2::new(5.0, 2.0), 9.0, |_| true)), (vec![0, 4], Some((4, 1.0))));
    }
    #[test]
    fn finds_what_a_plain_search_finds() {
        let mut t = Table::new("t");
        let d = Dice::new(1, 1, 1);
        for i in 0..2000u32 {
            let r = t.spawn().unwrap().row();
            t.f_mut(X)[r] = d.range(i, -50.0, 50.0);
            t.f_mut(Z)[r] = d.then(1).range(i, -20.0, 90.0);
        }
        (0..2000).step_by(3).for_each(|r| t.remove(r));
        let mut s = Spots::default();
        s.build(&t, 4.0);
        for (p, r) in [(Vec2::ZERO, 7.0), (Vec2::new(49.0, 89.0), 15.0), (Vec2::new(-300.0, 0.0), 10.0)] {
            let mut got = vec![];
            s.each(p, r, |k, _, _| got.push(k as usize));
            got.sort();
            let far = |k: usize| Vec2::new(t.f(X)[k], t.f(Z)[k]).distance(p);
            let want: Vec<usize> = t.each().filter(|k| far(*k) <= r).collect();
            assert_eq!(got, want);
            let first = want.iter().min_by(|a, b| far(**a).total_cmp(&far(**b))).map(|k| *k as u32);
            assert_eq!(s.nearest(p, r, |_| true).map(|n| n.0), first);
        }
    }
}
