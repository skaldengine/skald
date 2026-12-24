//! Eine Aufnahme: Haltungen in festem Takt, der Weg am Boden, wann welcher Fuß steht, und Marken.
use super::{BonePose, Hands, SLOTS, Skeleton, Things, bits};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Stelle am Boden und Blickrichtung im Bogenmaß
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub pos: Vec3,
    pub yaw: f32,
}
impl Spot {
    #[inline]
    pub fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }
    /// `o`, von hier aus gesehen, in der Welt
    #[inline]
    pub fn then(&self, o: Spot) -> Spot {
        Spot { pos: self.pos + self.turn() * o.pos, yaw: self.yaw + o.yaw }
    }
    /// Wo `o` liegt, von hier aus gesehen
    #[inline]
    pub fn to(&self, o: Spot) -> Spot {
        Spot { pos: self.turn().inverse() * (o.pos - self.pos), yaw: o.yaw - self.yaw }
    }
    #[inline]
    pub fn lerp(&self, o: Spot, t: f32) -> Spot {
        Spot { pos: self.pos.lerp(o.pos, t), yaw: self.yaw + (o.yaw - self.yaw) * t }
    }
}
/// Benannter Zeitpunkt
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Mark {
    pub t: f32,
    pub name: String,
}

/// Ungepackt, wie der Import sie baut
#[derive(Clone, Debug, Default)]
pub struct RawTake {
    pub name: String,
    /// Bilder je Sekunde
    pub rate: f32,
    /// Läuft im Kreis: das letzte Bild ist wieder das erste
    pub looped: bool,
    /// Haltung vom Weg aus gesehen
    pub poses: Vec<BonePose>,
    pub way: Vec<Spot>,
    /// Steht der linke, der rechte Fuß?
    pub down: Vec<[bool; 2]>,
    pub marks: Vec<Mark>,
    /// Woher sie stammt, mit Lizenz
    pub source: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Take {
    pub name: String,
    pub rate: f32,
    pub looped: bool,
    pub marks: Vec<Mark>,
    pub source: String,
    /// Zahl der Zeitpunkte
    pub frames: usize,
    pub(super) bones: usize,
    /// Hinter den Knochen stehen einzelne Finger
    #[serde(default)]
    pub(super) fingers: bool,
    /// Führt sie die Waffe, die Scheide?
    #[serde(default)]
    pub(super) things: [bool; 2],
    #[serde(skip)]
    pub(super) way: Vec<[f32; 3]>,
    /// Lage der Dinge je Zeitpunkt, leer ohne sie
    #[serde(skip)]
    pub(super) places: Vec<[f32; 14]>,
    #[serde(skip)]
    pub(super) down: Vec<u8>,
    /// Anfang jedes Blocks in `data`
    #[serde(skip)]
    pub(super) blocks: Vec<u32>,
    #[serde(skip)]
    pub(super) data: Vec<u8>,
}

/// Alle Drehungen einer Haltung hintereinander
fn all(p: &BonePose, fingers: bool) -> Vec<Quat> {
    let more = if fingers { &p.hands.rot[..] } else { &[] };
    p.rot.iter().chain(more).copied().collect()
}
impl Take {
    /// `most`: größter erlaubter Fehler je Knochen in Metern, gemessen am äußersten Punkt, der an ihm hängt
    pub fn pack(r: &RawTake, s: &Skeleton, most: f32) -> Result<Self> {
        let n = r.poses.len();
        ensure!(n > 1, "'{}' needs at least two frames", r.name);
        ensure!(r.way.len() == n && r.down.len() == n, "'{}': incomplete tracks", r.name);
        let good = |p: &BonePose| p.rot.len() == s.len() && p.root.is_finite() && p.rot.iter().all(|q| q.is_finite());
        ensure!(r.poses.iter().all(good), "'{}' contains invalid numbers", r.name);
        let fingers = r.poses.iter().all(|p| p.hands.rot.len() == SLOTS);
        let things = [0, 1].map(|k| r.poses.iter().all(|p| p.things.known[k] >= 1.0));
        let mut lever = s.lever();
        if fingers {
            lever.extend(Hands::lever());
        }
        let (mut blocks, mut data) = (vec![], vec![]);
        for a in (0..n - 1).step_by(bits::BLOCK) {
            let p = &r.poses[a..(a + bits::BLOCK + 1).min(n)];
            let root: Vec<Vec3> = p.iter().map(|p| p.root).collect();
            let rot: Vec<Vec<Quat>> = p.iter().map(|p| all(p, fingers)).collect();
            blocks.push(data.len() as u32);
            data.extend(bits::pack(&root, &rot, &lever, most));
        }
        // Der Leser holt immer vier Bytes auf einmal
        data.extend([0; 4]);
        Ok(Self {
            name: r.name.clone(),
            rate: r.rate,
            looped: r.looped,
            marks: r.marks.clone(),
            source: r.source.clone(),
            frames: n,
            bones: s.len(),
            fingers,
            things,
            places: if things == [false; 2] { vec![] } else { r.poses.iter().map(|p| p.things.save()).collect() },
            way: r.way.iter().map(|w| [w.pos.x, w.pos.z, w.yaw]).collect(),
            down: r.down.iter().map(|d| d[0] as u8 | (d[1] as u8) << 1).collect(),
            blocks,
            data,
        })
    }
    /// Wieder auspacken, um sie zu bearbeiten
    pub fn unpack(&self, r: std::ops::Range<usize>) -> RawTake {
        let pose = |i: usize| {
            let mut p = BonePose::default();
            self.frame(i, 0.0, &mut p);
            p
        };
        let from = r.start as f32 / self.rate;
        let marks = self.marks.iter().map(|m| Mark { t: m.t - from, name: m.name.clone() });
        RawTake {
            name: self.name.clone(),
            rate: self.rate,
            looped: self.looped,
            poses: r.clone().map(pose).collect(),
            way: r.clone().map(|i| self.spot(i)).collect(),
            down: r.map(|i| [0, 1].map(|k| self.down(i, k))).collect(),
            marks: marks.filter(|m| m.t >= 0.0).collect(),
            source: self.source.clone(),
        }
    }
    /// Sekunden
    pub fn len(&self) -> f32 {
        (self.frames - 1) as f32 / self.rate
    }
    pub fn is_empty(&self) -> bool {
        self.frames < 2
    }
    /// Gepackte Größe in Bytes
    pub fn bytes(&self) -> usize {
        self.data.len() + self.blocks.len() * 4 + self.way.len() * 12 + self.places.len() * 56 + self.down.len()
    }
    /// Spuren von Drehungen in jedem Block
    pub(super) fn lanes(&self) -> usize {
        self.bones + if self.fingers { SLOTS } else { 0 }
    }
    /// Prüfsumme des Inhalts, für alles, was aus der Aufnahme gerechnet und aufgehoben wird
    pub fn stamp(&self) -> u64 {
        let way = self.way.iter().flatten().flat_map(|x| x.to_le_bytes());
        let all = self.data.iter().chain(&self.down).copied().chain(way);
        let places = self.places.iter().flatten().flat_map(|x| x.to_le_bytes());
        all.chain(places).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
    }
    /// Zeitpunkt und Anteil zum nächsten. Im Kreis geht es von vorne weiter.
    #[inline]
    fn at(&self, t: f32) -> (usize, f32) {
        let len = self.len();
        let t = if self.looped { t.rem_euclid(len) } else { t.clamp(0.0, len) };
        let x = t * self.rate;
        let i = (x as usize).min(self.frames - 2);
        (i, (x - i as f32).clamp(0.0, 1.0))
    }
    pub fn sample(&self, t: f32, out: &mut BonePose) {
        let (i, u) = self.at(t);
        self.frame(i, u, out);
    }
    /// Zeitpunkt `i`, um den Anteil `u` zum nächsten hin
    #[inline]
    pub fn frame(&self, i: usize, u: f32, out: &mut BonePose) {
        let i = i.min(self.frames - 1);
        let k = (i / bits::BLOCK).min(self.blocks.len() - 1);
        let n = (self.frames - k * bits::BLOCK).min(bits::BLOCK + 1);
        out.rot.resize(self.lanes(), Quat::IDENTITY);
        bits::unpack(&self.data[self.blocks[k] as usize..], i - k * bits::BLOCK, n, u, &mut out.root, &mut out.rot);
        out.hands.rot.clear();
        out.hands.known = [if self.fingers { 1.0 } else { 0.0 }; 2];
        out.hands.rot.extend(out.rot.drain(self.bones..));
        out.things = Things::default();
        if let Some(a) = self.places.get(i) {
            out.things = Things::load(a, self.things);
            let b = self.places.get(i + 1).filter(|_| u > 0.0).map(|b| Things::load(b, self.things));
            b.iter().for_each(|b| out.things.blend(b, [u; 2]));
        }
    }
    /// Stelle am Boden im Zeitpunkt `i`
    #[inline]
    pub fn spot(&self, i: usize) -> Spot {
        let [x, z, yaw] = self.way[i.min(self.frames - 1)];
        Spot { pos: Vec3::new(x, 0.0, z), yaw }
    }
    /// Stelle am Boden zur Zeit `t`. Im Kreis geht der Weg Runde für Runde weiter.
    pub fn spot_at(&self, t: f32) -> Spot {
        let (i, u) = self.at(t);
        let s = self.spot(i).lerp(self.spot(i + 1), u);
        if !self.looped {
            return s;
        }
        let (first, last) = (self.spot(0), self.spot(self.frames - 1));
        let lap = first.to(last);
        let n = (t / self.len()).floor() as i32;
        let mut at = first;
        for _ in 0..n.abs().min(64) {
            at = if n > 0 { at.then(lap) } else { at.then(Spot::to(&lap, Spot::default())) };
        }
        at.then(first.to(s))
    }
    /// Weg von `a` bis `b`, gesehen von der Stelle zur Zeit `a`
    pub fn travel(&self, a: f32, b: f32) -> Spot {
        // Im Kreis nahe am Anfang rechnen, sonst wächst der Fehler mit jeder Runde
        let base = if self.looped { (a / self.len()).floor() * self.len() } else { 0.0 };
        self.spot_at(a - base).to(self.spot_at(b - base))
    }
    /// Steht Fuß `k` im Zeitpunkt `i`?
    #[inline]
    pub fn down(&self, i: usize, k: usize) -> bool {
        self.down[i.min(self.frames - 1)] >> k & 1 == 1
    }
    /// Zeitpunkt `i + by`, im Kreis von vorne weiter. `None` hinter dem Ende
    #[inline]
    fn ahead(&self, i: usize, by: isize) -> Option<usize> {
        let n = i as isize + by;
        let last = self.frames as isize - 1;
        if self.looped { Some(n.rem_euclid(last) as usize) } else { (0..=last).contains(&n).then_some(n as usize) }
    }
    /// Sekunden, seit Fuß `k` in der Luft ist, und bis er wieder steht. `None`, solange er steht
    pub fn swing(&self, t: f32, k: usize) -> Option<(f32, f32)> {
        let (i, u) = self.at(t);
        let i = i + (u > 0.5) as usize;
        if self.down(i, k) {
            return None;
        }
        let far = (self.rate * 1.2) as isize;
        let until = |s: isize| {
            (1..far).find(|n| self.ahead(i, n * s).is_none_or(|j| self.down(j, k))).unwrap_or(far) as f32 / self.rate
        };
        Some((until(-1), until(1)))
    }
}
