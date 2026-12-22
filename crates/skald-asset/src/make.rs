//! Rohdaten aus Rust heraus schreiben: Modelle (`.skraw`), Höhenkarten (`.hgt`) und kachelnde Oberflächen aus Rauschen.
//! Damit entstehen das Startspiel (`skald new`), importierte Modelle und der Ersatz für fehlende Grundtexturen.
use crate::mesh::*;
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::{collections::HashMap, io::Write, path::Path};

/// Erst daneben schreiben, dann umbenennen: Der Dev-Modus sieht nie eine halbe Datei.
fn put(path: &Path, b: &[u8]) -> Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, b).with_context(|| format!("could not write {}", path.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("could not write {}", path.display()))
}

impl RawMesh {
    /// Gegenstück zu `load`: "SKRW", Länge, JSON-Kopf, dann die Datenfelder.
    pub fn save(&self, path: &Path) -> Result<()> {
        ensure!(self.tri_material.len() * 3 == self.indices.len(), "every triangle needs a material");
        ensure!(self.skin.is_empty() || self.skin.len() == self.vertices.len(), "every vertex needs bone weights");
        let mut head = serde_json::to_vec(&serde_json::json!({
            "verts": self.vertices.len(), "tris": self.tri_material.len(), "materials": self.materials,
            "bones": self.bones, "skinned": !self.skin.is_empty(), "tangents": self.tangents,
        }))?;
        head.resize(head.len().next_multiple_of(4), b' ');
        let mut b = Vec::with_capacity(self.vertices.len() * 60 + self.indices.len() * 6 + head.len());
        b.write_all(b"SKRW")?;
        b.write_all(&(head.len() as u32).to_le_bytes())?;
        b.write_all(&head)?;
        let mut f = |v: &[f32]| v.iter().for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
        self.vertices.iter().for_each(|v| f(&v.pos));
        self.vertices.iter().for_each(|v| f(&unpack_normal(v.normal).to_array()));
        self.vertices.iter().for_each(|v| f(&v.uv));
        self.vertices.iter().for_each(|v| b.extend_from_slice(&v.color));
        self.skin.iter().for_each(|s| b.extend_from_slice(&s.joints));
        self.skin.iter().for_each(|s| b.extend_from_slice(&s.weights));
        self.indices.iter().chain(&self.tri_material).for_each(|i| b.extend_from_slice(&i.to_le_bytes()));
        if self.tangents {
            for v in &self.vertices {
                let t = unpack_normal(v.tangent & !1).extend(if v.tangent & 1 == 1 { -1.0 } else { 1.0 });
                t.to_array().iter().for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
            }
        }
        put(path, &b)
    }

    pub fn material(&mut self, name: &str) -> u32 {
        self.materials.iter().position(|m| m == name).unwrap_or_else(|| {
            self.materials.push(name.into());
            self.materials.len() - 1
        }) as u32
    }
    /// Weiche Normalen ab Ecke `from`. Ecken am selben Ort zählen als eine, dadurch sieht man keine Naht.
    pub fn smooth(&mut self, from: usize) {
        let key = |p: [f32; 3]| p.map(|x| (x * 1e4).round() as i32);
        let mut sum: HashMap<[i32; 3], Vec3> = HashMap::new();
        for t in self.indices.chunks_exact(3).filter(|t| t[0] as usize >= from) {
            let p = [0, 1, 2].map(|k| self.vertices[t[k] as usize].pos);
            let v = p.map(Vec3::from);
            let n = (v[1] - v[0]).cross(v[2] - v[0]);
            p.iter().for_each(|p| *sum.entry(key(*p)).or_default() += n);
        }
        for v in &mut self.vertices[from..] {
            v.normal = pack_normal(sum.get(&key(v.pos)).copied().unwrap_or_default().normalize_or(Vec3::Y));
        }
    }
}

