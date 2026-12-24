//! Felder: Millionen unbewegter Kopien weniger Netze, etwa Gras, Steine und Wälder. Sie liegen dicht gepackt auf der
//! Karte, und nur sie sieht nach, welche im Bild sind. Der CPU sind sie bis auf die nahen egal.
mod crowd;
mod far;
mod growth;
mod kinds;
mod laid;
mod meadow;
mod near;
mod patch;
mod run;
mod shelf;
mod store;

pub use crowd::{Crowd, Dress, Gait, MOST_WALKERS, Walker};
pub(crate) use far::uneven;
pub use growth::Growth;
pub use meadow::Sort;
pub(crate) use meadow::{Bed, Soil};
pub use near::Near;
pub(crate) use store::FieldSet;
pub use store::Fields;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3};
use std::sync::atomic::{AtomicU64, Ordering};

/// Kopien je Block: so viele prüft eine Rechengruppe
pub const BLOCK: usize = 64;

/// Eine Kopie. Gegenstück: `Seed` in shaders/fields.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Seed {
    pub pos: [f32; 3],
    pub scale: f32,
    rot: [i16; 4],
    /// Platz in [`Field::models`]
    pub kind: u16,
    variation: u16,
    /// Halbe Farbe und halbe Breite zu je 8 Bit, 0 = unverändert
    paint: u32,
}
impl Seed {
    pub fn new(pos: Vec3, rot: Quat, scale: f32, kind: usize, variation: f32) -> Self {
        Self {
            pos: pos.into(),
            scale,
            rot: rot.normalize().to_array().map(|x| (x * 32767.0).round() as i16),
            kind: kind as u16,
            variation: (variation.clamp(0.0, 1.0) * 65535.0).round() as u16,
            paint: 0,
        }
    }
    /// Eigene Farbe und Breite im Verhältnis zur Höhe, beides bis 2
    pub fn painted(mut self, tint: [f32; 3], girth: f32) -> Self {
        self.paint = crate::view::rgba(tint.map(|x| x * 0.5), girth.max(0.01) * 0.5);
        self
    }
    /// Farbe mit Stärke, wie in einer Zeile der Instanztabelle
    pub fn tint(&self) -> [f32; 4] {
        let [r, g, b, _] = self.paint.to_le_bytes().map(|x| x as f32 / 127.5);
        if self.paint == 0 { [1.0, 1.0, 1.0, 0.0] } else { [r, g, b, 1.0] }
    }
    pub fn girth(&self) -> f32 {
        if self.paint == 0 { 1.0 } else { (self.paint >> 24) as f32 / 127.5 }
    }
    /// Größte Ausdehnung im Verhältnis zum Modell
    pub fn stretch(&self) -> f32 {
        self.scale.abs() * self.girth().max(1.0)
    }
    pub fn variation(&self) -> f32 {
        self.variation as f32 / 65535.0
    }
    pub fn xform(&self) -> Mat4 {
        let q = Quat::from_array(self.rot.map(|x| x as f32 / 32767.0)).normalize();
        let g = self.girth();
        Mat4::from_scale_rotation_translation(Vec3::new(g, 1.0, g) * self.scale, q, self.pos.into())
    }
}

/// Aussehen aller Kopien eines Felds
#[derive(Clone, Debug, Default)]
pub struct Looks {
    pub models: Vec<String>,
    /// Schneeauflage bei mittlerer `variation`
    pub snow: f32,
    /// Bis hierhin lichtet sich der Bestand, 0 = überall
    pub far: f32,
    pub wind: bool,
    /// Auch für Strahlen da
    pub rt: bool,
}
#[derive(Clone)]
pub struct Field {
    /// Eindeutig, so lange das Programm läuft
    pub key: u64,
    pub looks: Looks,
    /// Nach Orten sortiert
    pub seeds: Vec<Seed>,
    /// Kugel um je [`BLOCK`] Kopien
    pub blocks: Vec<[f32; 4]>,
    /// Größte Kopie darin, auch verborgene
    most: Vec<f32>,
    /// Zählt mit, wenn Kopien verschwinden oder wiederkommen, und merkt sich deren Blöcke
    pub version: u64,
    changes: Vec<(u64, Vec<u32>)>,
}
impl Field {
    /// `sizes`: Halbmesser jedes Modells um seinen Ursprung
    pub fn new(looks: Looks, mut seeds: Vec<Seed>, sizes: &[f32]) -> Self {
        by_place(&mut seeds);
        let blocks = seeds.chunks(BLOCK).map(|s| ball(s, sizes)).collect();
        let most = seeds.chunks(BLOCK).map(largest).collect();
        Self { key: next(), looks, seeds, blocks, most, version: 0, changes: vec![] }
    }
    /// Dasselbe Feld an einem anderen Ort
    pub fn moved(&self, by: Vec3) -> Self {
        let mut f = Self { key: next(), ..self.clone() };
        let add = |p: &mut [f32]| p.iter_mut().zip(by.to_array()).for_each(|(a, b)| *a += b);
        f.seeds.iter_mut().for_each(|s| add(&mut s.pos));
        f.blocks.iter_mut().for_each(|b| add(&mut b[..3]));
        f
    }
    /// Diese Kopien verschwinden oder kommen wieder. Verborgene haben eine negative Größe
    pub fn show(&mut self, which: &[(u32, bool)]) {
        if which.is_empty() {
            return;
        }
        for (k, on) in which {
            let s = &mut self.seeds[*k as usize].scale;
            *s = if *on { s.abs() } else { -s.abs() };
        }
        let mut blocks: Vec<u32> = which.iter().map(|w| w.0 / BLOCK as u32).collect();
        blocks.sort_unstable();
        blocks.dedup();
        self.version += 1;
        self.changes.push((self.version, blocks));
        if self.changes.len() > 32 {
            self.changes.remove(0);
        }
    }
    /// Blöcke, die seit dieser Fassung anders sind. `None`: So weit reicht das Gedächtnis nicht
    pub(crate) fn since(&self, version: u64) -> Option<Vec<u32>> {
        if version > self.version {
            return None;
        }
        let new = self.changes.iter().filter(|c| c.0 > version);
        if (new.clone().count() as u64) < self.version - version {
            return None;
        }
        let mut all: Vec<u32> = new.flat_map(|c| c.1.iter().copied()).collect();
        all.sort_unstable();
        all.dedup();
        Some(all)
    }
    /// Abstand zum nächsten Block
    pub fn distance(&self, p: Vec3) -> f32 {
        let d = |b: &[f32; 4]| p.distance(Vec3::from_slice(b)) - b[3];
        self.blocks.iter().map(d).fold(f32::MAX, f32::min)
    }
}

