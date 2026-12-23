//! Wohin eine Figur zu Fuß kommt: das Gelände in Zellen, von einem Startpunkt aus geflutet. Es gelten dieselben Regeln
//! wie im Spiel: Stufenhöhe, Steigung, Wände, Decken.
use super::space::Space;
use glam::Vec3;
use skald_core::{
    phys::{Build, Footing},
    world::{Char, World},
};
use std::collections::{HashMap, VecDeque};

/// Kantenlänge einer Zelle in Metern
pub const CELL: f32 = 0.5;
/// So tief springt eine Figur ohne Weiteres hinab
const DROP: f32 = 3.0;

/// Wer da geht
#[derive(Clone, Copy)]
pub struct Walker {
    build: Build,
    step: f32,
    /// Kleinstes Hoch der Normale, das noch Boden ist
    flat: f32,
}
impl Default for Walker {
    /// Ein Mensch, falls die Szene keinen Helden hat
    fn default() -> Self {
        Self {
            build: Build { id: 0, radius: 0.3, height: 1.8, foot: 0.37 },
            step: 0.35,
            flat: 50f32.to_radians().cos(),
        }
    }
}
impl Walker {
    pub fn of(id: u32, c: &Char, scale: f32) -> Self {
        Self { build: c.build(id, scale), step: c.step(scale), flat: c.desc.slope.to_radians().cos() }
    }
}

impl Walker {
    /// Die nächste Stelle bei `p`, an der er stehen kann: neben einer Säule, wenn `p` in ihr liegt
    pub fn beside(&self, w: &World, p: Vec3) -> Vec3 {
        let f = w.phys.footing(w.height.as_deref(), self.build.id);
        let ring =
            |k: i32| (0..k * 8).map(move |i| (k as f32 * 0.4, i as f32 / (k * 8) as f32 * std::f32::consts::TAU));
        let all = (1..=12).flat_map(ring).map(|(r, a)| p + Vec3::new(a.cos(), 0.0, a.sin()) * r);
        let on = |q: Vec3| q.with_y(f.top(q.x, q.z, p.y + self.step, 1e3).y);
        let fits = |q: &Vec3| w.phys.fits(&self.build, *q);
        std::iter::once(p).chain(all).map(on).find(fits).unwrap_or(p)
    }
}

type Key = (i32, i32);
pub struct Walk {
    /// Erreichte Zellen: Höhe und Weg bis dorthin in Metern
    pub cells: HashMap<Key, (f32, f32)>,
    pub start: Vec3,
    far: f32,
}

