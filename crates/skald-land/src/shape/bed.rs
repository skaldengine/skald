//! Bett, Ufer und Tal eines Flusses. In einer Biegung ist er nie gleichmäßig: Außen ist er tief und nagt an einem steilen
//! Ufer, innen läuft er flach auf eine Kiesbank aus. Wo er schäumt, liegt sein Bett hoch und ist uneben.
use crate::{
    line::{Line, River},
    noise::{fbm, smooth},
};
use glam::Vec2;

/// So weit neben dem Wasser reicht das Ufer höchstens
const BANK: f32 = 5.5;
/// So viel weiter als der nächste darf ein anderer Bogen desselben Flusses sein, um das Tal mitzuformen
const OTHER: f32 = 80.0;

/// Eine Stelle, vom Fluss aus gesehen
struct Seat {
    over: f32,
    half: f32,
    /// Höhe des Wassers
    y: f32,
    /// 0 bis 1: am äußeren und am inneren Ufer einer Biegung
    outer: f32,
    inner: f32,
}
impl Seat {
    fn new(l: &Line, n: crate::way::Near) -> Self {
        let s = l.way.at(n.s);
        let half = s.width * 0.5;
        let lean = l.outer(n.s, n.side, half);
        Self { over: n.away - half, half, y: s.pos.y, outer: lean.max(0.0), inner: (-lean).max(0.0) }
    }
    /// Höhe des Bodens, wo das Wasser aufhört. An der Kiesbank taucht er schon vorher auf
    fn edge(&self) -> f32 {
        self.y - 0.05 + 0.12 * self.inner
    }
    fn bank(&self) -> f32 {
        let wide = (1.4 - 0.7 * self.outer + self.inner * (1.5 + self.half * 0.4)).min(BANK);
        self.edge() + (0.4 - 0.12 * self.inner) * smooth(0.0, wide, self.over)
    }
    /// Höher als so liegt der Boden im Tal nicht. `flat`: Breite des ebenen Grunds
    fn valley(&self, flat: f32) -> f32 {
        // Am äußeren Ufer stößt er an den Hang
        let flat = (flat * (1.0 - 0.8 * self.outer)).max(0.05);
        let t = (self.over - flat).max(0.0);
        self.bank() + self.over.min(flat) * 0.025 + t * (0.55 + 0.35 * self.outer) + t * t * 0.006
    }
}
/// `shore`: Abstand zum nächsten See. `valley`: auch das Tal, das braucht nur das Raster
pub(crate) fn carve(p: Vec2, h: f32, l: &Line, r: &River, valley: bool, shore: f32) -> f32 {
    let flat = if valley { r.valley } else { 0.0 };
    let Some(n) = l.way.within(p, l.widest * 0.5 + if valley { flat * 1.6 + 170.0 } else { 6.0 }) else { return h };
    let s = Seat::new(l, n);
    if s.over <= 0.0 {
        let t = n.away / s.half.max(0.1);
        let wild = l.wild(n.s);
        let mut deep = r.depth * (0.75 + 0.4 * fbm(p / (s.half * 3.0 + 2.0), 77, 2, 0.5, 0.0));
        deep *= 1.0 + 0.5 * s.outer - 0.7 * s.inner;
        if wild > 0.0 {
            deep *= 1.0 - 0.45 * wild * smooth(-0.1, 0.35, fbm(p / (s.half * 0.5 + 1.0), 79, 2, 0.5, 0.0));
        }
        // Außen fällt der Grund schon am Ufer ab, innen erst zur Mitte hin
        return h.min(s.edge() - deep * (1.0 - t.powf(2.4 + 3.0 * s.outer - 0.9 * s.inner)));
    }
    if !valley {
        let h = h.min(s.bank() + s.over * (1.2 + 1.3 * s.outer - 0.8 * s.inner));
        return hold(h, &s, shore);
    }
    let flat = flat * (0.7 + 0.9 * fbm(p / (r.valley * 2.5 + 30.0), 78, 3, 0.5, 0.0)).max(0.05);
    let mut most = s.valley(flat);
    // Zwischen zwei Bögen gilt der tiefere von beiden, sonst stünde dort, wo der andere näher wird, eine Wand
    if let Some(o) = l.way.again(p, n.s, s.half * 8.0 + 20.0, n.away + OTHER) {
        most = most.min(Seat::new(l, o).valley(flat));
    }
    hold(h.min(most), &s, shore)
}
/// Neben dem Wasser liegt der Boden nie tiefer als die Fläche
fn hold(h: f32, s: &Seat, shore: f32) -> f32 {
    if shore < 3.0 { h } else { h.max(s.bank() - (s.over - 2.5).max(0.0) * 0.6) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::way::Way;
    /// Ein Bogen nach rechts um (30, 0), das Wasser liegt auf 10
    fn bend() -> Line {
        let at = |k: i32| {
            let a = k as f32 * 0.05;
            [30.0 - 30.0 * a.cos(), 10.0, -30.0 * a.sin(), 10.0]
        };
        Line::river(
            "bend",
            Way::from_line(&(0..=60).map(at).collect::<Vec<_>>()),
            River { depth: 2.0, valley: 30.0, layer: 0 },
        )
    }
    fn at(l: &Line, r: f32, valley: bool) -> f32 {
        // Oben im Bogen, `r` Meter von seiner Mitte
        let p = Vec2::new(30.0, -r);
        carve(p, 40.0, l, l.river.as_ref().unwrap(), valley, f32::MAX)
    }
    #[test]
    fn a_bend_is_deep_outside_and_shallow_inside() {
        let l = bend();
        let (outside, inside) = (at(&l, 33.5, false), at(&l, 26.5, false));
        assert!(outside < inside - 0.6, "{outside} {inside}");
        // Zwei Meter neben dem Wasser: außen eine Wand, innen Kies
        let (outside, inside) = (at(&l, 37.0, false), at(&l, 23.0, false));
        assert!(outside > 13.0 && inside < 12.0 && inside > 10.0, "{outside} {inside}");
    }
    #[test]
    fn nothing_jumps_across_the_river() {
        let l = bend();
        for valley in [false, true] {
            let row: Vec<f32> = (0..700).map(|k| at(&l, 5.0 + k as f32 * 0.1, valley)).collect();
            let most = row.windows(2).map(|w| (w[0] - w[1]).abs()).fold(0.0, f32::max);
            assert!(valley && most < 0.4 || !valley && most < 35.0, "{valley} {most}");
        }
    }
}