/// Höhenkarte: Quadrat aus n×n Werten ab `min` in Schritten von `step` Metern.
pub fn save_height(path: &Path, n: usize, min: f32, step: f32, y: impl Fn(f32, f32) -> f32 + Sync) -> Result<()> {
    let v: Vec<f32> =
        (0..n * n).into_par_iter().map(|i| y(min + (i / n) as f32 * step, min + (i % n) as f32 * step)).collect();
    let mut b = b"SKHF".to_vec();
    b.extend_from_slice(&(n as u32).to_le_bytes());
    [min, step].iter().chain(&v).for_each(|x| b.extend_from_slice(&x.to_le_bytes()));
    put(path, &b)
}

// ---------------------------------------------------------------- Rauschen
pub fn hash(x: i32, y: i32, s: u32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    h ^ h >> 15
}
/// Zufallszahl 0..1 zu zwei ganzen Zahlen
pub fn rnd(x: i32, y: i32, s: u32) -> f32 {
    (hash(x, y, s) >> 8) as f32 / (1 << 24) as f32
}
pub fn st(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Perlin-Rauschen, −1..1. `wrap` > 0: kachelt nach so vielen Zellen
fn perlin(x: f32, y: f32, wrap: [i32; 2], s: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (f, g) = (x - i, y - j);
    let w = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let c = |a: i32, b: i32| {
        let q = |v: i32, m: i32| if m > 0 { v.rem_euclid(m) } else { v };
        let (sn, cs) = (rnd(q(i as i32 + a, wrap[0]), q(j as i32 + b, wrap[1]), s) * std::f32::consts::TAU).sin_cos();
        cs * (f - a as f32) + sn * (g - b as f32)
    };
    let (u, v) = (w(f), w(g));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(c(0, 0), c(1, 0), u), l(c(0, 1), c(1, 1), u), v) * 1.55
}
/// Mehrere Schichten Rauschen in der Ebene, −1..1
pub fn fbm(x: f32, y: f32, oct: u32, s: u32) -> f32 {
    let (mut p, mut a, mut r, mut t) = (Vec2::new(x, y), 1.0, 0.0, 0.0);
    for o in 0..oct {
        r += a * perlin(p.x, p.y, [0; 2], s + o * 31);
        t += a;
        a *= 0.5;
        p = Vec2::new(p.x * 1.62 + p.y * 1.18 + 17.7, p.y * 1.62 - p.x * 1.18 - 9.1);
    }
    r / t
}
/// Räumliches Rauschen, −1..1
pub fn fbm3(p: Vec3, oct: u32, s: u32) -> f32 {
    let (mut p, mut a, mut r, mut t) = (p, 1.0, 0.0, 0.0);
    for o in 0..oct {
        let (i, f) = (p.floor(), p - p.floor());
        let w = f * f * (3.0 - 2.0 * f);
        let c = |x: i32, y: i32, z: i32| {
            rnd(i.x as i32 + x, (i.y as i32 + y).wrapping_mul(7919) ^ (i.z as i32 + z), s + o * 57)
        };
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let e = |z: i32| l(l(c(0, 0, z), c(1, 0, z), w.x), l(c(0, 1, z), c(1, 1, z), w.x), w.y);
        r += a * (l(e(0), e(1), w.z) * 2.0 - 1.0);
        t += a;
        a *= 0.5;
        p = p * 2.03 + 11.3;
    }
    r / t * 1.4
}

