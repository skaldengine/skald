//! Was fest ist: Kästen, Schrägen und die Zellen von Karten aus Rauten und Sechsecken. Was sich nicht
//! bewegt, liegt in einem Raster, damit auch riesige Karten nichts kosten.
use glam::Vec2;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Box,
    /// Boden schräg: Höhe über `min.y` am linken und am rechten Rand. Darunter ist alles fest
    Slope(f32, f32),
    /// An jeder Ecke fehlt ein Dreieck dieser Breite und Höhe: Raute oder Sechseck. Die Bits sagen, nach welchen Seiten
    /// es weggeht, rechts beginnend gegen den Uhrzeiger. Auf den anderen schließt etwas Festes an
    Cut(Vec2, u8),
}
/// Halbebenen, die eine Form begrenzen: Richtung nach außen und Abstand vom Ursprung
type Planes = ([(Vec2, f32); 8], usize);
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
            Form::Cut(c, _) => {
                let side = (x - self.min.x).min(self.max.x - x).clamp(0.0, c.x);
                self.max.y - c.y * (1.0 - side / c.x.max(1e-6))
            }
        }
    }
    pub fn is_slope(&self) -> bool {
        matches!(self.form, Form::Slope(..))
    }
    /// Gehört es zu einer Karte aus Rauten oder Sechsecken?
    pub fn is_cell(&self) -> bool {
        matches!(self.form, Form::Cut(..))
    }
    fn planes(&self) -> Planes {
        let (a, b) = (self.min, self.max);
        let mut p = [(Vec2::X, b.x), (Vec2::Y, b.y), (Vec2::NEG_X, -a.x), (Vec2::NEG_Y, -a.y)];
        let mut all = [(Vec2::ZERO, 0.0); 8];
        match self.form {
            Form::Cut(c, _) => {
                let n = Vec2::new(c.y, c.x).normalize_or(Vec2::ONE);
                let tilt = |x: f32, y: f32, corner: Vec2| {
                    let n = n * Vec2::new(x, y);
                    (n, n.dot(corner - Vec2::new(x * c.x, 0.0)))
                };
                let q = [tilt(1.0, 1.0, b), tilt(-1.0, 1.0, Vec2::new(a.x, b.y)), tilt(-1.0, -1.0, a)];
                all = [p[0], q[0], p[1], q[1], p[2], q[2], p[3], tilt(1.0, -1.0, Vec2::new(b.x, a.y))];
                return (all, 8);
            }
            Form::Slope(l, r) => {
                let n = Vec2::new(l - r, b.x - a.x).normalize();
                p[1] = (n, n.dot(Vec2::new(a.x, a.y + l)));
            }
            Form::Box => {}
        }
        all[..4].copy_from_slice(&p);
        (all, 4)
    }
    /// Wohin und wie weit ein Kasten hinausmuss, auf dem kürzesten freien Weg. `None`: Er steckt nicht darin
    pub fn push(&self, mid: Vec2, half: Vec2) -> Option<(Vec2, f32)> {
        let open = if let Form::Cut(_, o) = self.form { o } else { 255 };
        let (p, n) = self.planes();
        let mut best: Option<(Vec2, f32)> = None;
        for (i, (dir, d)) in p.into_iter().take(n).enumerate() {
            let deep = d - dir.dot(mid) + dir.abs().dot(half);
            if deep <= 1e-4 {
                return None;
            }
            if open >> i & 1 == 1 && best.is_none_or(|b| deep < b.1) {
                best = Some((dir, deep));
            }
        }
        best
    }
    /// Ecken, gegen den Uhrzeiger
    pub fn corners(&self) -> Vec<Vec2> {
        let (a, b) = (self.min, self.max);
        match self.form {
            Form::Box => vec![a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)],
            Form::Slope(l, r) => vec![a, Vec2::new(b.x, a.y), Vec2::new(b.x, a.y + r), Vec2::new(a.x, a.y + l)],
            Form::Cut(c, _) => {
                let mid = (a + b) * 0.5;
                crate::tiles::corners((b - a) * 0.5, c).into_iter().map(|p| mid + p).collect()
            }
        }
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
            Form::Cut(..) => return self.push((min + max) * 0.5, (max - min) * 0.5).is_some(),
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
    /// Erstes und letztes Fach, in dem etwas liegt
    span: [(i32, i32); 2],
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
        let [lo, hi] = if i == 0 { [a, b] } else { self.span };
        self.span = [(lo.0.min(a.0), lo.1.min(a.1)), (hi.0.max(b.0), hi.1.max(b.1))];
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
        // Wer bis ans Ende der Welt schaut, soll nicht jedes leere Fach auf dem Weg dorthin durchsuchen
        let (a, b, [lo, hi]) = (cell(min), cell(max), self.span);
        let (a, b) = ((a.0.max(lo.0), a.1.max(lo.1)), (b.0.min(hi.0), b.1.min(hi.1)));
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
    /// Erstes Hindernis auf dem Weg von `from` um `by`: Anteil des Weges und Richtung der getroffenen Fläche. Was dem
    /// Ding `but` gehört, zählt nicht
    pub fn ray(&self, from: Vec2, by: Vec2, one_way: bool, but: u32) -> Option<(f32, Vec2, u32)> {
        let to = from + by;
        let mut best: Option<(f32, Vec2, u32)> = None;
        for s in self.near(from.min(to), from.max(to)) {
            if s.owner != 0 && s.owner == but {
                continue;
            }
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
    let (planes, count) = s.planes();
    let (mut t0, mut t1, mut n0) = (0.0f32, 1.0f32, Vec2::ZERO);
    for (n, d) in planes.into_iter().take(count) {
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
        let (t, n, _) = s.ray(v(0.0, 1.0), v(20.0, 0.0), true, 0).unwrap();
        assert!((t * 20.0 - 7.0).abs() < 1e-4 && n.x < 0.0 && n.y > 0.0, "{t} {n}");
        assert!(s.ray(v(0.0, 5.0), v(40.0, 0.0), true, 0).is_none());
        // Auch wer sehr weit schaut, bekommt sofort eine Antwort
        assert!(s.ray(v(0.0, 1.0), v(-1e5, 1e5), true, 0).is_none());
        assert_eq!(s.near(v(-1e9, -1e9), v(1e9, 1e9)).len(), 2);
        // Aus dem Inneren trifft er sofort
        assert_eq!(s.ray(v(20.0, 1.0), v(1.0, 0.0), true, 0).unwrap().0, 0.0);
        // Wer selbst fest ist, sieht durch sich hindurch, aber nicht durch die Wand dahinter
        s.live.push(Solid { owner: 7, ..Solid::rect(v(0.0, 0.0), v(2.0, 2.0)) });
        assert_eq!(s.ray(v(1.0, 0.5), v(20.0, 0.0), true, 0).unwrap().2, 7);
        let (t, _, id) = s.ray(v(1.0, 0.5), v(20.0, 0.0), true, 7).unwrap();
        assert!(t > 0.1 && id == 0, "{t} {id}");
    }
    #[test]
    fn one_way_floors_stop_only_from_above() {
        let mut s = Solids::default();
        s.add(Solid { one_way: true, ..Solid::rect(v(0.0, 1.0), v(4.0, 1.2)) });
        assert!(s.ray(v(1.0, 3.0), v(0.0, -4.0), true, 0).is_some());
        assert!(s.ray(v(1.0, 0.0), v(0.0, 4.0), true, 0).is_none());
        assert!(s.hit(v(1.0, 0.5), v(2.0, 1.5), 0).is_none());
    }
}
