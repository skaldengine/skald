//! Ein Textursatz so klein, dass er aus der Ferne reicht: Farbe, Verdeckung, Rauheit, Metall und Maske in einem.
use crate::{room::with_room, texture::Plane};
use anyhow::{Result, ensure};
use glam::Vec2;
use std::path::Path;

/// Kante der feinsten Stufe
const EDGE: usize = 128;
/// So viele Bytes je Bildpunkt braucht das Verkleinern: ein Bild und seine Stufen
const NEEDS: u64 = 40;
/// Anfang der Datei, dahinter Breite und Höhe
const MAGIC: &[u8; 4] = b"SKW1";

/// Rot, Grün, Blau (linear), Verdeckung, Rauheit, Metall, Maske
pub type Dab = [f32; 7];

/// Alle Stufen, die feinste zuerst
#[derive(Clone, Debug)]
pub struct Swatch(Vec<Sheet>);
#[derive(Clone, Debug)]
struct Sheet {
    w: usize,
    h: usize,
    px: Vec<Dab>,
}

impl Swatch {
    /// Aus den Bildern `<name>_base.png`, `<name>_orm.png` und, wenn es sie gibt, `<name>_mask.png`
    pub fn of(dir: &Path, name: &str) -> Result<Self> {
        let f = |k: &str| dir.join(format!("{name}_{k}.png"));
        let small = |k: &str, srgb: bool| -> Result<Plane> {
            let [w, h] = Plane::size(&f(k))?;
            with_room((w * h) as u64 * NEEDS, || {
                let all = Plane::load(&f(k), srgb)?.chain();
                let last = all.len() - 1;
                Ok(all.into_iter().enumerate().find(|(i, p)| p.w.max(p.h) <= EDGE || *i == last).unwrap().1)
            })
        };
        let (base, orm) = (small("base", true)?, small("orm", false)?);
        let mask = if f("mask").exists() { Some(small("mask", false)?) } else { None };
        let same = |p: &Plane| p.w == base.w && p.h == base.h;
        ensure!(same(&orm) && mask.as_ref().is_none_or(same), "{name}: its pictures differ in size");
        let dab = |k: usize| {
            let ([r, g, b, _], [ao, rough, metal, _]) = (base.px[k], orm.px[k]);
            [r, g, b, ao, rough, metal, mask.as_ref().map_or(1.0, |m| m.px[k][0])]
        };
        Ok(Self::new(base.w, base.h, (0..base.px.len()).map(dab).collect()))
    }
    fn new(w: usize, h: usize, px: Vec<Dab>) -> Self {
        let mut all = vec![Sheet { w, h, px }];
        while let Some(s) = all.last().filter(|s| s.w > 1 || s.h > 1) {
            let half = s.half();
            all.push(half);
        }
        Self(all)
    }
    /// Eine einzige Farbe überall
    pub fn plain(dab: Dab) -> Self {
        Self::new(1, 1, vec![dab])
    }
    pub fn mean(&self) -> Dab {
        self.0.last().map_or([0.5; 7], |s| s.px[0])
    }
    /// `p` zählt in Kacheln, `wide`: So viel einer Kachel deckt der Punkt, für den gefragt wird
    pub fn at(&self, p: Vec2, wide: f32) -> Dab {
        let level = (wide * self.0[0].w as f32).max(1.0).log2().round() as usize;
        self.0[level.min(self.0.len() - 1)].at(p)
    }
    pub fn bytes(&self) -> Vec<u8> {
        let s = &self.0[0];
        let mut b = MAGIC.to_vec();
        b.extend((s.w as u16).to_le_bytes());
        b.extend((s.h as u16).to_le_bytes());
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        // Farbe als Wurzel: In den dunklen Tönen sieht man jede Stufe
        b.extend(
            s.px.iter().flat_map(|d| std::array::from_fn::<u8, 7, _>(|k| byte(if k < 3 { d[k].sqrt() } else { d[k] }))),
        );
        b
    }
    pub fn read(b: &[u8]) -> Option<Self> {
        let (head, rest) = (b.get(..8)?, b.get(8..)?);
        let size = |k: usize| u16::from_le_bytes([head[k], head[k + 1]]) as usize;
        let (w, h) = (size(4), size(6));
        if head[..4] != MAGIC[..] || w * h == 0 || rest.len() != w * h * 7 {
            return None;
        }
        let dab = |c: &[u8]| {
            std::array::from_fn(|k| {
                let v = c[k] as f32 / 255.0;
                if k < 3 { v * v } else { v }
            })
        };
        Some(Self::new(w, h, rest.chunks_exact(7).map(dab).collect()))
    }
}
impl Sheet {
    fn half(&self) -> Self {
        let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1));
        let one = |i: usize| {
            let (x, y) = (i % w * 2, i / w * 2);
            let mut s = [0.0; 7];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = self.px[(y + dy).min(self.h - 1) * self.w + (x + dx).min(self.w - 1)];
                s.iter_mut().zip(p).for_each(|(s, p)| *s += p * 0.25);
            }
            s
        };
        Self { w, h, px: (0..w * h).map(one).collect() }
    }
    /// Zwischen vier Punkten gemittelt, die Kachel wiederholt sich
    fn at(&self, p: Vec2) -> Dab {
        let q = (p - p.floor()) * Vec2::new(self.w as f32, self.h as f32) - 0.5;
        let (low, f) = (q.floor(), q - q.floor());
        let one = |x: f32, y: f32| {
            let (x, y) = (x.rem_euclid(self.w as f32) as usize, y.rem_euclid(self.h as f32) as usize);
            self.px[y.min(self.h - 1) * self.w + x.min(self.w - 1)]
        };
        let c = [one(low.x, low.y), one(low.x + 1.0, low.y), one(low.x, low.y + 1.0), one(low.x + 1.0, low.y + 1.0)];
        let k = [(1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y];
        std::array::from_fn(|i| (0..4).map(|n| c[n][i] * k[n]).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_swatch_survives_its_file_and_repeats() {
        let px = (0..64).map(|k| [if k % 8 < 4 { 1.0 } else { 0.0 }, 0.25, 0.0, 1.0, 0.5, 0.0, 1.0]).collect();
        let s = Swatch::read(&Swatch::new(8, 8, px).bytes()).unwrap();
        let red = |x: f32, wide: f32| s.at(Vec2::new(x, 0.3), wide)[0];
        assert!(red(0.25, 0.0) > 0.99 && red(0.75, 0.0) < 0.01 && red(-3.75, 0.0) > 0.99);
        assert!((red(0.25, 1.0) - 0.5).abs() < 0.01, "from afar only the mean is left");
        assert!((s.mean()[1] - 0.25).abs() < 0.01 && (s.mean()[4] - 0.5).abs() < 0.01);
        assert!(Swatch::read(b"SKW1").is_none() && Swatch::read(&s.bytes()[..40]).is_none());
    }
}
