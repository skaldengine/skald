use crate::color::linear;
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::{path::Path, sync::OnceLock};

const HIDDEN: f32 = 1e-3;

#[derive(Clone)]
pub struct Plane {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
}

fn open(path: &Path) -> Result<image::ImageReader<std::io::BufReader<std::fs::File>>> {
    let mut r = image::ImageReader::open(path).with_context(|| format!("{} is missing", path.display()))?;
    r.no_limits();
    Ok(r)
}
fn decode(path: &Path) -> Result<image::DynamicImage> {
    open(path)?.decode().with_context(|| format!("{} cannot be read", path.display()))
}

impl Plane {
    pub(crate) fn size(path: &Path) -> Result<[usize; 2]> {
        let (w, h) = open(path)?.into_dimensions().with_context(|| format!("{} cannot be read", path.display()))?;
        Ok([w as usize, h as usize])
    }
    pub fn load(path: &Path, srgb: bool) -> Result<Self> {
        Ok(Self::from(decode(path)?.into_rgba16(), srgb))
    }
    pub(super) fn load_with(path: &Path, srgb: bool, alpha: &Path) -> Result<Self> {
        fn read(p: &Path) -> Result<image::ImageBuffer<image::Rgba<u16>, Vec<u16>>> {
            Ok(decode(p)?.into_rgba16())
        }
        let (img, alpha) = rayon::join(|| read(path), || read(alpha));
        let mut p = Self::from(img?, srgb);
        p.px.par_iter_mut().zip(alpha?.par_chunks_exact(4)).for_each(|(p, v)| p[3] = v[0] as f32 / 65535.0);
        Ok(p)
    }
    fn from(img: image::ImageBuffer<image::Rgba<u16>, Vec<u16>>, srgb: bool) -> Self {
        let (w, h) = (img.width() as usize, img.height() as usize);
        let part = |v: u16| v as f32 / 65535.0;
        static LINEAR: OnceLock<Vec<f32>> = OnceLock::new();
        let table = srgb.then(|| LINEAR.get_or_init(|| (0..=u16::MAX).map(|v| linear(part(v))).collect()));
        let color = |v: u16| table.map_or_else(|| part(v), |t| t[v as usize]);
        let raw = img.into_raw();
        let px = raw.par_chunks_exact(4).map(|p| [color(p[0]), color(p[1]), color(p[2]), part(p[3])]).collect();
        Self { w, h, px }
    }
    pub(super) fn each(&mut self, f: impl Fn(&mut [f32; 4]) + Sync + Send) {
        self.px.par_iter_mut().for_each(f);
    }
    fn half_of_shown(&self, shown: &[f32]) -> Self {
        let mut h = self.half();
        let (w, wide) = (h.w, self.w);
        h.px.par_iter_mut().enumerate().for_each(|(i, p)| {
            let (x, y) = (i % w * 2, i / w * 2);
            let (mut s, mut all) = ([0.0; 3], 0.0);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let at = (y + dy).min(self.h - 1) * wide + (x + dx).min(wide - 1);
                let k = shown[at] + HIDDEN;
                s.iter_mut().zip(self.px[at]).for_each(|(s, p)| *s += p * k);
                all += k;
            }
            (0..3).for_each(|k| p[k] = s[k] / all);
        });
        h
    }
    pub(super) fn shown(&self) -> Vec<Vec<f32>> {
        let mut one = Self { w: self.w, h: self.h, px: self.px.par_iter().map(|p| [p[3]; 4]).collect() };
        let mut all = vec![];
        loop {
            all.push(one.px.par_iter().map(|p| p[3]).collect());
            if one.w <= 4 || one.h <= 4 {
                return all;
            }
            one = one.half();
        }
    }
    pub(super) fn chain_of_shown(mut self, top: u32, shown: &[Vec<f32>]) -> Vec<Self> {
        let mut v: Vec<Self> = vec![];
        for shown in shown {
            let next = self.half_of_shown(shown);
            let old = std::mem::replace(&mut self, next);
            let small = old.w <= 4 || old.h <= 4;
            if small || old.w.max(old.h) <= top as usize {
                v.push(old);
            }
        }
        v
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
    pub(crate) fn chain(self) -> Vec<Self> {
        self.chain_to(u32::MAX)
    }
    pub(super) fn chain_to(mut self, top: u32) -> Vec<Self> {
        while self.w.max(self.h) > top as usize && self.w > 4 && self.h > 4 {
            self = self.half();
        }
        let mut v = vec![self];
        while v.last().unwrap().w > 4 && v.last().unwrap().h > 4 {
            let n = v.last().unwrap().half();
            v.push(n);
        }
        v
    }
    pub(super) fn mean(&self) -> [f32; 4] {
        let add = |s: [f64; 4], p: [f64; 4]| -> [f64; 4] { std::array::from_fn(|k| s[k] + p[k]) };
        let parts: Vec<[f64; 4]> =
            self.px.par_chunks(1 << 16).map(|c| c.iter().fold([0.0; 4], |s, p| add(s, p.map(f64::from)))).collect();
        let s = parts.into_iter().fold([0.0; 4], add);
        s.map(|v| (v / self.px.len() as f64) as f32)
    }
}
