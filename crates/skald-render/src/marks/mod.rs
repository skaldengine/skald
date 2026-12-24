//! Gedächtnis für Abdrücke von Füßen, Rädern und Losem: Die Karte der Spuren reicht nur um die Kamera, siehe
//! `frame/tracks/map.rs`. Wer später wieder vorbeikommt, findet sie hier, so weit sie sich inzwischen gefüllt haben.
mod pack;

use crate::Stamp;
use glam::Vec2;
use std::collections::{BTreeMap, VecDeque};

/// So schnell schneien Spuren zu, in Metern je Sekunde bei `snowfall` 1
pub const SNOWS: f32 = 0.0006;
/// Kante eines Felds in Metern, und so viele Abdrücke bleiben darin. Mehr sieht niemand auseinander
const EDGE: f32 = 8.0;
const CELL: usize = 512;
/// So viele bleiben überhaupt, rund 3 MB. Darüber geht, wo am längsten niemand war
const MOST: usize = 1 << 16;
/// So viele kommen höchstens auf einmal zurück auf die Karte, die nächsten zuerst
const BACK: usize = 1 << 14;
/// Flacher sieht man es nicht mehr, in Metern
const LEAST: f32 = 0.002;
/// So weit reicht ein Abdruck mit seinem Wall, als Vielfaches seines größeren Halbmessers. Wie in shaders/trail.slang
const WALL: f32 = 2.4;

pub type Area = (Vec2, Vec2);

