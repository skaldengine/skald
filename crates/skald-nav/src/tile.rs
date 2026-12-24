//! Fertige Kachel des Netzes: Vielecke, ihre Nachbarn und eine Karte, die zu jedem Ort das Vieleck nennt.
use glam::Vec3;

/// Kante ohne Nachbar
pub(crate) const SHUT: u16 = u16::MAX;
/// Kante am Rand der Kachel, dazu die Seite 0–3 (−x, +z, +x, −z)
pub(crate) const GATE: u16 = 0x8000;
/// Höhen in der Karte sind Vielfache davon
const GRAIN: f32 = 0.02;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tile {
    pub at: (i32, i32),
    pub verts: Vec<Vec3>,
    pub polys: Vec<Poly>,
    /// Ecken und Nachbarn aller Vielecke hintereinander. Der Nachbar gehört zur Kante, die an der Ecke beginnt.
    pub ring: Vec<u16>,
    pub near: Vec<u16>,
    pub jumps: Vec<Jump>,
    /// Zahl der Inseln: Was zusammenhängt, ohne die Kachel zu verlassen
    pub islands: u16,
    /// Karte: Felder je Kante, Kante eines Felds, Bezugshöhe, Anfang der Einträge je Feld
    pub(crate) fields: u16,
    pub(crate) field: f32,
    pub(crate) base: f32,
    pub(crate) start: Vec<u32>,
    pub(crate) stands: Vec<(i16, u16)>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Poly {
    pub first: u16,
    pub n: u8,
    pub area: u8,
    pub island: u16,
    pub mid: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum JumpKind {
    /// Hinunterspringen, nur in diese Richtung
    Drop,
    /// Über eine Lücke
    Leap,
    /// Hinauf auf eine Kante
    Climb,
    /// In der Szene angegeben: Leiter, Seil, Sprung von Hand
    Ladder,
    Given,
}
impl JumpKind {
    pub const ALL: [Self; 5] = [Self::Drop, Self::Leap, Self::Climb, Self::Ladder, Self::Given];
    pub fn name(self) -> &'static str {
        ["drop", "leap", "climb", "ladder", "jump"][self as usize]
    }
}
/// Verbindung, die niemand zu Fuß geht
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jump {
    pub kind: JumpKind,
    pub from: Vec3,
    pub to: Vec3,
    /// Vieleck, in dem sie beginnt
    pub poly: u16,
}

impl Tile {
    pub fn corner(&self, p: &Poly, k: usize) -> Vec3 {
        self.verts[self.ring[p.first as usize + k % p.n as usize] as usize]
    }
    pub(crate) fn beside(&self, p: &Poly, k: usize) -> u16 {
        self.near[p.first as usize + k]
    }
    /// Kante als Strecke, das Innere liegt links
    pub(crate) fn edge(&self, p: &Poly, k: usize) -> (Vec3, Vec3) {
        (self.corner(p, k), self.corner(p, k + 1))
    }
    /// Alle Kanten mit ihrem Vieleck
    pub(crate) fn edges(&self) -> impl Iterator<Item = (u16, usize, u16)> {
        self.polys
            .iter()
            .enumerate()
            .flat_map(move |(i, p)| (0..p.n as usize).map(move |k| (i as u16, k, self.beside(p, k))))
    }
    /// Kleinster Abstand zu den Kanten, positiv im Inneren
    pub(crate) fn depth(&self, p: &Poly, at: Vec3) -> f32 {
        let one = |k: usize| {
            let (a, b) = self.edge(p, k);
            crate::side(a, b, at) / crate::flat(b - a).length().max(1e-6)
        };
        (0..p.n as usize).map(one).fold(f32::MAX, f32::min)
    }
    /// Nächster Punkt des Vielecks
    pub(crate) fn clamp(&self, p: &Poly, at: Vec3) -> Vec3 {
        if self.depth(p, at) >= 0.0 {
            return at;
        }
        let one = |k: usize| {
            let (a, b) = self.edge(p, k);
            crate::onto(a, b, at).0
        };
        let far = |q: &Vec3| crate::flat(*q - at).length_squared();
        (0..p.n as usize).map(one).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap()
    }
    /// Höhe des Vielecks über seinen Ecken, wenn die Karte nichts weiß
    pub(crate) fn plane(&self, p: &Poly, at: Vec3) -> f32 {
        let (mut y, mut sum) = (0.0, 0.0);
        for k in 0..p.n as usize {
            let c = self.corner(p, k);
            let w = 1.0 / (crate::flat(c - at).length_squared() + 1e-4);
            (y, sum) = (y + c.y * w, sum + w);
        }
        y / sum
    }
    /// Alle Stockwerke eines Felds: Höhe und Vieleck
    pub(crate) fn stand(&self, i: i32, j: i32) -> impl Iterator<Item = (f32, u16)> + '_ {
        let n = self.fields as i32;
        let good = i >= 0 && j >= 0 && i < n && j < n && !self.start.is_empty();
        let k = if good { (j * n + i) as usize } else { 0 };
        let r = if good { self.start[k] as usize..self.start[k + 1] as usize } else { 0..0 };
        self.stands[r].iter().map(|(y, p)| (self.base + *y as f32 * GRAIN, *p))
    }
    pub(crate) fn lay_map(&mut self, fields: usize, field: f32, lists: Vec<Vec<(f32, u16)>>) {
        self.base = self.verts.first().map_or(0.0, |v| v.y);
        (self.fields, self.field) = (fields as u16, field);
        self.start = vec![0];
        for l in lists {
            self.stands.extend(l.iter().map(|(y, p)| (((y - self.base) / GRAIN).round() as i16, *p)));
            self.start.push(self.stands.len() as u32);
        }
    }
    /// Speicher in Bytes
    pub fn bytes(&self) -> usize {
        self.verts.len() * 12
            + self.polys.len() * size_of::<Poly>()
            + (self.ring.len() + self.near.len()) * 2
            + self.start.len() * 4
            + self.jumps.len() * size_of::<Jump>()
            + self.stands.len() * 4
    }
}
