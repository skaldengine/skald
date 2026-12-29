mod near;
#[cfg(test)]
mod tests;

use crate::{
    desc::Where,
    field::Field,
    line::Line,
    noise::{fbm, smooth},
    volume::Volume,
};
use anyhow::Result;
use glam::{Vec2, Vec3Swizzles};
use near::Rule;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facts {
    pub height: f32,
    pub slope: f32,
    pub down: Vec2,
    pub moist: f32,
    pub light: f32,
    pub curve: f32,
    pub cover: f32,
}
#[derive(Clone, Debug)]
pub struct Maps {
    pub moist: Field,
    pub light: Field,
    pub curve: Field,
    pub cover: Field,
    pub beyond: Option<Field>,
    pub foot: OnceLock<Field>,
}
pub struct Known<'a> {
    pub lines: &'a [Line],
    pub lakes: &'a [String],
    pub volumes: Option<&'a [String]>,
}
#[derive(Clone, Copy)]
pub struct Setting<'a> {
    pub lines: &'a [Line],
    pub lakes: Option<&'a Field>,
    pub sea: Option<f32>,
    pub field: Option<&'a Field>,
    pub far: Option<&'a Field>,
    pub maps: Option<&'a Maps>,
    pub volumes: &'a [Volume],
}
const DAMP: f32 = 9.0;
impl Maps {
    pub fn wood(&self, p: Vec2) -> f32 {
        if self.cover.covers(p) {
            return self.cover.linear(p);
        }
        self.beyond.as_ref().filter(|f| f.covers(p)).map_or(0.0, |f| f.linear(p))
    }
}
impl Setting<'_> {
    pub fn facts(&self, p: Vec2, height: f32) -> Facts {
        let g = self.slope(p);
        self.facts_on(p, height, g)
    }
    pub fn slope(&self, p: Vec2) -> Vec2 {
        self.fall(p, 0.0)
    }
    pub fn fall(&self, p: Vec2, e: f32) -> Vec2 {
        let far = self.far.filter(|f| f.covers(p) && self.field.is_none_or(|f| !f.covers(p)));
        far.or(self.field).map_or(Vec2::ZERO, |f| f.fall(p, e.max(f.step)))
    }
    pub fn facts_on(&self, p: Vec2, height: f32, g: Vec2) -> Facts {
        let mut f = Facts { height, moist: 0.4, light: 1.0, down: -g.normalize_or_zero(), ..Default::default() };
        f.slope = g.length().atan().to_degrees();
        if let Some(m) = self.maps {
            (f.moist, f.light) = (m.moist.linear(p), m.light.linear(p));
            f.curve = m.curve.linear(p);
            f.cover = m.wood(p);
            if !m.moist.covers(p) {
                let edge = Vec2::new(m.moist.lo, m.moist.hi());
                let k = smooth(0.0, 260.0, p.distance(p.clamp(Vec2::splat(edge.x), Vec2::splat(edge.y))));
                f.moist += (0.4 - f.moist) * k;
                f.light += (1.0 - f.light) * k;
                f.curve *= 1.0 - k;
            }
        }
        for v in self.volumes.iter().filter(|v| v.hollow()) {
            f.moist = f.moist.max(0.8 * (1.0 - smooth(1.5, DAMP, v.beside(p.extend(height).xzy()))));
        }
        f
    }
}