#[derive(Clone, Copy, Debug)]
struct Mark {
    s: Stamp,
    /// Meter je Sekunde, um die sich dieser Boden wieder füllt
    heal: f32,
    /// Stand der Uhr und des gefallenen Schnees, als er entstand
    time: f32,
    snow: f32,
}
#[derive(Default)]
pub struct Marks {
    cells: BTreeMap<(i32, i32), VecDeque<Mark>>,
    count: usize,
    /// Halbmesser des größten
    reach: f32,
    time: f64,
    /// Meter Schnee, die seit Beginn in Spuren gefallen sind
    snow: f64,
}
/// Halbmesser des Kreises um alles, was ein Abdruck ändert
pub(crate) fn radius(s: &Stamp) -> f32 {
    s.len.max(s.width) * WALL
}
fn cell(p: Vec2) -> (i32, i32) {
    let c = (p / EDGE).floor();
    (c.x as i32, c.y as i32)
}
/// Bleibt vom alten nichts zu sehen, wenn der neue darauf liegt?
fn covers(new: &Stamp, old: &Stamp) -> bool {
    let near = Vec2::from(new.pos).distance(old.pos.into()) < 0.4 * new.len.min(new.width);
    near && old.len <= new.len * 1.1 && old.width <= new.width * 1.1 && old.depth <= new.depth * 1.05
}
impl Marks {
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    pub fn len(&self) -> usize {
        self.count
    }
    /// Ein Bild später
    pub fn pass(&mut self, dt: f32, snowfall: f32) {
        self.time += dt as f64;
        self.snow += (dt * snowfall * SNOWS) as f64;
    }
    /// `heal`: so schnell füllt er sich wieder, in Metern je Sekunde, ohne den Schnee
    pub fn press(&mut self, s: Stamp, heal: f32) {
        let (p, r) = (Vec2::from(s.pos), radius(&s));
        if s.depth <= LEAST || !p.is_finite() || !r.is_finite() {
            return;
        }
        // Was größer ist als ein Feld, kommt am Rand der Karte etwas zu spät
        self.reach = self.reach.max(r.min(EDGE));
        let new = Mark { s, heal, time: self.time as f32, snow: self.snow as f32 };
        let list = self.cells.entry(cell(p)).or_default();
        let before = list.len();
        list.retain(|m| !covers(&s, &m.s));
        if list.len() >= CELL {
            list.pop_front();
        }
        list.push_back(new);
        self.count = self.count + list.len() - before;
        if self.count > MOST {
            self.forget();
        }
    }
    /// Felder, in denen am längsten nichts dazukam, bis wieder etwas Platz ist
    fn forget(&mut self) {
        let mut all: Vec<_> = self.cells.iter().map(|(k, l)| (l.back().map_or(0.0, |m| m.time), *k)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in all {
            if self.count <= MOST / 10 * 9 {
                return;
            }
            self.count -= self.cells.remove(&k).map_or(0, |l| l.len());
        }
    }
    /// Was davon jetzt noch zu sehen ist
    fn left(&self, m: &Mark) -> Option<Stamp> {
        let healed = self.snow as f32 - m.snow + m.heal * (self.time as f32 - m.time);
        let depth = m.s.depth - healed;
        (depth > LEAST).then(|| Stamp { depth, pack: (m.s.pack - healed * 0.5).max(0.0), ..m.s })
    }
    /// Alles, was in `now` reicht, aber nicht ganz in `old` liegt: Dort steht es schon
    pub(crate) fn inside(&self, now: Area, old: Option<Area>) -> Vec<Stamp> {
        let mut out = vec![];
        if self.is_empty() {
            return out;
        }
        let known = |lo: Vec2, hi: Vec2| old.is_some_and(|o| lo.cmpge(o.0).all() && hi.cmple(o.1).all());
        let (a, b) = (cell(now.0 - self.reach), cell(now.1 + self.reach));
        for x in a.0..=b.0 {
            for list in (a.1..=b.1).filter_map(|z| {
                let lo = Vec2::new(x as f32, z as f32) * EDGE;
                self.cells.get(&(x, z)).filter(|_| !known(lo - self.reach, lo + EDGE + self.reach))
            }) {
                out.extend(list.iter().filter_map(|m| {
                    let (p, r) = (Vec2::from(m.s.pos), radius(&m.s));
                    let there = (p + r).cmpge(now.0).all() && (p - r).cmple(now.1).all();
                    if there && !known(p - r, p + r) { self.left(m) } else { None }
                }));
            }
        }
        if out.len() > BACK {
            let mid = (now.0 + now.1) * 0.5;
            let far = |s: &Stamp| mid.distance_squared(s.pos.into());
            out.select_nth_unstable_by(BACK, |a, b| far(a).total_cmp(&far(b)));
            out.truncate(BACK);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn step(x: f32, z: f32) -> Stamp {
        Stamp { pos: [x, z], dir: [1.0, 0.0], len: 0.3, width: 0.12, depth: 0.1, pack: 0.9 }
    }
    fn around(p: Vec2) -> Area {
        (p - 24.0, p + 24.0)
    }
    #[test]
    fn who_comes_back_finds_the_way() {
        let mut m = Marks::default();
        (0..200).for_each(|k| m.press(step(k as f32, 0.2), 0.0));
        assert_eq!(m.len(), 200);
        let all = m.inside(around(Vec2::new(100.0, 0.0)), None);
        assert!((48..=52).contains(&all.len()), "{}", all.len());
        // Zwei Meter weiter fehlt nur, was am neuen Rand liegt
        let new = m.inside(around(Vec2::new(102.0, 0.0)), Some(around(Vec2::new(100.0, 0.0))));
        assert!((2..=5).contains(&new.len()) && new.iter().all(|s| s.pos[0] > 122.0), "{new:?}");
        assert!(m.inside(around(Vec2::new(0.0, 90.0)), None).is_empty());
    }
    #[test]
    fn tracks_fill_with_time_and_with_snow() {
        let mut m = Marks::default();
        m.press(step(0.0, 0.0), 0.01);
        m.press(step(3.0, 0.0), 0.0);
        m.pass(5.0, 0.0);
        let of = |m: &Marks, x: f32| m.inside(around(Vec2::ZERO), None).into_iter().find(|s| s.pos[0] == x);
        assert!((of(&m, 0.0).unwrap().depth - 0.05).abs() < 1e-4);
        assert_eq!(of(&m, 3.0).unwrap().depth, 0.1);
        m.pass(6.0, 0.0);
        assert!(of(&m, 0.0).is_none() && of(&m, 3.0).is_some());
        m.pass(200.0, 1.0);
        assert!(of(&m, 3.0).is_none(), "snowed in");
    }
    #[test]
    fn walking_in_circles_does_not_fill_the_memory() {
        let mut m = Marks::default();
        (0..5000).for_each(|k| m.press(step((k % 7) as f32 * 0.5, 0.0), 0.0));
        assert_eq!(m.len(), 7);
        for k in 0..MOST * 2 {
            m.press(step((k % 1000) as f32 * 0.5, (k / 1000) as f32 * 0.5 + 10.0), 0.0);
            m.pass(0.01, 0.0);
        }
        assert!(m.len() <= MOST && m.len() > MOST / 2, "{}", m.len());
        assert!(m.inside(around(Vec2::ZERO), None).iter().all(|s| s.pos[1] > 5.0), "the oldest go first");
    }
}
