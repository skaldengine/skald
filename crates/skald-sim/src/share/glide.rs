//! Gleiten: Wer sich frei bewegt, dessen Ort kommt nur ein paarmal in der Sekunde. Dazwischen geht er gleichmäßig
//! dorthin.
use crate::{
    flow::{PACE, WAS_X, WAS_Z},
    table::{HEADING, Table, X, Z},
};
use glam::Vec2;

#[derive(Clone, Copy, Debug, Default)]
struct Glide {
    to: Vec2,
    heading: f32,
    /// Schritte bis dorthin
    left: u32,
    /// Schritt des Servers, zu dem er dort war
    last: u32,
}
/// Eine Tabelle, je Zeile ein Weg
#[derive(Clone, Debug, Default)]
pub(super) struct Glides(Vec<Glide>);

impl Glides {
    /// `there`: der Schritt des Servers, zu dem das galt, `now` der von hier
    pub fn aim(&mut self, row: usize, (to, heading): (Vec2, f32), there: u32, now: u32) {
        if self.0.len() <= row {
            self.0.resize(row + 1, Glide::default());
        }
        let g = &mut self.0[row];
        // Wer weit weg ist, kommt seltener vor: Dann ist auch bis zum nächsten Mal länger Zeit
        let way = there.saturating_sub(now).max(1);
        let left = there.saturating_sub(g.last).clamp(way, way.saturating_mul(3));
        *g = Glide { to, heading, left, last: there };
    }
    /// Hier steht jetzt jemand anderes
    pub fn forget(&mut self, row: usize) {
        self.0.iter_mut().skip(row).take(1).for_each(|g| *g = Glide::default());
    }
    /// `n` Schritte auf einmal
    pub fn step(&mut self, t: &mut Table, n: u32) {
        for (r, g) in self.0.iter_mut().enumerate().take(t.rows()) {
            let p = Vec2::new(t.f(X)[r], t.f(Z)[r]);
            let (mut at, mut was) = (p, p);
            if g.left > 0 {
                let (k, whole) = (n.min(g.left) as f32, g.left as f32);
                let way = g.to - p;
                at = p + way * (k / whole);
                // Gezeichnet wird zwischen dem vorletzten und dem letzten Schritt
                was = if n > g.left { at } else { at - way / whole };
                let turn = &mut t.f_mut(HEADING)[r];
                let off = (g.heading - *turn + 180.0).rem_euclid(360.0) - 180.0;
                *turn = (*turn + off * (k / whole) + 180.0).rem_euclid(360.0) - 180.0;
                t.f_mut(PACE)[r] += way.length() * (k / whole);
                g.left -= n.min(g.left);
            } else if t.f(WAS_X)[r] == p.x && t.f(WAS_Z)[r] == p.y {
                continue;
            }
            (t.f_mut(X)[r], t.f_mut(Z)[r], t.f_mut(WAS_X)[r], t.f_mut(WAS_Z)[r]) = (at.x, at.y, was.x, was.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrives_when_the_server_was_there() {
        let mut t = Table::new("fox");
        for c in crate::flow::columns() {
            t.add(c);
        }
        t.spawn();
        t.put(0, Vec2::ZERO, 170.0);
        let mut g = Glides::default();
        g.aim(0, (Vec2::new(4.0, 0.0), -170.0), 8, 4);
        g.step(&mut t, 1);
        assert_eq!((t.f(X)[0], t.f(WAS_X)[0]), (0.5, 0.0));
        g.step(&mut t, 3);
        assert_eq!((t.f(X)[0], t.f(WAS_X)[0]), (2.0, 1.5));
        g.step(&mut t, 9);
        assert_eq!((t.f(X)[0], t.f(WAS_X)[0], t.f(PACE)[0]), (4.0, 4.0, 4.0));
        assert!((t.f(HEADING)[0] + 170.0).abs() < 1e-3);
        g.aim(0, (Vec2::new(5.0, 0.0), 0.0), 10, 8);
        g.step(&mut t, 2);
        assert_eq!(t.f(X)[0], 5.0);
    }
}