impl Walk {
    /// Von `start` aus alles im Umkreis `far`
    pub fn new(w: &World, who: Walker, start: Vec3, far: f32) -> Self {
        let f = w.phys.footing(w.height.as_deref(), who.build.id);
        let y = f.top(start.x, start.z, start.y + who.step, 1e3).y;
        let mut out = Self { cells: HashMap::new(), start: start.with_y(y), far };
        let mut open = VecDeque::from([(0, 0)]);
        out.cells.insert((0, 0), (y, 0.0));
        while let Some(k) = open.pop_front() {
            let (y, way) = out.cells[&k];
            let from = out.place(k).with_y(y);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let next = (k.0 + dx, k.1 + dz);
                let to = out.place(next);
                if out.cells.contains_key(&next) || (to - out.start).with_y(0.0).length() > far {
                    continue;
                }
                if let Some(y) = go(w, &f, &who, from, to) {
                    out.cells.insert(next, (y, way + CELL * ((dx * dx + dz * dz) as f32).sqrt()));
                    open.push_back(next);
                }
            }
        }
        out
    }
    fn place(&self, k: Key) -> Vec3 {
        self.start + Vec3::new(k.0 as f32, 0.0, k.1 as f32) * CELL
    }
    fn key(&self, p: Vec3) -> Key {
        let d = (p - self.start) / CELL;
        (d.x.round() as i32, d.z.round() as i32)
    }
    /// Kommt man bis auf `near` Meter an `p` heran? `None`: `p` liegt außerhalb des untersuchten Umkreises
    pub fn reaches(&self, p: Vec3, near: f32) -> Option<bool> {
        if (p - self.start).with_y(0.0).length() > self.far - near {
            return None;
        }
        let (k, r) = (self.key(p), (near / CELL).ceil() as i32);
        let hit = |c: Key| {
            let there = self.cells.get(&c).map(|v| self.place(c).with_y(v.0));
            there.is_some_and(|q| (q - p).with_y(0.0).length() <= near && (q.y - p.y).abs() < 1.5 + near * 0.3)
        };
        Some((-r..=r).any(|x| (-r..=r).any(|z| hit((k.0 + x, k.1 + z)))))
    }
    /// Begehbare Fläche in Quadratmetern
    pub fn area(&self) -> f32 {
        self.cells.len() as f32 * CELL * CELL
    }
    /// Weiteste erreichte Stelle in acht Richtungen, `yaw` im Bogenmaß ist vorn: Entfernung in Luftlinie
    pub fn ways(&self, yaw: f32) -> [f32; 8] {
        let mut out = [0.0f32; 8];
        for k in self.cells.keys().filter(|k| **k != (0, 0)) {
            let d = self.place(*k) - self.start;
            // Vorn ist −z, positive Winkel gehen nach rechts
            let a = (d.x.atan2(-d.z) + yaw).rem_euclid(std::f32::consts::TAU);
            let i = (a / std::f32::consts::FRAC_PI_4).round() as usize % 8;
            out[i] = out[i].max((d.x * d.x + d.z * d.z).sqrt());
        }
        out
    }
    /// Größte Kreise auf begehbarem Boden, in denen nichts steht: Mitte und Radius
    pub fn empty(&self, s: &Space, n: usize) -> Vec<(Vec3, f32)> {
        let free = |k: &Key, y: f32| {
            let p = self.place(*k).with_y(y);
            s.ray(p + Vec3::Y * 2.2, Vec3::NEG_Y, 2.0, |_| false).is_none()
        };
        // Abstand in Zellen zur nächsten, die fehlt oder belegt ist
        let mut dist: HashMap<Key, u32> = HashMap::new();
        let open: HashMap<Key, f32> = self.cells.iter().map(|(k, v)| (*k, v.0)).filter(|(k, y)| free(k, *y)).collect();
        let mut edge: Vec<Key> = open.keys().copied().filter(|k| around(*k).any(|n| !open.contains_key(&n))).collect();
        edge.sort_unstable();
        dist.extend(edge.iter().map(|k| (*k, 1)));
        let mut line = VecDeque::from(edge);
        while let Some(k) = line.pop_front() {
            let d = dist[&k];
            for n in around(k).filter(|n| open.contains_key(n)) {
                dist.entry(n).or_insert_with(|| {
                    line.push_back(n);
                    d + 1
                });
            }
        }
        let mut all: Vec<_> = dist.into_iter().collect();
        all.sort_by_key(|(k, d)| (std::cmp::Reverse(*d), k.0.abs() + k.1.abs(), *k));
        let mut out: Vec<(Vec3, f32)> = vec![];
        for (k, d) in all {
            // Ein Wegstück mit vier Nachbarn misst Schritte, in der Diagonale ist der Kreis kleiner
            let (p, r) = (self.place(k).with_y(open[&k]), d as f32 * CELL * 0.75);
            if out.len() < n && r >= 1.5 && out.iter().all(|(q, s)| p.distance(*q) > r + s) {
                out.push((p, r));
            }
        }
        out
    }
}
fn around(k: Key) -> impl Iterator<Item = Key> {
    [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(move |(x, z)| (k.0 + x, k.1 + z))
}
/// Ein Schritt von Zelle zu Zelle. Höhe am Ziel, falls er gelingt
fn go(w: &World, f: &Footing, who: &Walker, from: Vec3, to: Vec3) -> Option<f32> {
    const PARTS: u32 = 4;
    let mut y = from.y;
    for i in 1..=PARTS {
        let p = from.lerp(to, i as f32 / PARTS as f32);
        let g = f.top(p.x, p.z, y + who.step, who.step + DROP);
        // Steiler Boden trägt nur, wenn er die Kante einer Stufe ist
        let steep = g.normal.y < who.flat && g.y > y && (g.entity == 0 || g.y - from.y > who.step);
        if g.y - y > who.step + 0.01 || y - g.y > DROP || steep {
            return None;
        }
        y = g.y;
    }
    let feet = to.with_y(y);
    let at = w.phys.slide(&who.build, from, (feet - from).with_y(0.0));
    ((at - feet).with_y(0.0).length() < 0.12 && w.phys.fits(&who.build, feet)).then_some(y)
}
