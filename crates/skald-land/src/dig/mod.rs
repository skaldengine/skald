//! Was im Spiel am Boden geändert wird: gegraben, aufgeschüttet, gesprengt. Das Land selbst bleibt, wie es ist, denn alle
//! Welten teilen es sich. Hier steht nur, um wie viel der Boden davon abweicht, in Stücken von 8 m, und nur dort, wo
//! jemand gegraben hat. Jede Änderung ergibt ein neues [`Dug`], das unberührte Stücke mit dem alten teilt: So kostet es
//! nichts, sich einen Stand zu merken, und was sich unterscheidet, ist schnell gefunden.
mod land;
mod pack;
mod shape;
#[cfg(test)]
mod tests;

pub(crate) use land::uncover;
pub use land::{BARE, Rooms};
pub use shape::Dig;

use glam::Vec2;
use std::{collections::BTreeMap, sync::Arc};

/// Abstand der Punkte
pub const STEP: f32 = 0.25;
/// Felder je Kante eines Stücks. Der Rand gehört beiden Nachbarn, damit jedes für sich gelesen werden kann
const N: usize = 32;
const SIDE: usize = N + 1;
const COUNT: usize = SIDE * SIDE;
/// Kante eines Stücks in Metern
pub const EDGE: f32 = STEP * N as f32;
/// Weiter hinauf oder hinunter geht es nirgends, in Metern: So viel passt in 16 Bit
pub const MOST: f32 = 30.0;
/// So viele Stücke passen in eine Welt, rund ein Quadratkilometer
pub const FULL: usize = 1 << 14;
/// Millimeter je Meter
const MM: f32 = 1000.0;
/// So viel muss sich ändern, bis von der Decke des Bodens nichts mehr übrig ist, in Metern
const SKIN: f32 = 0.08;

type At = (i32, i32);

#[derive(Clone, PartialEq)]
struct Piece {
    /// Millimeter gegenüber dem Land
    y: [i16; COUNT],
    /// Wie weit das Darunter offen liegt, 255 = ganz
    bare: [u8; COUNT],
}
impl Piece {
    const EMPTY: Self = Self { y: [0; COUNT], bare: [0; COUNT] };
}
/// Rechteck in Metern
pub type Area = (Vec2, Vec2);