/// Kachelndes Rauschen auf dem Einheitsquadrat
#[derive(Clone, Copy)]
pub struct Tile(pub u32);
impl Tile {
    pub fn fbm(self, p: Vec2, f: [i32; 2], oct: u32, gain: f32, s: u32) -> f32 {
        self.layers(p, f, oct, gain, s, |x| x)
    }
    /// Scharfe Grate
    pub fn ridge(self, p: Vec2, f: [i32; 2], oct: u32, gain: f32, s: u32) -> f32 {
        self.layers(p, f, oct, gain, s, |x| 1.0 - 2.0 * x.abs())
    }
    /// Rundliche Klumpen
    pub fn billow(self, p: Vec2, f: [i32; 2], oct: u32, gain: f32, s: u32) -> f32 {
        self.layers(p, f, oct, gain, s, |x| 2.0 * x.abs() - 0.5)
    }
    fn layers(self, p: Vec2, mut f: [i32; 2], oct: u32, gain: f32, s: u32, shape: fn(f32) -> f32) -> f32 {
        let (mut a, mut r, mut t) = (1.0, 0.0, 0.0);
        for o in 0..oct {
            r += a * shape(perlin(p.x * f[0] as f32, p.y * f[1] as f32, f, self.0.wrapping_mul(977) + s * 31 + o));
            t += a;
            a *= gain;
            f = f.map(|x| x * 2);
        }
        r / t
    }
    /// Zellen: Abstand zur nächsten und zweitnächsten Mitte in Zellgrößen, Zufallswert der Zelle
    pub fn cells(self, p: Vec2, f: i32, s: u32) -> (f32, f32, f32) {
        let q = p * f as f32;
        let (i, j) = (q.x.floor() as i32, q.y.floor() as i32);
        let s = self.0.wrapping_mul(131) + s;
        let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
        for y in j - 1..=j + 1 {
            for x in i - 1..=i + 1 {
                let (cx, cy) = (x.rem_euclid(f), y.rem_euclid(f));
                let c = Vec2::new(x as f32 + rnd(cx, cy, s), y as f32 + rnd(cx, cy, s + 7));
                let d = c.distance(q);
                if d < a {
                    (b, a, id) = (a, d, rnd(cx, cy, s + 13));
                } else {
                    b = b.min(d);
                }
            }
        }
        (a, b, id)
    }
    pub fn warp(self, p: Vec2, f: i32, amt: f32, s: u32) -> Vec2 {
        p + Vec2::new(self.fbm(p, [f; 2], 3, 0.5, s + 501), self.fbm(p, [f; 2], 3, 0.5, s + 502)) * amt
    }
}