#[derive(Clone, Debug)]
pub struct Mask {
    w: Where,
    rules: Vec<Rule>,
    seed: u32,
    all: bool,
}
fn span(r: Option<[f32; 2]>, x: f32, fade: f32, least: f32, most: f32) -> f32 {
    let Some([a, b]) = r else { return 1.0 };
    let f = ((b - a).abs() * fade).max(1e-4) * 0.5;
    let up = if a <= least { 1.0 } else { smooth(a - f, a + f, x) };
    let down = if b >= most { 1.0 } else { 1.0 - smooth(b - f, b + f, x) };
    up * down
}
impl Mask {
    pub fn new(w: &Where, k: &Known, seed: u32) -> Result<Self> {
        let all = w.near.iter().map(|n| (n, false)).chain(w.away.iter().map(|n| (n, true)));
        let rules = all.map(|((name, far), away)| Rule::new(name, *far, away, k)).collect::<Result<Vec<_>>>()?;
        Ok(Self { w: w.clone(), rules, seed, all: w.everywhere() })
    }
    pub fn everywhere(&self) -> bool {
        self.all
    }
    pub fn place(&self, p: Vec2) -> f32 {
        let w = &self.w;
        let mut k = 1.0;
        let soft = w.soft.max(0.01);
        if let Some(at) = w.at {
            k *= 1.0 - smooth(w.radius - soft * 0.5, w.radius + soft * 0.5, p.distance(at.into()));
        }
        if k > 0.0 && w.area.len() > 2 {
            k *= smooth(-soft * 0.5, soft * 0.5, inside(&w.area, p));
        }
        k
    }
    pub fn weight(&self, p: Vec2, f: &Facts, s: &Setting) -> f32 {
        self.measure(p, f, s, &mut || 0.0)
    }
    pub fn broken(&self, p: Vec2, f: &Facts, s: &Setting, least: f32) -> f32 {
        let much = self.w.ragged.clamp(0.0, 1.0) * (1.0 - smooth(TUFT * 0.3, TUFT, least));
        if self.all || much <= 0.0 {
            return self.weight(p, f, s);
        }
        let mut known = None;
        let mut noise = || *known.get_or_insert_with(|| fbm(p / TUFT, self.seed ^ 0x3C91, 4, 0.62, least / TUFT));
        let k = self.measure(p, f, s, &mut || (noise() * 2.2).clamp(-1.0, 1.0) * much);
        if k <= 0.0 || k >= 1.0 {
            return k;
        }
        let u = even(noise());
        let torn = smooth(u - 0.14, u + 0.14, k) * smooth(0.0, 0.12, k);
        let torn = 1.0 - (1.0 - torn) * smooth(0.0, 0.12, 1.0 - k);
        k + (torn - k) * much
    }
    fn measure(&self, p: Vec2, f: &Facts, s: &Setting, fray: &mut dyn FnMut() -> f32) -> f32 {
        if self.all {
            return 1.0;
        }
        let w = &self.w;
        let mut k = self.place(p);
        if k <= 0.0 {
            return 0.0;
        }
        k *= span(w.height, f.height, w.fade, f32::MIN, f32::MAX);
        k *= span(w.slope, f.slope, w.fade, 0.0, 90.0);
        k *= span(w.moist, f.moist, w.fade, 0.0, 1.0);
        k *= span(w.light, f.light, w.fade, 0.0, 1.0);
        k *= span(w.curve, f.curve, w.fade, -1.0, 1.0);
        k *= span(w.cover, f.cover, w.fade, 0.0, 1.0);
        if let Some([dir, wide]) = w.faces {
            let d = Vec2::new(dir.to_radians().sin(), -dir.to_radians().cos());
            let off = f.down.dot(d).clamp(-1.0, 1.0).acos().to_degrees();
            let half = wide * 0.5;
            k *= (1.0 - smooth(half * 0.8, half * 1.2 + 1.0, off)) * smooth(0.5, 4.0, f.slope);
        }
        if k > 0.0
            && let Some([size, share]) = w.noise
        {
            k *= patch(p, size, share, self.seed);
        }
        let mut close: Option<f32> = None;
        for r in &self.rules {
            if k <= 0.0 {
                return 0.0;
            }
            let c = r.close(p, f.height, s, fray);
            if r.away {
                k *= 1.0 - c;
            } else {
                close = Some(close.unwrap_or(0.0).max(c));
            }
        }
        k * close.unwrap_or(1.0)
    }
}
const TUFT: f32 = 7.0;
fn even(v: f32) -> f32 {
    1.0 / (1.0 + (-v / 0.27 * 1.702).exp())
}
pub fn patch(p: Vec2, size: f32, share: f32, seed: u32) -> f32 {
    let v = fbm(p / size.max(0.1), seed ^ 0x51AB, 3, 0.5, 0.0);
    let u = even(v);
    smooth(1.0 - share - 0.06, 1.0 - share + 0.06, u)
}
pub fn inside(area: &[[f32; 2]], p: Vec2) -> f32 {
    let (mut d, mut odd) = (f32::MAX, false);
    let mut a = Vec2::from(area[area.len() - 1]);
    for b in area {
        let b = Vec2::from(*b);
        let (e, w) = (b - a, p - a);
        d = d.min((w - e * (w.dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0)).length_squared());
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
        a = b;
    }
    if odd { d.sqrt() } else { -d.sqrt() }
}
