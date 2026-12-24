//! Einen gezogenen Griff so in den Text schreiben, wie es dort schon steht.
use super::Grip;
use crate::{inspector::value::tidy, viewport::gizmo::step};
use anyhow::Result;
use glam::Vec2;
use skald_edit::{Project, Value, json};

/// Schmaler wird nichts
const LEAST: f32 = 0.05;

/// Worin die Zahlen eines Dings gelten
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    pub at: Vec2,
    /// Bogenmaß gegen den Uhrzeiger
    pub turn: f32,
    pub scale: Vec2,
}
impl Default for Axes {
    fn default() -> Self {
        Self { at: Vec2::ZERO, turn: 0.0, scale: Vec2::ONE }
    }
}
impl Axes {
    pub fn out(&self, v: Vec2) -> Vec2 {
        self.at + Vec2::from_angle(self.turn).rotate(v * self.scale)
    }
    fn into(self, v: Vec2) -> Vec2 {
        let k = |s: f32| if s.abs() < 1e-4 { 1.0 } else { s };
        Vec2::from_angle(-self.turn).rotate(v - self.at) / Vec2::new(k(self.scale.x), k(self.scale.y))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Low,
    None,
    High,
}
impl Side {
    pub fn of(self, lo: f32, hi: f32) -> f32 {
        match self {
            Self::Low => lo,
            Self::None => (lo + hi) * 0.5,
            Self::High => hi,
        }
    }
    /// Diese Seite nach `to`, die andere bleibt
    fn drag(self, lo: &mut f32, hi: &mut f32, to: f32) {
        match self {
            Self::Low => *lo = to.min(*hi - LEAST),
            Self::None => {}
            Self::High => *hi = to.max(*lo + LEAST),
        }
    }
}
/// Was der Griff bedeutet
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sets {
    /// Ein Ort, `high`: seine dritte Zahl
    Spot { axes: Axes, high: Option<f64> },
    /// Abstand von hier
    Reach { from: Vec2 },
    /// Richtung von hier, das Ding selbst ist um `turn` gedreht
    Way { from: Vec2, turn: f32 },
    /// Links, unten, rechts, oben
    Area { area: [f32; 4], x: Side, y: Side },
    /// Ecken des Körpers in den Achsen des Dings. `free`: seine Mitte steht im Text
    Body { axes: Axes, lo: Vec2, hi: Vec2, side: Vec2, round: bool, free: bool },
}
impl Sets {
    /// Gilt das Raster für den Ort? Bei Abstand und Richtung nicht
    pub fn snaps(&self) -> bool {
        !matches!(self, Self::Reach { .. } | Self::Way { .. })
    }
}
fn num(v: f32) -> Value {
    tidy(((v as f64) * 1000.0).round() / 1000.0)
}
/// Neue Ecken, wenn die Seite `side` nach `to` kommt. `both`: Die gegenüber geht genauso weit nach außen
fn stretched(mut lo: Vec2, mut hi: Vec2, side: Vec2, to: Vec2, both: bool) -> (Vec2, Vec2) {
    for k in 0..2 {
        if side[k] == 0.0 {
            continue;
        }
        let mid = (lo[k] + hi[k]) * 0.5;
        if both {
            let half = ((to[k] - mid) * side[k]).max(LEAST * 0.5);
            (lo[k], hi[k]) = (mid - half, mid + half);
        } else if side[k] > 0.0 {
            hi[k] = to[k].max(lo[k] + LEAST);
        } else {
            lo[k] = to[k].min(hi[k] - LEAST);
        }
    }
    (lo, hi)
}
impl Grip {
    /// `snap`: Schritt für Abstände, 0: keiner. Zurück kommt, was jetzt gilt, in Worten
    pub fn write(&self, p: &mut Project, to: Vec2, both: bool, snap: f32) -> Result<String> {
        let (i, path) = (self.item, self.path.as_str());
        match self.sets {
            Sets::Spot { axes, high } => {
                let v = axes.into(to);
                let (x, y) = (num(v.x), num(v.y));
                let text = format!("{x}  {y} m");
                p.set(i, path, high.map_or_else(|| json!([x, y]), |h| json!([x, y, tidy(h)])))?;
                Ok(text)
            }
            Sets::Reach { from } => {
                let r = num(step(to.distance(from), snap).max(0.1));
                let text = format!("{r} m");
                p.set(i, path, r)?;
                Ok(text)
            }
            Sets::Way { from, turn } => {
                let way = (to - from).normalize_or(Vec2::NEG_Y);
                // Ganze Grade, wenn das Raster an ist
                let turned = way.to_angle().to_degrees();
                let turned = if snap > 0.0 { step(turned, 5.0) } else { turned };
                let v = Vec2::from_angle(turned.to_radians() - turn);
                p.set(i, path, json!([num(v.x), num(v.y), 0]))?;
                Ok(format!("{turned:.0}°"))
            }
            Sets::Area { area: [mut l, mut b, mut r, mut t], x, y } => {
                x.drag(&mut l, &mut r, to.x);
                y.drag(&mut b, &mut t, to.y);
                p.set(i, path, json!([num(l), num(b), num(r), num(t)]))?;
                Ok(format!("{} × {} m", num(r - l), num(t - b)))
            }
            Sets::Body { axes, lo, hi, side, round, free } => {
                let own = axes.into(to);
                let (size, mid) = if round {
                    let mid = (lo + hi) * 0.5;
                    let r = (own.x - mid.x).abs().max(LEAST * 0.5);
                    // Ohne eigene Mitte steht er weiter auf dem Boden
                    (Vec2::splat(r * 2.0), if free { mid } else { Vec2::new(0.0, r) })
                } else {
                    let (lo, hi) = stretched(lo, hi, side, own, both);
                    (hi - lo, (lo + hi) * 0.5)
                };
                p.set(i, &format!("{path}.size"), json!([num(size.x), num(size.y)]))?;
                // So steht er ohnehin: mit der Unterkante am Ort des Dings
                let plain = mid.distance(Vec2::new(0.0, size.y * 0.5)) < 1e-3;
                if !plain {
                    p.set(i, &format!("{path}.offset"), json!([num(mid.x), num(mid.y)]))?;
                } else if free {
                    p.unset(i, &format!("{path}.offset"))?;
                }
                Ok(format!("{} × {} m", num(size.x), num(size.y)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_point_goes_into_the_axes_and_out_again() {
        let a = Axes { at: Vec2::new(3.0, 1.0), turn: 0.7, scale: Vec2::new(2.0, 0.5) };
        let v = Vec2::new(-0.4, 1.2);
        assert!(a.into(a.out(v)).distance(v) < 1e-5);
        assert_eq!(Axes::default().out(v), v);
    }
    #[test]
    fn one_side_moves_or_both() {
        let (lo, hi) = (Vec2::new(-0.5, 0.0), Vec2::new(0.5, 2.0));
        let right = |to: f32, both| stretched(lo, hi, Vec2::X, Vec2::new(to, 9.0), both);
        assert_eq!(right(1.5, false), (lo, Vec2::new(1.5, 2.0)));
        assert_eq!(right(1.5, true), (Vec2::new(-1.5, 0.0), Vec2::new(1.5, 2.0)));
        // Nicht durch die andere Seite hindurch
        assert!((right(-3.0, false).1.x - (lo.x + LEAST)).abs() < 1e-6);
        let low = stretched(lo, hi, Vec2::NEG_Y, Vec2::new(9.0, -1.0), false);
        assert_eq!(low, (Vec2::new(-0.5, -1.0), hi));
    }
    #[test]
    fn an_edge_stops_at_the_other() {
        let (mut l, mut r) = (1.0, 4.0);
        Side::Low.drag(&mut l, &mut r, 9.0);
        assert!((l - (4.0 - LEAST)).abs() < 1e-6 && r == 4.0);
        assert_eq!((Side::Low.of(1.0, 4.0), Side::None.of(1.0, 4.0)), (1.0, 2.5));
    }
}
