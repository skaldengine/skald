//! Wo eine Ware oder ein Wagen zwischen zwei Schritten ist. Nur für das Bild: Hier rechnet die Fabrik nicht.
use super::{
    ways::{BEHIND, LEFT, RIGHT},
    *,
};
use glam::Vec2;

/// Ein Stück unterwegs: Ware, wo es ist und wohin es schaut
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub good: usize,
    pub at: Vec2,
    pub dir: Vec2,
}
/// Anteil des Weges von Platz zu Platz nach diesem Schritt und `part` des nächsten
fn phase(tick: u32, part: f32, period: u32) -> f32 {
    (((tick % period.max(1)) as f32 + part) / period.max(1) as f32).min(1.0)
}
/// Ort auf einem Feld der Größe eins um den Ursprung. `u` von 0 = Eingang bis 1 = Ausgang, davor gerade verlängert
fn along(turn: u32, bend: u32, u: f32) -> (Vec2, Vec2) {
    let f = ahead(turn);
    let side = match bend {
        LEFT => ahead(turn + 1),
        RIGHT => ahead(turn + 3),
        _ => return (f * (u - 0.5), f),
    };
    if u < 0.0 {
        return (side * (0.5 - u), -side);
    }
    // Viertelkreis um die Ecke zwischen Eingang und Ausgang
    let (s, c) = (u * std::f32::consts::FRAC_PI_2).sin_cos();
    ((side + f) * 0.5 - f * (0.5 * c) - side * (0.5 * s), (f * s - side * c))
}
impl Factory {
    /// Von welcher Seite ein Band allein gefüttert wird, sonst [`BEHIND`]
    pub fn bend(from: u32) -> u32 {
        match from {
            0b010 => LEFT,
            0b100 => RIGHT,
            _ => BEHIND,
        }
    }
    /// Alle Waren auf diesem Band, wo sie bei `part` zwischen zwei Schritten sind
    pub fn items(&self, s: &Stage, r: usize, part: f32, mut out: impl FnMut(u32, Spot)) {
        let t = &s.tables[BELTS];
        let load = t.u(LOAD)[r];
        if load == 0 {
            return;
        }
        let p = &self.list.parts[t.u(KIND)[r] as usize];
        let (turn, moved, bend) = (t.u(TURN)[r], t.u(MOVED)[r], Self::bend(t.u(FROM)[r]));
        let (mid, cell) = (Vec2::new(t.f(X)[r], t.f(Z)[r]), self.grid.g.cell);
        let k = phase(s.now.tick, part, p.period);
        for slot in 0..4 {
            let g = on(load, slot);
            if g == 0 {
                continue;
            }
            let u = (slot as f32 + 0.5) * 0.25;
            let (at, dir) = match moved >> (2 * slot) & 3 {
                0 => along(turn, bend, u),
                // Von der Seite auf den dritten Platz
                c if slot > 0 && c != BEHIND => {
                    let side = ahead(turn + if c == LEFT { 1 } else { 3 });
                    let (to, f) = along(turn, BEHIND, u);
                    ((to + side * 0.625).lerp(to, k), if k < 0.5 { -side } else { f })
                }
                _ => along(turn, bend, u - 0.25 * (1.0 - k)),
            };
            out(slot, Spot { good: g as usize - 1, at: mid + at * cell, dir });
        }
    }
    /// Winkel eines Greifers gegen seine Richtung in Grad: 0 vorn, 180 hinten. Und was er hält
    pub fn arm(&self, s: &Stage, r: usize, part: f32) -> (f32, Option<usize>) {
        let t = &s.tables[ARMS];
        let (a, b) = (t.u(SINCE)[r], t.u(UNTIL)[r]);
        let k = ((s.now.tick.saturating_sub(a) as f32 + part) / (b.saturating_sub(a)).max(1) as f32).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let angle = match t.u(STATE)[r] {
            REACHES => 180.0,
            CARRIES => 180.0 * (1.0 - k),
            HOLDS => 0.0,
            _ => 180.0 * k,
        };
        (angle, (t.u(HAND)[r] as usize).checked_sub(1))
    }
    /// Ort und Richtung eines Wagens
    pub fn wagon(&self, s: &Stage, r: usize, part: f32) -> (Vec2, Vec2) {
        let t = &s.tables[WAGONS];
        let p = &self.list.parts[t.u(KIND)[r] as usize];
        let (now, was) = (t.u(CELL)[r] as usize, t.u(WAS)[r] as usize);
        let (turn, cell) = (t.u(TURN)[r], self.grid.g.cell);
        let k = ((s.now.tick.saturating_sub(t.u(CAME)[r]) as f32 + part) / p.period as f32).clamp(0.0, 1.0);
        // Seite, von der etwas kommt, gegen die Richtung, in die es geht
        let bend = |back: u32, out: u32| [BEHIND, LEFT, BEHIND, RIGHT][(back + 4 - out) as usize & 3];
        let go = self.grid.toward(was, now);
        let (on, (at, dir)) = match go {
            // Die erste Hälfte des Weges liegt noch auf dem Feld davor
            Some(go) if k < 0.5 => (was, along(go, bend(t.u(WAS_BACK)[r], go), 0.5 + k)),
            Some(go) => (now, along(turn, bend(go + 2, turn), k - 0.5)),
            None => (now, along(turn, BEHIND, 0.5)),
        };
        (self.grid.g.mid(on) + at * cell, dir)
    }
    /// Zeilen zweier Masten mit einer Leitung dazwischen
    pub fn wires(&self) -> &[(u32, u32)] {
        &self.power.wires
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_bend_starts_and_ends_at_the_edges() {
        for turn in 0..4 {
            for (bend, side) in [(LEFT, 1), (RIGHT, 3)] {
                let (a, b) = (along(turn, bend, 0.0), along(turn, bend, 1.0));
                assert!(a.0.distance(ahead(turn + side) * 0.5) < 1e-5 && b.0.distance(ahead(turn) * 0.5) < 1e-5);
                assert!(a.1.distance(-ahead(turn + side)) < 1e-5 && b.1.distance(ahead(turn)) < 1e-5);
                assert!(along(turn, bend, -1e-6).0.distance(a.0) < 1e-4);
            }
            assert!(along(turn, BEHIND, 0.5).0.length() < 1e-6);
        }
    }
}
