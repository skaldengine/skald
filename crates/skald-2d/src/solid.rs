//! Was fest ist: Kästen und Schrägen. Was sich nicht bewegt, liegt in einem Raster, damit auch riesige Karten nichts
//! kosten.
use glam::Vec2;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Box,
    /// Boden schräg: Höhe über `min.y` am linken und am rechten Rand. Darunter ist alles fest
    Slope(f32, f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub min: Vec2,
    pub max: Vec2,
    pub form: Form,
    /// Trägt nur, wer von oben kommt
    pub one_way: bool,
    /// Ding, dem es gehört. 0 = die Karte
    pub owner: u32,
    /// So weit bewegt es sich in diesem Schritt
    pub drift: Vec2,
}
impl Solid {
    pub fn rect(min: Vec2, max: Vec2) -> Self {
        Self { min, max, form: Form::Box, one_way: false, owner: 0, drift: Vec2::ZERO }
    }
    /// Höhe des Bodens bei `x`. An den Rändern gilt ihr letzter Wert
    pub fn top(&self, x: f32) -> f32 {
        match self.form {
            Form::Box => self.max.y,
            Form::Slope(l, r) => {
                let t = ((x - self.min.x) / (self.max.x - self.min.x).max(1e-6)).clamp(0.0, 1.0);
                self.min.y + l + (r - l) * t
            }
        }
    }
    pub fn is_slope(&self) -> bool {
        self.form != Form::Box
    }
    /// Überdecken sich die Flächen? Berühren zählt nicht
    pub fn meets(&self, min: Vec2, max: Vec2) -> bool {
        const E: f32 = 1e-4;
        let apart = self.min.x >= max.x - E || self.max.x <= min.x + E;
        if apart || self.min.y >= max.y - E {
            return false;
        }
        let top = match self.form {
            Form::Box => self.max.y,
            Form::Slope(l, r) => self.top(if r > l { max.x } else { min.x }),
        };
        top > min.y + E
    }
}

/// Kantenlänge eines Fachs in Metern
const CELL: f32 = 4.0;
#[derive(Clone, Debug, Default)]
pub struct Solids {
    /// Fest an ihrem Platz. Kopien teilen es sich
    still: Arc<Vec<Solid>>,
    cells: Arc<HashMap<(i32, i32), Vec<u32>>>,
    /// Bewegt sich, jedes Bild neu
    pub live: Vec<Solid>,
}
fn cell(p: Vec2) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
}
impl Solids {
    pub fn add(&mut self, s: Solid) {
        let (a, b) = (cell(s.min), cell(s.max));
        let i = self.still.len() as u32;
        let cells = Arc::make_mut(&mut self.cells);
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                cells.entry((x, y)).or_default().push(i);
            }
        }
        Arc::make_mut(&mut self.still).push(s);
    }
    pub fn clear(&mut self) {
        (self.still, self.cells) = Default::default();
    }
    pub fn still(&self) -> &[Solid] {
        &self.still
    }
    /// Alles, was in der Nähe dieser Fläche liegt, jedes einmal und immer in derselben Reihenfolge
    pub fn near(&self, min: Vec2, max: Vec2) -> Vec<Solid> {
        let (a, b) = (cell(min), cell(max));
        let mut ids: Vec<u32> = vec![];
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                ids.extend(self.cells.get(&(x, y)).into_iter().flatten());
            }
        }
        ids.sort_unstable();
        ids.dedup();
        let near = |s: &&Solid| s.min.x <= max.x && s.max.x >= min.x && s.min.y <= max.y && s.max.y >= min.y;
        ids.iter().map(|i| &self.still[*i as usize]).chain(&self.live).filter(near).copied().collect()
    }
    /// Steckt diese Fläche in etwas Festem? Durchlässige Böden zählen nicht
    pub fn hit(&self, min: Vec2, max: Vec2, but: u32) -> Option<Solid> {
        self.near(min, max).into_iter().find(|s| !s.one_way && (s.owner == 0 || s.owner != but) && s.meets(min, max))
    }
    /// Erstes Hindernis auf dem Weg von `from` um `by`: Anteil des Weges und Richtung der getroffenen Fläche
    pub fn ray(&self, from: Vec2, by: Vec2, one_way: bool) -> Option<(f32, Vec2, u32)> {
        let to = from + by;
        let mut best: Option<(f32, Vec2, u32)> = None;
        for s in self.near(from.min(to), from.max(to)) {
            let hit = if s.one_way {
                let t = (s.max.y - from.y) / by.y;
                let x = from.x + by.x * t;
                let on = one_way && by.y < 0.0 && (0.0..=1.0).contains(&t) && x >= s.min.x && x <= s.max.x;
                on.then_some((t, Vec2::Y))
            } else {
                cut(&s, from, by)
            };
            if let Some((t, n)) = hit
                && best.is_none_or(|b| t < b.0)
            {
                best = Some((t, n, s.owner));
            }
        }
        best
    }
}
/// Strahl gegen eine Form: Schnitt der Halbebenen
fn cut(s: &Solid, from: Vec2, by: Vec2) -> Option<(f32, Vec2)> {
    let mut planes = vec![(Vec2::NEG_X, -s.min.x), (Vec2::X, s.max.x), (Vec2::NEG_Y, -s.min.y)];
    match s.form {
        Form::Box => planes.push((Vec2::Y, s.max.y)),
        Form::Slope(l, r) => {
            let n = Vec2::new(l - r, s.max.x - s.min.x).normalize();
            planes.push((n, n.dot(Vec2::new(s.min.x, s.min.y + l))));
        }
    }
    let (mut t0, mut t1, mut n0) = (0.0f32, 1.0f32, Vec2::ZERO);
    for (n, d) in planes {
        let (a, b) = (n.dot(from) - d, n.dot(by));
        if b.abs() < 1e-9 {
            if a > 0.0 {
                return None;
            }
            continue;
        }
        let t = -a / b;
        if b < 0.0 {
            if t > t0 {
                (t0, n0) = (t, n);
            }
        } else {
            t1 = t1.min(t);
        }
    }
    (t0 <= t1).then_some((t0, n0))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y)
    }
    #[test]
    fn rays_find_the_nearest_face() {
        let mut s = Solids::default();
        s.add(Solid::rect(v(10.0, 0.0), v(30.0, 2.0)));
        s.add(Solid { form: Form::Slope(0.0, 2.0), ..Solid::rect(v(5.0, 0.0), v(9.0, 2.0)) });
        let (t, n, _) = s.ray(v(0.0, 1.0), v(20.0, 0.0), true).unwrap();
        assert!((t * 20.0 - 7.0).abs() < 1e-4 && n.x < 0.0 && n.y > 0.0, "{t} {n}");
        assert!(s.ray(v(0.0, 5.0), v(40.0, 0.0), true).is_none());
        // Aus dem Inneren trifft er sofort
        assert_eq!(s.ray(v(20.0, 1.0), v(1.0, 0.0), true).unwrap().0, 0.0);
    }
    #[test]
    fn one_way_floors_stop_only_from_above() {
        let mut s = Solids::default();
        s.add(Solid { one_way: true, ..Solid::rect(v(0.0, 1.0), v(4.0, 1.2)) });
        assert!(s.ray(v(1.0, 3.0), v(0.0, -4.0), true).is_some());
        assert!(s.ray(v(1.0, 0.0), v(0.0, 4.0), true).is_none());
        assert!(s.hit(v(1.0, 0.5), v(2.0, 1.5), 0).is_none());
    }
}