/// Kugel um einige Kopien. `sizes`: Halbmesser jedes Modells um seinen Ursprung
fn ball(s: &[Seed], sizes: &[f32]) -> [f32; 4] {
    let (lo, hi) = s.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), s| (l.min(s.pos.into()), h.max(s.pos.into())));
    let c = (lo + hi) * 0.5;
    let far = |s: &Seed| c.distance(s.pos.into()) + sizes[s.kind as usize] * s.stretch();
    let r = s.iter().map(far).fold(0.0, f32::max);
    [c.x, c.y, c.z, r * 1.0001]
}
/// Größte Kopie darunter, auch verborgene
fn largest(s: &[Seed]) -> f32 {
    s.iter().map(Seed::stretch).fold(0.0, f32::max)
}
fn next() -> u64 {
    static KEYS: AtomicU64 = AtomicU64::new(1);
    KEYS.fetch_add(1, Ordering::Relaxed)
}
/// Rekursiv halbieren, immer quer zur längsten Seite und an einer Blockgrenze: So sind alle Blöcke voll und kompakt
pub(crate) fn by_place(s: &mut [Seed]) {
    if s.len() <= BLOCK {
        return;
    }
    let (lo, hi) = s.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), s| (l.min(s.pos.into()), h.max(s.pos.into())));
    let d = hi - lo;
    let k = if d.x >= d.y && d.x >= d.z {
        0
    } else if d.z >= d.y {
        2
    } else {
        1
    };
    let m = (s.len() / BLOCK).div_ceil(2) * BLOCK;
    let m = if m >= s.len() { s.len() / 2 / BLOCK * BLOCK } else { m }.max(BLOCK);
    s.select_nth_unstable_by(m, |a, b| a.pos[k].total_cmp(&b.pos[k]));
    let (l, r) = s.split_at_mut(m);
    if l.len() > 4096 {
        rayon::join(|| by_place(l), || by_place(r));
    } else {
        by_place(l);
        by_place(r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_hold_everything_and_stay_small() {
        let at = |i: usize| Vec3::new((i * 7919 % 1000) as f32, 0.0, (i * 104_729 % 997) as f32);
        let seeds = (0..10_000).map(|i| Seed::new(at(i), Quat::from_rotation_y(i as f32), 1.0, 0, 0.5)).collect();
        let f = Field::new(Looks::default(), seeds, &[2.0]);
        assert_eq!((f.seeds.len(), f.blocks.len()), (10_000, 157));
        for (b, s) in f.blocks.iter().zip(f.seeds.chunks(BLOCK)) {
            assert!(s.iter().all(|s| Vec3::from_slice(b).distance(s.pos.into()) + 2.0 <= b[3] * 1.001));
            assert!(b[3] < 120.0, "{b:?}");
        }
    }
    #[test]
    fn hidden_copies_come_back_and_only_their_blocks_travel() {
        let seeds = (0..300).map(|i| Seed::new(Vec3::X * i as f32, Quat::IDENTITY, 2.0, 0, 0.5)).collect();
        let mut f = Field::new(Looks::default(), seeds, &[1.0]);
        f.show(&[(3, false), (5, false), (200, false)]);
        f.show(&[(3, true)]);
        assert_eq!((f.seeds[3].scale, f.seeds[5].scale), (2.0, -2.0));
        assert_eq!((f.since(0), f.since(1), f.since(2)), (Some(vec![0, 3]), Some(vec![0]), Some(vec![])));
        // Ein jüngerer Stand als dieser: Was sich dazwischen tat, weiß dieses Feld nicht
        assert_eq!((f.since(3), f.most.clone()), (None, vec![2.0; 5]));
        (0..40).for_each(|_| f.show(&[(1, true)]));
        assert_eq!(f.since(2), None);
    }
    #[test]
    fn a_seed_keeps_its_place() {
        let (p, q) = (Vec3::new(1.0, 2.0, 3.0), Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.2));
        let m = Seed::new(p, q, 1.5, 3, 0.25).xform();
        let n = Mat4::from_scale_rotation_translation(Vec3::splat(1.5), q, p);
        assert!(m.abs_diff_eq(n, 2e-4));
        let s = Seed::new(p, q, 1.5, 3, 0.25).painted([1.0, 0.5, 3.0], 1.2);
        assert!((s.girth() - 1.2).abs() < 0.005 && (s.stretch() - 1.8).abs() < 0.01);
        let [r, g, b, a] = s.tint();
        assert!((r - 1.0).abs() < 0.005 && (g - 0.5).abs() < 0.005 && b == 2.0 && a == 1.0);
    }
}