/// Der geänderte Boden einer Welt
#[derive(Clone, PartialEq)]
pub struct Dug {
    all: BTreeMap<At, Arc<Piece>>,
    /// Kleinstes und größtes Stück je Achse: Weit weg davon ist nichts zu suchen
    lo: At,
    hi: At,
}
impl Default for Dug {
    fn default() -> Self {
        Self { all: BTreeMap::new(), lo: (i32::MAX, i32::MAX), hi: (i32::MIN, i32::MIN) }
    }
}
/// Was eine Änderung bewirkt hat
pub struct Done {
    pub dug: Dug,
    /// Darin hat sich etwas geändert
    pub area: Area,
    /// Kubikmeter, die fehlen. Negativ: die dazukamen
    pub volume: f32,
}
fn corner(at: At) -> Vec2 {
    Vec2::new(at.0 as f32, at.1 as f32) * EDGE
}
fn piece_at(p: Vec2) -> At {
    let c = (p / EDGE).floor();
    (c.x as i32, c.y as i32)
}
impl Dug {
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    /// Zahl der Stücke
    pub fn len(&self) -> usize {
        self.all.len()
    }
    pub fn bytes(&self) -> usize {
        self.all.len() * size_of::<Piece>()
    }
    fn put(&mut self, at: At, p: Arc<Piece>) {
        (self.lo, self.hi) = ((self.lo.0.min(at.0), self.lo.1.min(at.1)), (self.hi.0.max(at.0), self.hi.1.max(at.1)));
        self.all.insert(at, p);
    }
    /// Stück, Nummer der Ecke darin und wie weit es von ihr zur nächsten ist
    #[inline]
    fn find(&self, p: Vec2) -> Option<(&Piece, usize, Vec2)> {
        let q = p / EDGE;
        let c = q.floor();
        let at = (c.x as i32, c.y as i32);
        if at.0 < self.lo.0 || at.1 < self.lo.1 || at.0 > self.hi.0 || at.1 > self.hi.1 {
            return None;
        }
        let piece = self.all.get(&at)?;
        let u = (q - c) * N as f32;
        let i = u.floor().min(Vec2::splat(N as f32 - 1.0));
        Some((piece, i.y as usize * SIDE + i.x as usize, u - i))
    }
    /// So viele Meter liegt der Boden hier höher als das Land
    #[inline]
    pub fn at(&self, p: Vec2) -> f32 {
        self.find(p).map_or(0.0, |(c, k, f)| mix(|k| c.y[k] as f32, k, f) / MM)
    }
    /// Wie weit das Darunter hier offen liegt, 0 bis 1
    pub fn bare(&self, p: Vec2) -> f32 {
        self.find(p).map_or(0.0, |(c, k, f)| mix(|k| c.bare[k] as f32, k, f) / 255.0)
    }
    /// Beides für ein Gitter, dessen Punkte `cell` auseinander liegen. Auf einem groben zählt das Mittel um den Punkt,
    /// sonst spränge ein Krater je nach Kachel hervor und wäre wieder weg
    pub fn over(&self, p: Vec2, cell: f32) -> [f32; 2] {
        if cell <= STEP * 2.0 {
            return [self.at(p), self.bare(p)];
        }
        if !self.meets(p - cell * 0.5, p + cell * 0.5) {
            return [0.0; 2];
        }
        const K: usize = 4;
        let one = |k: usize| p + (Vec2::new((k % K) as f32 + 0.5, (k / K) as f32 + 0.5) / K as f32 - 0.5) * cell;
        let sum = (0..K * K).map(one).fold([0.0; 2], |s, q| [s[0] + self.at(q), s[1] + self.bare(q)]);
        sum.map(|v| v / (K * K) as f32)
    }
    /// Liegt in diesem Rechteck womöglich etwas Geändertes?
    pub fn meets(&self, lo: Vec2, hi: Vec2) -> bool {
        let (a, b) = (piece_at(lo), piece_at(hi));
        if a.0 > self.hi.0 || a.1 > self.hi.1 || b.0 < self.lo.0 || b.1 < self.lo.1 {
            return false;
        }
        let (a, b) = ((a.0.max(self.lo.0), a.1.max(self.lo.1)), (b.0.min(self.hi.0), b.1.min(self.hi.1)));
        let wide = (b.0 - a.0 + 1) as usize * (b.1 - a.1 + 1) as usize;
        if wide > self.all.len() {
            return self.all.keys().any(|k| k.0 >= a.0 && k.0 <= b.0 && k.1 >= a.1 && k.1 <= b.1);
        }
        (a.0..=b.0).any(|x| (a.1..=b.1).any(|z| self.all.contains_key(&(x, z))))
    }
    /// Rechtecke, in denen `other` anders aussieht
    pub fn changes(&self, other: &Self) -> Vec<Area> {
        let differs = |a: &Self, b: &Self, twice: bool| -> Vec<At> {
            let new = |(at, p): (&At, &Arc<Piece>)| match b.all.get(at) {
                Some(o) => (!twice && !Arc::ptr_eq(p, o)).then_some(*at),
                None => Some(*at),
            };
            a.all.iter().filter_map(new).collect()
        };
        let all = [differs(self, other, false), differs(other, self, true)].concat();
        all.into_iter().map(|at| (corner(at), corner(at) + EDGE)).collect()
    }
    /// Alles Geänderte
    pub fn areas(&self) -> Vec<Area> {
        self.changes(&Self::default())
    }
    /// Graben oder aufschütten. `base`: Höhe des Landes ohne alles Gegrabene, gefragt wird sie nur mit `level`.
    /// `None`: Hier ändert sich nichts
    pub fn dig(&self, d: &Dig, rooms: &Rooms, base: &dyn Fn(Vec2) -> f32) -> Option<Done> {
        let (lo, hi) = (d.at - d.reach(), d.at + d.reach());
        let (a, b) = (piece_at(lo), piece_at(hi));
        let (mut dug, mut volume) = (self.clone(), 0.0);
        let mut area = (Vec2::MAX, Vec2::MIN);
        // Ein Punkt auf dem Rand liegt in zwei Stücken und muss in beiden stehen
        let from = |at: i32, v: f32| (((v - at as f32 * EDGE) / STEP).ceil().max(0.0)) as usize;
        let to = |at: i32, v: f32| (((v - at as f32 * EDGE) / STEP).floor().min(N as f32)) as usize;
        let edge = |v: f32, c: i32| if v == c as f32 * EDGE { c - 1 } else { c };
        for z in edge(lo.y, a.1)..=b.1 {
            for x in edge(lo.x, a.0)..=b.0 {
                let mut new = self.all.get(&(x, z)).map_or(Piece::EMPTY, |p| (**p).clone());
                let mut other = false;
                for j in from(z, lo.y)..=to(z, hi.y) {
                    for i in from(x, lo.x)..=to(x, hi.x) {
                        let (p, k) = (corner((x, z)) + Vec2::new(i as f32, j as f32) * STEP, j * SIDE + i);
                        let was = new.y[k] as f32 / MM;
                        let by = d.change(p, || base(p) + was);
                        if by == 0.0 {
                            continue;
                        }
                        let [low, share] = rooms.at(p);
                        // Was schon tiefer liegt, als man hier darf, kommt davon nicht herauf
                        let now = (was + by * share).clamp((-low).min(was), MOST.max(was));
                        let y = (now * MM).round() as i16;
                        if y == new.y[k] {
                            continue;
                        }
                        // Von ganz unten nach ganz oben sind es mehr, als in 16 Bit passt
                        let by = (y as f32 - new.y[k] as f32) / MM;
                        new.y[k] = y;
                        new.bare[k] = (new.bare[k] as f32 + by.abs() / SKIN * 255.0).ceil().min(255.0) as u8;
                        other = true;
                        area = (area.0.min(p), area.1.max(p));
                        if i < N && j < N {
                            volume -= by * STEP * STEP;
                        }
                    }
                }
                if other {
                    dug.put((x, z), Arc::new(new));
                }
            }
        }
        // Zwischen einem geänderten Punkt und dem nächsten liegt der Boden schräg
        (area.0.x <= area.1.x).then(|| Done { dug, area: (area.0 - STEP, area.1 + STEP), volume })
    }
}
#[inline]
fn mix(v: impl Fn(usize) -> f32, k: usize, f: Vec2) -> f32 {
    let line = |k: usize| v(k) + (v(k + 1) - v(k)) * f.x;
    let (a, b) = (line(k), line(k + SIDE));
    a + (b - a) * f.y
}
