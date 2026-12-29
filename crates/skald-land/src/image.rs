use crate::{
    desc::{Beyond, LayerDesc},
    field::Field,
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;

#[derive(Clone)]
pub struct Heights {
    f: Field,
    at: Vec2,
    low: f32,
    times: f32,
    mirror: Option<Vec2>,
}
impl Heights {
    pub fn at(&self, p: Vec2) -> f32 {
        let p = p - self.at;
        let p = self.mirror.map_or(p, |half| folded(p, half));
        self.low + self.f.cubic(p) * self.times
    }
    pub fn new(d: &LayerDesc, land: f32, bytes: &[u8]) -> Result<Self> {
        let ext = d.file.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let raw = read(&ext, bytes).with_context(|| d.file.clone())?;
        let span = d.span.or(raw.span).unwrap_or(land);
        let [low, high] = d.height.map_or(if raw.metres { [0.0, 1.0] } else { [0.0, 100.0] }, |h| h.both());
        let f = Field { n: raw.n, lo: -span * 0.5, step: span / (raw.n - 1) as f32, v: raw.v };
        let mirror = (d.beyond == Beyond::Mirror).then(|| Vec2::splat(span * 0.5));
        let f = if mirror.is_some() { framed(&f) } else { f };
        Ok(Self { f, at: d.at.unwrap_or_default().into(), low, times: high - low, mirror })
    }
}
fn folded(p: Vec2, half: Vec2) -> Vec2 {
    let u = (p + half).rem_euclid(half * 4.0);
    half - (u - half * 2.0).abs()
}
fn framed(f: &Field) -> Field {
    let last = f.n as isize - 1;
    let at = |k: usize| last - (last - (k as isize - 1).abs()).abs();
    let n = f.n + 2;
    let v = (0..n * n).map(|k| f.at(at(k % n), at(k / n))).collect();
    Field { n, lo: f.lo - f.step, step: f.step, v }
}
struct Raw {
    n: usize,
    v: Vec<f32>,
    span: Option<f32>,
    metres: bool,
}
fn read(ext: &str, b: &[u8]) -> Result<Raw> {
    match ext {
        "png" => {
            let i = image::load_from_memory_with_format(b, image::ImageFormat::Png)?.into_luma16();
            let (w, h) = (i.width() as usize, i.height() as usize);
            let v = i.into_raw().iter().map(|v| *v as f32 / 65535.0).collect();
            Ok(Raw { n: w.min(h), v: crop(v, w, h)?, span: None, metres: false })
        }
        "r16" => {
            let v = b.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]) as f32 / 65535.0).collect();
            square(v, false, None)
        }
        "r32" => {
            let v = b.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
            square(patched(v, |_| false), false, None)
        }
        "hgt" => {
            let v: Vec<f32> = b.chunks_exact(2).map(|b| i16::from_be_bytes([b[0], b[1]]) as f32).collect();
            square(patched(v, |v| *v < -1000.0), true, Some(111_320.0))
        }
        "asc" => asc(std::str::from_utf8(b).context("is not text")?),
        _ => bail!("'.{ext}' is not supported. Use png, r16, r32, hgt or asc"),
    }
}
fn square(v: Vec<f32>, metres: bool, span: Option<f32>) -> Result<Raw> {
    let n = (v.len() as f64).sqrt().round() as usize;
    ensure!(n > 1 && n * n == v.len(), "has {} values, which is no square", v.len());
    Ok(Raw { n, v, span, metres })
}
fn crop(v: Vec<f32>, w: usize, h: usize) -> Result<Vec<f32>> {
    let n = w.min(h);
    ensure!(n > 1 && v.len() == w * h, "is too small");
    let (x, y) = ((w - n) / 2, (h - n) / 2);
    Ok((0..n).flat_map(|j| v[(j + y) * w + x..][..n].to_vec()).collect())
}
fn patched(mut v: Vec<f32>, none: impl Fn(&f32) -> bool) -> Vec<f32> {
    let gap = |v: &f32| !v.is_finite() || none(v);
    let mut last = v.iter().copied().find(|v| !gap(v)).unwrap_or(0.0);
    for v in &mut v {
        if gap(v) { *v = last } else { last = *v }
    }
    v
}
fn asc(t: &str) -> Result<Raw> {
    let (mut w, mut h, mut cell, mut none) = (0usize, 0usize, 1.0f32, -9999.0f32);
    let mut v = vec![];
    for line in t.lines() {
        let mut words = line.split_whitespace();
        let Some(first) = words.next() else { continue };
        if first.starts_with(|c: char| c.is_ascii_alphabetic()) {
            let x: f32 = words.next().context("header without a value")?.parse()?;
            match first.to_ascii_lowercase().as_str() {
                "ncols" => w = x as usize,
                "nrows" => h = x as usize,
                "cellsize" => cell = x,
                "nodata_value" => none = x,
                _ => {}
            }
            continue;
        }
        for x in std::iter::once(first).chain(words) {
            v.push(x.parse::<f32>().with_context(|| format!("'{x}' is not a number"))?);
        }
    }
    let n = w.min(h);
    let v = crop(patched(v, |v| *v == none), w, h)?;
    Ok(Raw { n, v, span: Some((n.max(1) - 1) as f32 * cell), metres: true })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desc::LayerKind;
    #[test]
    fn beyond_its_edge_an_image_is_held_or_mirrored() {
        let mut d = LayerDesc::new(LayerKind::Image);
        (d.file, d.height, d.at) = ("a.r32".into(), Some(crate::desc::Span::Two([0.0, 1.0])), Some([100.0, -40.0]));
        let high = |k: usize| ((k * k * 7 + k * 3) % 11) as f32;
        let b: Vec<u8> = (0..81).flat_map(|k| high(k).to_le_bytes()).collect();
        let held = Heights::new(&d, 80.0, &b).unwrap();
        d.beyond = Beyond::Mirror;
        let turned = Heights::new(&d, 80.0, &b).unwrap();
        let p = |x: f32, z: f32| Vec2::new(x + 100.0, z - 40.0);
        assert_eq!(held.at(p(47.0, 13.0)), held.at(p(300.0, 13.0)));
        for k in 0..60 {
            let (x, z) = (k as f32 * 0.65, k as f32 * 1.3 - 39.0);
            let inside = turned.at(p(x, z));
            for q in [p(80.0 - x, z), p(x - 160.0, z), p(x + 160.0, z), p(80.0 - x, z - 320.0)] {
                assert!((turned.at(q) - inside).abs() < 2e-2, "{x} {z}");
            }
            if x < 29.0 && z.abs() < 29.0 {
                assert!((held.at(p(x, z)) - inside).abs() < 1e-4, "{x} {z}");
            }
        }
        let step = |x: f32| (turned.at(p(x + 0.01, 5.0)) - turned.at(p(x, 5.0))).abs();
        assert!(step(40.0) < 1e-2 && step(39.99) < 1e-2, "{} {}", step(40.0), step(39.99));
    }
    #[test]
    fn grids_carry_their_scale() {
        let mut d = LayerDesc::new(LayerKind::Image);
        d.file = "a.asc".into();
        let t =
            "ncols 3\nnrows 3\nxllcorner 0\nyllcorner 0\ncellsize 10\nNODATA_value -9999\n1 2 3\n4 -9999 6\n7 8 9\n";
        let h = Heights::new(&d, 500.0, t.as_bytes()).unwrap();
        assert_eq!((h.at(Vec2::new(-10.0, -10.0)), h.at(Vec2::ZERO), h.at(Vec2::splat(10.0))), (1.0, 4.0, 9.0));
        let t = t.replace("NODATA_value -9999", "NODATA_value nan").replace("4 -9999", "4 nan");
        assert_eq!(Heights::new(&d, 500.0, t.as_bytes()).unwrap().at(Vec2::ZERO), 4.0);
        d.file = "a.r16".into();
        d.height = Some(crate::desc::Span::Two([100.0, 200.0]));
        let b: Vec<u8> = [0u16, 65535, 0, 65535].iter().flat_map(|v| v.to_le_bytes()).collect();
        let h = Heights::new(&d, 500.0, &b).unwrap();
        assert_eq!((h.at(Vec2::splat(-250.0)), h.at(Vec2::splat(250.0))), (100.0, 200.0));
        assert!(Heights::new(&d, 500.0, &b[..6]).is_err());
    }
}