// ---------------------------------------------------------------- Oberflächen
pub fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t.clamp(0.0, 1.0))
}
/// Ein Bildpunkt: Farbe (linear), Höhe, Rauheit, Metall, Maske (Glitzern oder Leuchten)
#[derive(Clone, Copy)]
pub struct Texel {
    pub col: Vec3,
    pub h: f32,
    pub rough: f32,
    pub metal: f32,
    pub mask: f32,
}
impl Texel {
    pub fn new(col: Vec3, h: f32, rough: f32) -> Self {
        Self { col, h, rough, metal: 0.0, mask: 0.0 }
    }
}
pub struct Surface {
    pub n: usize,
    /// Kachelgröße und Höhenunterschied in Metern
    pub size: f32,
    pub depth: f32,
    pub px: Vec<Texel>,
}
impl Surface {
    pub fn new(n: usize, size: f32, depth: f32, f: impl Fn(Vec2) -> Texel + Sync) -> Self {
        let px = (0..n * n)
            .into_par_iter()
            .map(|i| f(Vec2::new((i % n) as f32 + 0.5, (i / n) as f32 + 0.5) / n as f32))
            .collect();
        Self { n, size, depth, px }
    }
    /// Weichzeichnen über den Rand hinweg
    fn blur(&self, a: &[f32], r: f32) -> Vec<f32> {
        let (n, w) = (self.n, ((r * self.n as f32 / 2048.0).round() as usize).clamp(1, self.n / 4));
        let rows = |a: &[f32]| -> Vec<f32> {
            // Zeilen mitteln und dabei Zeilen und Spalten vertauschen: zweimal ergibt beide Richtungen
            let mut o = vec![0.0; n * n];
            o.par_chunks_mut(n).enumerate().for_each(|(x, col)| {
                for (y, v) in col.iter_mut().enumerate() {
                    *v = a[y * n + x];
                }
                let src = col.to_vec();
                let mut s: f32 = (0..=2 * w).map(|k| src[(k + n - w) % n]).sum();
                for y in 0..n {
                    col[y] = s / (2 * w + 1) as f32;
                    s += src[(y + w + 1) % n] - src[(y + n - w) % n];
                }
            });
            o
        };
        rows(&rows(&rows(&rows(a))))
    }
    /// Alle Bilder des Satzes schreiben. Normalen und Verdeckung entstehen aus der Höhe.
    pub fn save(&self, dir: &Path, name: &str) -> Result<()> {
        let n = self.n;
        let mut s: Vec<f32> = self.px.iter().step_by(7).map(|p| p.h).collect();
        s.sort_by(f32::total_cmp);
        let (lo, hi) = (s[s.len() / 500], s[s.len() - 1 - s.len() / 500]);
        let h: Vec<f32> =
            self.px.iter().map(|p| if hi > lo { ((p.h - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.5 }).collect();
        let k = self.depth / self.size;
        let mut occ = vec![0.0f32; n * n];
        for (r, w) in [(3.0, 0.8), (10.0, 0.9), (32.0, 0.8), (90.0, 0.5)] {
            let b = self.blur(&h, r);
            occ.par_iter_mut()
                .zip(b.par_iter().zip(&h))
                .for_each(|(o, (b, h))| *o += w * ((b - h) * k * 2048.0 / (r * 1.6)).clamp(0.0, 1.0));
        }
        let to8 = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let rgb = |k: &str, f: &(dyn Fn(usize) -> [u8; 3] + Sync)| -> Result<()> {
            let v: Vec<u8> = (0..n * n).into_par_iter().flat_map_iter(f).collect();
            save_png(&dir.join(format!("{name}_{k}.png")), n as u32, n as u32, 3, &v)
        };
        // Leichtes Rauschen gegen Farbstufen
        rgb("base", &|i| (self.px[i].col + (rnd(i as i32, 0, 1) - 0.5) / 512.0).to_array().map(|c| to8(srgb(c))))?;
        rgb("norm", &|i| {
            let (x, y) = (i % n, i / n);
            let g = Vec2::new(
                h[y * n + (x + 1) % n] - h[y * n + (x + n - 1) % n],
                h[(y + 1) % n * n + x] - h[(y + n - 1) % n * n + x],
            ) * k
                * n as f32
                / 2.0;
            let v = Vec3::new(-g.x, -g.y, 1.0).normalize() * 0.5 + 0.5;
            [to8(v.x), to8(v.y), 255]
        })?;
        rgb("orm", &|i| [to8((1.0 - occ[i] * 0.6).max(0.12)), to8(self.px[i].rough), to8(self.px[i].metal)])?;
        let grey = |k: &str, f: &(dyn Fn(usize) -> u8 + Sync)| {
            save_png(
                &dir.join(format!("{name}_{k}.png")),
                n as u32,
                n as u32,
                1,
                &(0..n * n).into_par_iter().map(f).collect::<Vec<_>>(),
            )
        };
        grey("height", &|i| to8(h[i]))?;
        if self.px.iter().any(|p| p.mask > 0.0) {
            grey("mask", &|i| to8(self.px[i].mask))?;
        }
        Ok(())
    }
}
pub fn srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
pub fn linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
/// PNG mit 1, 3 oder 4 Kanälen
pub fn save_png(path: &Path, w: u32, h: u32, channels: u8, px: &[u8]) -> Result<()> {
    use image::{ExtendedColorType as C, ImageEncoder, codecs::png::*};
    let mut b = vec![];
    let c = match channels {
        1 => C::L8,
        3 => C::Rgb8,
        _ => C::Rgba8,
    };
    PngEncoder::new_with_quality(&mut b, CompressionType::Default, FilterType::Adaptive).write_image(px, w, h, c)?;
    put(path, &b)
}

// ---------------------------------------------------------------- Grundtexturen
/// Schnee, den der Renderer immer braucht, und Moos für Materialien mit `moss`. Gleichnamige Bilder im Spiel gehen vor.
pub const BASIC: [&str; 3] = ["snow_fresh", "snow_packed", "moss"];
/// Sternmoos von oben: Rosetten aus spitzen Blättchen in mehreren Lagen übereinander
fn moss(t: Tile, p: Vec2) -> Texel {
    let v = Vec3::new;
    let pad = t.fbm(p, [4; 2], 4, 0.5, 1);
    let mut best = (-1.0f32, v(0.012, 0.016, 0.006));
    for l in 0..5u32 {
        let f = [26, 31, 37, 34, 29][l as usize];
        let q = p * f as f32 + 0.37 * l as f32;
        let (i, j) = (q.x.floor() as i32, q.y.floor() as i32);
        let s = 400 + l * 20;
        for y in j - 1..=j + 1 {
            for x in i - 1..=i + 1 {
                let (cx, cy) = (x.rem_euclid(f), y.rem_euclid(f));
                let r = |k: u32| rnd(cx, cy, s + k);
                let c = Vec2::new(x as f32 + r(0), y as f32 + r(1));
                let big = 0.55 + 0.45 * r(2);
                // Rosetten stehen schief: auf einer Seite sieht man die Blätter verkürzt
                let tilt = Vec2::new(r(3) - 0.5, r(4) - 0.5) * 0.7;
                let mut d = q - c;
                d += tilt * d.dot(tilt) * 0.8;
                let len = d.length() / big;
                if len > 1.0 {
                    continue;
                }
                let n = 7.0 + (r(5) * 6.0).floor();
                let a = (d.y.atan2(d.x) / std::f32::consts::TAU + r(6)) * n;
                for ring in 0..2 {
                    let a = a + 0.5 * ring as f32;
                    let k = a.round();
                    let id = rnd(k.rem_euclid(n) as i32, cx * 131 + cy, s + 9 + ring);
                    let long = (1.0 - 0.38 * ring as f32) * (0.72 + 0.28 * id);
                    let u = len / long;
                    if u > 1.0 {
                        continue;
                    }
                    let side = (a - k + (id - 0.5) * 0.25 * u) / n * std::f32::consts::TAU * len;
                    let half = 0.135 * (u.powf(0.55) * (1.0 - u).powf(0.6)) * 1.9 + 0.012;
                    let e = side.abs() / half;
                    if e > 1.0 {
                        continue;
                    }
                    let h = 0.17 * l as f32 + 0.30 * r(7) + 0.10 * ring as f32 + 0.30 * (1.0 - u * u) - 0.09 * e * e
                        + 0.05 * tilt.dot(d);
                    if h > best.0 {
                        let young = (1.0 - u) * 0.55 + 0.35 * r(8) + 0.12 * l as f32;
                        let col = mix(v(0.030, 0.046, 0.010), v(0.215, 0.250, 0.050), young)
                            * (0.80 + 0.35 * id)
                            * (1.0 - 0.30 * (1.0 - e).powi(6));
                        best = (
                            h,
                            mix(col, v(0.20, 0.13, 0.045), if r(10) > 0.93 { 0.7 } else { st(0.86, 1.0, u) * 0.4 }),
                        );
                    }
                }
            }
        }
    }
    let deep = st(0.15, 1.05, best.0);
    Texel::new(best.1 * (0.12 + 0.88 * deep * deep), best.0.max(-0.1) + 0.55 * pad, 0.92 - 0.22 * deep)
}
pub fn basic_set(dir: &Path, name: &str) -> Result<bool> {
    let v = Vec3::new;
    match name {
        "snow_fresh" => {
            let t = Tile(1);
            Surface::new(1024, 2.0, 0.055, |p| {
                let (big, clump) = (t.fbm(p, [3; 2], 4, 0.5, 1), t.billow(p, [24; 2], 4, 0.55, 3));
                let (c, _, id) = t.cells(p, 260, 4);
                let grain = (1.0 - c * 1.5).max(0.0) * (0.4 + 0.6 * id);
                let pits = st(0.18, 0.5, t.fbm(p, [60; 2], 3, 0.55, 7));
                let col = mix(
                    mix(v(0.80, 0.86, 0.94), v(0.93, 0.95, 0.98), 0.5 + 0.5 * clump + 0.3 * big),
                    v(0.70, 0.79, 0.90),
                    0.45 * pits,
                );
                let h = 0.55 * big + 0.28 * t.billow(p, [5, 9], 4, 0.45, 2) + 0.2 * clump + 0.055 * grain - 0.06 * pits;
                Texel {
                    mask: if id > 0.93 { grain } else { 0.0 },
                    ..Texel::new(mix(col, v(0.97, 0.98, 1.0), 0.4 * grain), h, 0.62 - 0.1 * grain)
                }
            })
        }
        "moss" => {
            let t = Tile(5);
            Surface::new(2048, 0.55, 0.034, |p| moss(t, p))
        }
        "snow_packed" => {
            let t = Tile(2);
            Surface::new(1024, 1.5, 0.05, |p| {
                let q = t.warp(p, 5, 0.05, 0);
                let (c, _, id) = t.cells(q, 9, 1);
                let dent = st(0.75, 0.15, c) * (0.35 + 0.65 * id);
                let chunk = t.billow(q, [16; 2], 5, 0.58, 3);
                let ice = st(0.05, 0.35, t.fbm(p, [5; 2], 5, 0.6, 12)) * dent;
                let h = 0.55 * t.fbm(p, [6; 2], 4, 0.52, 3) - 0.42 * dent + 0.26 * chunk;
                let col = mix(
                    mix(v(0.66, 0.75, 0.86), v(0.89, 0.93, 0.97), 0.6 + h + 0.25 * chunk),
                    v(0.50, 0.63, 0.76),
                    ice * 0.5,
                );
                Texel::new(col, h, 0.62 - 0.3 * ice)
            })
        }
        _ => return Ok(false),
    }
    .save(dir, name)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_mesh_survives_saving() {
        let mut m = RawMesh { tangents: true, ..Default::default() };
        let mat = m.material("a");
        for (p, w) in [([0.0, 0.0, 0.0], 1.0), ([1.0, 0.0, 0.0], 1.0), ([0.0, 1.0, 0.0], -1.0)] {
            m.vertices.push(Vertex {
                pos: p,
                normal: pack_normal(Vec3::Z),
                tangent: pack_tangent(Vec3::X, w),
                uv: [p[0], p[1]],
                color: [1, 2, 3, 4],
            });
            m.skin.push(Skin { joints: [0; 4], weights: [255, 0, 0, 0] });
        }
        m.indices = vec![0, 1, 2];
        m.tri_material = vec![mat];
        m.bones = vec![Bone { name: "wurzel".into(), parent: -1, pos: Vec3::ZERO, rot: glam::Quat::IDENTITY }];
        let p = std::env::temp_dir().join(format!("skald_raw_{}.skraw", std::process::id()));
        m.save(&p).unwrap();
        let k = RawMesh::load(&p).unwrap();
        assert_eq!(
            (k.vertices, k.indices, k.materials, k.skin.len(), k.bones.len(), k.tangents),
            (m.vertices, m.indices, m.materials, 3, 1, true)
        );
        // Abgeschnittene Dateien sind ein Fehler, kein Absturz
        let b = std::fs::read(&p).unwrap();
        for n in [0, 6, 9, 40, b.len() - 1] {
            std::fs::write(&p, &b[..n]).unwrap();
            assert!(RawMesh::load(&p).is_err(), "{n} bytes");
        }
        std::fs::remove_file(p).ok();
    }
    #[test]
    fn noise_tiles() {
        let t = Tile(3);
        for k in 0..50 {
            let y = k as f32 / 50.0;
            for f in [
                t.fbm(Vec2::new(0.0, y), [5; 2], 4, 0.5, 1) - t.fbm(Vec2::new(1.0, y), [5; 2], 4, 0.5, 1),
                t.cells(Vec2::new(0.0, y), 9, 1).0 - t.cells(Vec2::new(1.0, y), 9, 1).0,
            ] {
                assert!(f.abs() < 1e-3, "{f}");
            }
        }
    }
}
