//! Wo jemand auf seinem Weg gerade ist. Wird nur gerechnet, wenn es jemand sehen will.
use super::Roads;
use glam::Vec2;

/// Ein Stück Weg auf einer Kante. Strecken vom Anfang des Stücks aus, auch rückwärts
#[derive(Clone, Copy, Debug, Default)]
pub struct Leg {
    pub edge: u32,
    pub from: f32,
    pub to: f32,
    /// Kanten davor und danach plus eins, 0 = keine
    pub prev: u32,
    pub next: u32,
}
impl Leg {
    pub fn len(&self) -> f32 {
        (self.to - self.from).abs()
    }
}
/// So weit vor einer Kreuzung beginnt der Bogen
const BEND: f32 = 4.0;

impl Roads {
    /// Ort und Richtung auf einer Kante bei Strecke `s`, `side` Meter rechts der Mitte
    fn lane(&self, edge: u32, s: f32, side: f32) -> (Vec2, Vec2) {
        let (p, d) = self.segs[edge as usize / 2].curve.look(s);
        let d = if edge & 1 == 1 { -d } else { d };
        (p + Vec2::new(-d.y, d.x) * side, d)
    }
    /// Ort und Richtung `d` Meter nach dem Anfang der Kante (`d` < 0: vor ihrem Ende)
    fn along(&self, edge: u32, d: f32, side: f32) -> (Vec2, Vec2) {
        let len = self.len(edge / 2);
        let way = if d < 0.0 { len + d } else { d };
        self.lane(edge, if edge & 1 == 1 { len - way } else { way }, side)
    }
    /// `done`: Meter, die auf diesem Stück schon gegangen sind. `side`: Meter rechts der Mitte
    pub fn pose(&self, l: &Leg, done: f32, side: f32) -> (Vec2, Vec2) {
        let s = l.from + (l.to - l.from).signum() * done.min(l.len());
        let len = self.len(l.edge / 2);
        // Strecke in Fahrtrichtung
        let way = if l.edge & 1 == 1 { len - s } else { s };
        let bend = |o: u32| BEND.min(len * 0.45).min(self.len(o / 2) * 0.45);
        if l.next > 0 {
            let (o, left) = (l.next - 1, len - way);
            let r = bend(o);
            if left < r {
                return self.corner(l.edge, o, r, 0.5 - 0.5 * left / r, side);
            }
        }
        if l.prev > 0 {
            let o = l.prev - 1;
            let r = bend(o);
            if way < r {
                return self.corner(o, l.edge, r, 0.5 + 0.5 * way / r, side);
            }
        }
        self.lane(l.edge, s, side)
    }
    /// Bogen von einer Kante in die nächste
    fn corner(&self, a: u32, b: u32, r: f32, t: f32, side: f32) -> (Vec2, Vec2) {
        let ((p, u), (q, v)) = (self.along(a, -r, side), self.along(b, r, side));
        // Wo sich beide Ränder träfen
        let d = u.perp_dot(v);
        let c = if d.abs() > 0.2 {
            let k = (q - p).perp_dot(v) / d;
            p + u * k.clamp(0.0, r * 2.5)
        } else {
            (p + q) * 0.5
        };
        let at = p.lerp(c, t).lerp(c.lerp(q, t), t);
        let dir = (c - p).lerp(q - c, t);
        (at, dir.normalize_or(u))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::grid;
    use super::*;
    #[test]
    fn nobody_jumps_at_a_corner() {
        let r = grid(3);
        let turn = |a: u32| {
            r.nodes[r.head(a) as usize].out.iter().copied().find(|b| {
                let (_, u) = r.along(a, -1.0, 0.0);
                b / 2 != a / 2 && u.dot(r.along(*b, 1.0, 0.0).1).abs() < 0.1
            })
        };
        let (a, b) = r.live().find_map(|s| turn(s.0 * 2).map(|b| (s.0 * 2, b))).unwrap();
        for side in [2.0, -2.0, 0.0] {
            let ends = |e: u32| if e & 1 == 1 { (60.0, 0.0) } else { (0.0, 60.0) };
            let first = Leg { edge: a, from: ends(a).0, to: ends(a).1, prev: 0, next: b + 1 };
            let then = Leg { edge: b, from: ends(b).0, to: ends(b).1, prev: a + 1, next: 0 };
            let at = |k: usize| {
                let d = k as f32 * 0.2;
                if d < 60.0 { r.pose(&first, d, side) } else { r.pose(&then, d - 60.0, side) }
            };
            for k in 1..599 {
                let ((p, u), (q, v)) = (at(k - 1), at(k));
                assert!(p.distance(q) < 0.36 && u.dot(v) > 0.93, "{side} {k}: {p} {q} {u} {v}");
            }
        }
    }
}
