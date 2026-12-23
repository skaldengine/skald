//! Karten, nach denen sich Boden und Pflanzen richten: Feuchte, Licht, Kuppen und Mulden.
use super::Land;
use crate::{
    field::{Field, distance, flood, open_sky},
    line::Line,
    mask::Maps,
    noise::smooth,
};
use glam::Vec2;
use rayon::prelude::*;

/// Feiner als so viele Punkte muss keine Karte sein
const MOST: usize = 1025;

pub(super) fn none() -> Maps {
    let f = |v: f32| Field { n: 2, lo: -1.0, step: 2.0, v: vec![v; 4] };
    Maps { moist: f(0.4), light: f(1.0), curve: f(0.0), cover: bare(), beyond: None, foot: Default::default() }
}
/// Noch steht kein Wald
fn bare() -> Field {
    Field { n: 2, lo: -1.0, step: 2.0, v: vec![0.0; 4] }
}
pub(super) fn make(l: &Land) -> Maps {
    of(&soil(l), &l.lines, l.shore.as_ref())
}
/// Der Boden ohne Straßen, so fein wie die Karten
fn soil(l: &Land) -> Field {
    let mut f = Field::around(l.desc.size, (l.desc.size / (MOST - 1) as f32).max(l.field.step));
    let step = f.step;
    f.fill(|p, _| l.soil(p, step));
    f
}
pub(super) fn of(f: &Field, lines: &[Line], shore: Option<&Field>) -> Maps {
    let small = if f.n > MOST { Some(f.resized(MOST)) } else { None };
    let f = small.as_ref().unwrap_or(f);
    let ((moist, light), curve) = rayon::join(|| rayon::join(|| moist(f, lines, shore), || open_sky(f)), || curve(f));
    Maps { moist, light, curve, cover: bare(), beyond: None, foot: Default::default() }
}
/// Wie viel Wasser sich sammelt (Topographic Wetness Index), und nahe am Wasser ist es nass
fn moist(f: &Field, lines: &[Line], shore: Option<&Field>) -> Field {
    let n = f.n;
    let area = flood(f, |_| false).area();
    let raw: Vec<f32> = (0..n * n)
        .into_par_iter()
        .map(|i| {
            let p = f.place(i % n, i / n);
            let index = (area[i] * f.step / f.slope(p).length().max(0.01)).ln();
            smooth(4.0, 12.5, index)
        })
        .collect();
    let mut m = f.like(raw).blurred(1, 2);
    let rivers: Vec<&Line> = lines.iter().filter(|l| l.river.is_some()).collect();
    m.fill(|p, v| {
        let mut d = shore.map_or(f32::MAX, |s| s.linear(p));
        for l in &rivers {
            if let Some(n) = l.way.within(p, l.widest * 0.5 + 40.0) {
                d = d.min(n.away - l.way.at(n.s).width * 0.5);
            }
        }
        v.max(1.0 - smooth(2.0, 32.0, d))
    });
    m
}
/// Steiler als so ist eine Wand, als Tangens
const WALL: f32 = 1.0;

/// Wie weit es bis zur nächsten Wand ist. Oben an ihrer Kante gilt sie nicht: Von dort fällt nichts herab
fn foot(f: &Field) -> Field {
    let (n, top) = (f.n, curve(f));
    let mut d = distance(f, |i| f.slope(f.place(i % n, i / n)).length() > WALL);
    d.v.par_iter_mut().zip(&top.v).for_each(|(d, c)| *d = (*d + 60.0 * smooth(0.02, 0.2, *c)).min(1e3));
    d
}
/// Höhe gegenüber der Umgebung: −1 = Mulde, 1 = Kante oder Grat
fn curve(f: &Field) -> Field {
    let r = (14.0 / f.step).round().max(1.0);
    let soft = f.blurred(r as usize, 2);
    let k = 1.0 / (r * f.step * 0.22);
    f.like(f.v.par_iter().zip(&soft.v).map(|(a, b)| ((a - b) * k).clamp(-1.0, 1.0)).collect())
}
impl Land {
    /// Die Füße der Felswände suchen, sobald eine Bedingung danach fragt
    pub(super) fn find_feet(&self) {
        // Nicht mit `get_or_init`: Darin würde auf mehreren Kernen gerechnet
        if self.maps.foot.get().is_none() {
            let _ = self.maps.foot.set(foot(&soil(self)));
        }
    }
    /// Mittlere Höhe um eine Stelle, ohne feine Schichten
    pub fn calm(&self, p: Vec2, radius: f32) -> f32 {
        let ring =
            (0..8).map(|k| self.height(p + Vec2::from_angle(k as f32 * 0.785) * radius, radius, super::Use::Walk));
        ring.sum::<f32>() / 8.0
    }
}
