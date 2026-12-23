//! Suche durch die Würfel, danach wird der Weg straff gezogen.
use super::{Air, Cube};
use glam::Vec3;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

impl Air {
    /// Nächste freie Stelle, höchstens `far` entfernt
    pub fn nearest(&self, p: Vec3, far: f32) -> Option<Vec3> {
        if self.free(p) {
            return Some(p);
        }
        let mut best: Option<(f32, Vec3)> = None;
        self.touch(p - far, p + far, &mut |c| {
            let gap = (c.size * 0.1).min(0.05);
            let q = p.clamp(c.low + gap, c.low + c.size - gap);
            let d = q.distance(p);
            if d <= far && best.is_none_or(|b| d < b.0) {
                best = Some((d, q));
            }
        });
        best.map(|b| b.1)
    }
    /// Freier Flug von `a` nach `b`?
    pub fn clear(&self, a: Vec3, b: Vec3) -> bool {
        let far = a.distance(b);
        let dir = (b - a) / far.max(1e-6);
        let mut t = 0.0;
        while t < far {
            let p = a + dir * t;
            let Some(c) = self.cube(p) else { return false };
            let out = |k: usize| {
                let to = if dir[k] > 0.0 { c.low[k] + c.size } else { c.low[k] };
                if dir[k].abs() < 1e-6 { f32::MAX } else { (to - p[k]) / dir[k] }
            };
            t += out(0).min(out(1)).min(out(2)).max(0.0) + self.desc.cell * 0.02;
        }
        self.free(b)
    }
    /// Weg durch höchstens `most` Würfel. `bool`: führt bis ans Ziel. Der Anfang steht nicht mit darin.
    pub fn path(&self, from: Vec3, to: Vec3, most: usize) -> Option<(Vec<Vec3>, bool)> {
        let reach = self.desc.cell * 4.0;
        let (a, b) = (self.nearest(from, reach)?, self.nearest(to, reach).unwrap_or(to));
        if self.clear(a, b) {
            return Some((vec![b], true));
        }
        let start = self.cube(a)?;
        let goal = self.cube(b).map(|c| c.id);
        let rank = |d: f32| (d * 100.0) as u64;
        // Würfel → Kosten, Vorgänger, Durchgang
        let mut seen: BTreeMap<u64, (f32, u64, Vec3)> = BTreeMap::new();
        let mut cubes: BTreeMap<u64, Cube> = BTreeMap::new();
        let mut open = BinaryHeap::new();
        seen.insert(start.id, (0.0, start.id, a));
        cubes.insert(start.id, start);
        open.push(Reverse((rank(a.distance(b)), 0, start.id)));
        let mut best = (a.distance(b), start.id);
        let mut steps = 0;
        while let Some(Reverse((_, cost, id))) = open.pop() {
            let (c, _, at) = seen[&id];
            if cost > rank(c) {
                continue;
            }
            if at.distance(b) < best.0 {
                best = (at.distance(b), id);
            }
            steps += 1;
            if Some(id) == goal || steps > most {
                break;
            }
            let own = cubes[&id];
            self.around(&own, |n, axis, face| {
                // In großen Würfeln so nah am geraden Weg wie möglich
                let gap = (n.size.min(own.size) * 0.5).min(self.desc.cell);
                let (l, h) = (own.low.max(n.low) + gap, (own.low + own.size).min(n.low + n.size) - gap);
                let mut door = at.lerp(b, 0.3).clamp(l.min(h), h.max(l));
                door[axis] = face;
                let cost = c + at.distance(door);
                if seen.get(&n.id).is_none_or(|e| cost < e.0 - 1e-3) {
                    seen.insert(n.id, (cost, id, door));
                    cubes.insert(n.id, n);
                    open.push(Reverse((rank(cost + door.distance(b)), rank(cost), n.id)));
                }
            });
        }
        let whole = goal.is_some_and(|g| seen.contains_key(&g));
        let mut id = if whole { goal? } else { best.1 };
        let mut line = vec![if whole { b } else { cubes[&id].mid() }];
        while id != start.id {
            let (_, back, door) = seen[&id];
            // Ein Stück in den Würfel hinein, damit die Prüfung nicht auf der Kante liegt
            let inner = (cubes[&id].mid() - door).normalize_or_zero() * self.desc.cell * 0.05;
            line.extend([door + inner, cubes[&back].mid()]);
            id = back;
        }
        if line.len() > 1 {
            line.pop();
        }
        line.reverse();
        Some((self.tighten(a, line), whole))
    }
    /// Alle freien Nachbarn eines Würfels mit Achse und Lage der gemeinsamen Fläche
    fn around(&self, c: &Cube, mut f: impl FnMut(Cube, usize, f32)) {
        let thin = self.desc.cell * 0.1;
        for axis in 0..3 {
            for up in [false, true] {
                let (mut low, mut high) = (c.low + thin, c.low + c.size - thin);
                let face = if up { c.low[axis] + c.size } else { c.low[axis] };
                (low[axis], high[axis]) = if up { (face, face + thin) } else { (face - thin, face - thin * 0.5) };
                self.touch(low, high, &mut |n| {
                    if n.id != c.id {
                        f(n, axis, face);
                    }
                });
            }
        }
    }
    /// Zwischenpunkte weglassen, die niemand braucht
    fn tighten(&self, from: Vec3, line: Vec<Vec3>) -> Vec<Vec3> {
        let (mut at, mut i, mut out) = (from, 0, vec![]);
        while i < line.len() {
            let far = (i..line.len().min(i + 24)).rev().find(|k| self.clear(at, line[*k])).unwrap_or(i);
            at = line[far];
            out.push(at);
            i = far + 1;
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::super::AirDesc;
    use super::*;
    use std::sync::Arc;

    /// Eine Wand, vielleicht mit Fenster
    fn world(window: bool) -> Air {
        let d = AirDesc { radius: 0.5, cell: 1.0, low: Vec3::ZERO, high: Vec3::new(64.0, 32.0, 32.0) };
        let hit = move |m: Vec3, h: f32| {
            let hole = |v: f32, a: f32, b: f32| v - h > a && v + h < b;
            let wall = m.x + h > 31.0 && m.x - h < 33.0;
            m.y - h < 0.0 || wall && !(window && hole(m.y, 10.0, 16.0) && hole(m.z, 20.0, 26.0))
        };
        let mut a = Air::new(d);
        (0..a.chunks()).for_each(|i| a.set(i, Arc::new(d.build(i, &hit))));
        a
    }
    #[test]
    fn flies_through_the_window() {
        let a = world(true);
        let (from, to) = (Vec3::new(5.0, 5.0, 5.0), Vec3::new(60.0, 5.0, 5.0));
        let (p, whole) = a.path(from, to, 5000).unwrap();
        assert!(whole && *p.last().unwrap() == to, "{p:?}");
        let mut last = from;
        for q in &p {
            assert!(a.clear(last, *q), "{last} {q}");
            last = *q;
        }
        assert!(p.len() < 8, "{p:?}");
    }
    #[test]
    fn stops_before_a_closed_wall() {
        let (p, whole) = world(false).path(Vec3::new(5.0, 5.0, 5.0), Vec3::new(60.0, 5.0, 5.0), 5000).unwrap();
        assert!(!whole && p.last().unwrap().x > 20.0 && p.last().unwrap().x < 31.0, "{p:?}");
    }
}
