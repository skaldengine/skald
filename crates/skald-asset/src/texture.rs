//! Texturen: PNG-Karten werden zu BC-komprimierten Mip-Ketten (`.skt`).
//! `name_base.png` (Farbe), `name_height.png`, `name_norm.png`, `name_orm.png` (Verdeckung, Rauheit, Metall)
//! ergeben einen Satz aus drei GPU-Texturen: Farbe+Höhe, Normale, ORM+Maske.
use anyhow::{Context, Result, bail, ensure};
use glam::{Vec2, Vec3};
use half::f16;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    path::Path,
};

pub const TEX_VERSION: u32 = 3;
pub const SKY_VERSION: u32 = 1;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum Format {
    /// RGBA, Farbe sRGB-kodiert
    Bc7Srgb,
    Bc7,
    /// Zwei Kanäle (Normale)
    Bc5,
    Bc4,
    Rgba16f,
    R8,
    /// Zwei Bytes, z. B. Flamme und Rauch
    Rg8,
    /// HDR-Farbe ohne Alpha, für Himmel
    Bc6h,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Texture {
    pub version: u32,
    pub format: Format,
    pub size: [u32; 3],
    pub offsets: Vec<u64>,
    /// Mittlere lineare Farbe bzw. ORM. Das Raytracing nutzt sie als billigen Ersatz.
    pub mean: [f32; 4],
    #[serde(skip)]
    pub data: Vec<u8>,
}

impl Texture {
    pub fn save(&self, path: &Path) -> Result<()> {
        let head = serde_json::to_vec(self)?;
        let tmp = path.with_extension("tmp");
        let mut z = zstd::Encoder::new(std::fs::File::create(&tmp)?, 1)?;
        z.multithread(4).ok();
        z.write_all(&(head.len() as u32).to_le_bytes())?;
        z.write_all(&head)?;
        z.write_all(&self.data)?;
        z.finish()?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self> {
        let mut z =
            zstd::Decoder::new(std::fs::File::open(path).with_context(|| format!("{} is missing", path.display()))?)?;
        let mut n = [0; 4];
        z.read_exact(&mut n)?;
        let mut head = vec![0; u32::from_le_bytes(n) as usize];
        z.read_exact(&mut head)?;
        let mut t: Texture = serde_json::from_slice(&head)?;
        ensure!(t.version == TEX_VERSION, "outdated texture format");
        z.read_to_end(&mut t.data)?;
        Ok(t)
    }
}

/// Gleitkomma-Bild mit vier Kanälen, linear.
#[derive(Clone)]
pub struct Plane {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
fn to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

impl Plane {
    pub fn load(path: &Path, srgb: bool) -> Result<Self> {
        let mut r = image::ImageReader::open(path).with_context(|| format!("{} is missing", path.display()))?;
        r.no_limits();
        let img = r.decode()?.into_rgba32f();
        let (w, h) = (img.width() as usize, img.height() as usize);
        let px = img
            .into_raw()
            .par_chunks_exact(4)
            .map(|p| {
                if srgb { [to_linear(p[0]), to_linear(p[1]), to_linear(p[2]), p[3]] } else { [p[0], p[1], p[2], p[3]] }
            })
            .collect();
        Ok(Self { w, h, px })
    }
    fn half(&self) -> Self {
        let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1));
        let px = (0..w * h)
            .into_par_iter()
            .map(|i| {
                let (x, y) = (i % w * 2, i / w * 2);
                let mut s = [0.0; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = self.px[(y + dy).min(self.h - 1) * self.w + (x + dx).min(self.w - 1)];
                    for k in 0..4 {
                        s[k] += p[k] * 0.25;
                    }
                }
                s
            })
            .collect();
        Self { w, h, px }
    }
    fn chain(self) -> Vec<Self> {
        let mut v = vec![self];
        while v.last().unwrap().w > 4 && v.last().unwrap().h > 4 {
            let n = v.last().unwrap().half();
            v.push(n);
        }
        v
    }
    fn mean(&self) -> [f32; 4] {
        let mut s = [0.0f64; 4];
        for p in &self.px {
            for k in 0..4 {
                s[k] += p[k] as f64;
            }
        }
        s.map(|v| (v / self.px.len() as f64) as f32)
    }
}

/// Streifenweise parallel komprimieren.
fn compress(p: &Plane, f: Format) -> Vec<u8> {
    let (w, h) = (p.w, p.h);
    let bytes: Vec<u8> =
        p.px.par_iter()
            .flat_map_iter(|c| {
                let c = if f == Format::Bc7Srgb { [to_srgb(c[0]), to_srgb(c[1]), to_srgb(c[2]), c[3]] } else { *c };
                c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
            })
            .collect();
    let rows = 64.min(h);
    bytes
        .par_chunks(w * 4 * rows)
        .flat_map_iter(|s| {
            let sh = (s.len() / (w * 4)) as u32;
            match f {
                Format::Bc7 | Format::Bc7Srgb => {
                    let surf = intel_tex_2::RgbaSurface { data: s, width: w as u32, height: sh, stride: w as u32 * 4 };
                    intel_tex_2::bc7::compress_blocks(&intel_tex_2::bc7::alpha_basic_settings(), &surf)
                }
                Format::Bc5 => {
                    let rg: Vec<u8> = s.chunks_exact(4).flat_map(|c| [c[0], c[1]]).collect();
                    intel_tex_2::bc5::compress_blocks(&intel_tex_2::RgSurface {
                        data: &rg,
                        width: w as u32,
                        height: sh,
                        stride: w as u32 * 2,
                    })
                }
                Format::Bc4 => {
                    let r: Vec<u8> = s.chunks_exact(4).map(|c| c[0]).collect();
                    intel_tex_2::bc4::compress_blocks(&intel_tex_2::RSurface {
                        data: &r,
                        width: w as u32,
                        height: sh,
                        stride: w as u32,
                    })
                }
                Format::R8 => s.chunks_exact(4).map(|c| c[0]).collect(),
                Format::Rg8 => s.chunks_exact(4).flat_map(|c| [c[0], c[1]]).collect(),
                Format::Rgba16f | Format::Bc6h => unreachable!(),
            }
        })
        .collect()
}

fn compress_hdr(p: &Plane) -> Vec<u8> {
    let half: Vec<u8> =
        p.px.par_iter()
            .flat_map_iter(|c| {
                [c[0], c[1], c[2], 1.0].into_iter().flat_map(|v| f16::from_f32(v.clamp(0.0, 65000.0)).to_le_bytes())
            })
            .collect();
    half.par_chunks(p.w * 8 * 64.min(p.h))
        .flat_map_iter(|s| {
            intel_tex_2::bc6h::compress_blocks(
                &intel_tex_2::bc6h::basic_settings(),
                &intel_tex_2::RgbaSurface {
                    data: s,
                    width: p.w as u32,
                    height: (s.len() / (p.w * 8)) as u32,
                    stride: p.w as u32 * 8,
                },
            )
        })
        .collect()
}

fn pack(mips: &[Plane], f: Format, mean: [f32; 4]) -> Texture {
    let mut data = vec![];
    let mut offsets = vec![];
    for m in mips {
        offsets.push(data.len() as u64);
        if f == Format::Rgba16f {
            for p in &m.px {
                for c in p {
                    data.extend(f16::from_f32(*c).to_le_bytes());
                }
            }
        } else if f == Format::Bc6h {
            data.extend(compress_hdr(m));
        } else {
            data.extend(compress(m, f));
        }
        while data.len() % 16 != 0 {
            data.push(0);
        }
    }
    Texture { version: TEX_VERSION, format: f, size: [mips[0].w as u32, mips[0].h as u32, 1], offsets, mean, data }
}

/// Ein vollständiger Materialsatz: [Farbe+Höhe, Normale, ORM+Maske].
pub fn cook_set(dir: &Path, name: &str) -> Result<[Texture; 3]> {
    let f = |k: &str| dir.join(format!("{name}_{k}.png"));
    let mut base = Plane::load(&f("base"), true)?;
    let norm = Plane::load(&f("norm"), false)?;
    let mut orm = Plane::load(&f("orm"), false)?;
    let height = Plane::load(&f("height"), false)?;
    if !base.w.is_power_of_two() || !base.h.is_power_of_two() {
        bail!("{name}: the edge length must be a power of two, it is {}×{}", base.w, base.h);
    }
    for (k, p) in [("norm", &norm), ("orm", &orm), ("height", &height)] {
        ensure!((p.w, p.h) == (base.w, base.h), "{name}: {k} is {}×{}, the colour is {}×{}", p.w, p.h, base.w, base.h);
    }
    // Ausgeschnittenes (Blätter) trägt dort, wo sonst die Höhe steht, seine Deckkraft
    let cut = f("alpha").exists();
    let height = if cut { Plane::load(&f("alpha"), false)? } else { height };
    ensure!(
        (height.w, height.h) == (base.w, base.h),
        "{name}: alpha is {}×{}, the colour is {}×{}",
        height.w,
        height.h,
        base.w,
        base.h
    );
    base.px.par_iter_mut().zip(&height.px).for_each(|(b, h)| b[3] = h[0]);
    let solid = |p: &Plane| p.px.par_iter().filter(|c| c[3] > 0.5).count() as f32 / p.px.len() as f32;
    let cover = if cut { solid(&base) } else { 0.0 };
    if f("mask").exists() {
        let m = Plane::load(&f("mask"), false)?;
        orm.px.par_iter_mut().zip(&m.px).for_each(|(o, m)| o[3] = m[0]);
    }
    let mean_b = base.mean();
    let mean_o = orm.mean();

    // Normalen als Vektoren mitteln. Ihre Streuung wird in Rauheit umgerechnet,
    // dadurch glitzern feine Strukturen in der Ferne nicht.
    let vecs = Plane {
        w: norm.w,
        h: norm.h,
        px: norm
            .px
            .par_iter()
            .map(|p| {
                let e = Vec2::new(p[0], p[1]) * 2.0 - 1.0;
                let z = (1.0 - e.length_squared()).max(0.0).sqrt();
                [e.x, e.y, z, 0.0]
            })
            .collect(),
    }
    .chain();
    let mut orms = orm.chain();
    let mut nm = vec![];
    for (i, v) in vecs.iter().enumerate() {
        orms[i].px.par_iter_mut().zip(&v.px).for_each(|(o, n)| {
            let len = Vec3::new(n[0], n[1], n[2]).length().clamp(1e-3, 1.0);
            let kappa_inv = (1.0 - len * len) / (len * (3.0 - len * len));
            let a = o[1] * o[1];
            o[1] = (a * a + 2.0 * kappa_inv.min(0.3)).min(1.0).powf(0.25);
        });
        nm.push(Plane {
            w: v.w,
            h: v.h,
            px: v
                .px
                .par_iter()
                .map(|n| {
                    let m = Vec3::new(n[0], n[1], n[2]).normalize_or(Vec3::Z);
                    [m.x * 0.5 + 0.5, m.y * 0.5 + 0.5, 0.0, 0.0]
                })
                .collect(),
        });
    }
    let mut bases = base.chain();
    if cut {
        // Kleinere Stufen verlieren sonst Fläche: Bäume würden mit der Entfernung kahl
        for p in bases.iter_mut().skip(1) {
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..10 {
                let mid = (lo + hi) * 0.5;
                let n = p.px.par_iter().filter(|c| c[3] > mid).count() as f32 / p.px.len() as f32;
                if n > cover { lo = mid } else { hi = mid }
            }
            let k = 0.5 / hi.max(0.05);
            p.px.par_iter_mut().for_each(|c| c[3] = (c[3] * k).min(1.0));
        }
    }
    Ok([
        pack(&bases, Format::Bc7Srgb, mean_b),
        pack(&nm, Format::Bc5, [0.5, 0.5, 1.0, 0.0]),
        pack(&orms, Format::Bc7, mean_o),
    ])
}

/// Einzelbild ohne Materialbezug, z. B. Schmutz- oder Schriftkarten.
pub fn cook_single(path: &Path, f: Format) -> Result<Texture> {
    let p = Plane::load(path, f == Format::Bc7Srgb)?;
    let mean = p.mean();
    Ok(pack(&p.chain(), f, mean))
}

/// Himmel aus einem HDR-Rundumbild. Die Sonnenscheibe wird gekappt, die Sonne macht die Engine selbst.
/// `mean` ist das mittlere Licht der oberen Hälfte.
pub fn cook_sky(path: &Path) -> Result<Texture> {
    let mut r = image::ImageReader::open(path).with_context(|| format!("{} is missing", path.display()))?;
    r.no_limits();
    let img = r.decode()?.into_rgb32f();
    let (w, h) = (img.width() as usize, img.height() as usize);
    ensure!(
        w == h * 2 && w.is_power_of_two(),
        "{}: a sky must be twice as wide as high, with a width of 1024, 2048, 4096 or 8192",
        path.display()
    );
    let raw = img.into_raw();
    let mut mean = [0.0f64; 4];
    let mut sum = 0.0f64;
    for y in 0..h / 2 {
        let a = (std::f64::consts::PI * (y as f64 + 0.5) / h as f64).sin();
        for p in raw[y * w * 3..(y + 1) * w * 3].chunks_exact(3) {
            let l = p.iter().fold(0.0f32, |a, b| a.max(*b));
            let k = if l > 12.0 { 12.0 / l } else { 1.0 };
            for i in 0..3 {
                mean[i] += (p[i] * k) as f64 * a;
            }
            sum += a;
        }
    }
    let mean = mean.map(|v| (v / sum) as f32);
    let top = mean.iter().fold(0.0f32, |a, b| a.max(*b)) * 24.0;
    let px = raw
        .par_chunks_exact(3)
        .map(|p| {
            let l = p[0].max(p[1]).max(p[2]);
            let k = if l > top { top / l } else { 1.0 };
            [p[0] * k, p[1] * k, p[2] * k, 1.0]
        })
        .collect();
    Ok(pack(&Plane { w, h, px }.chain(), Format::Bc6h, mean))
}

/// Volumen (z. B. Rauch oder Feuer), ohne Mips.
pub fn volume(size: [u32; 3], format: Format, data: Vec<u8>) -> Texture {
    Texture { version: TEX_VERSION, format, size, offsets: vec![0], mean: [0.0; 4], data }
}
