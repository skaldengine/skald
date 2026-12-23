//! Schichten, die an jeder Stelle für sich gelten. Sie werden für jeden Punkt des Bodens gerechnet, bis hinunter zu
//! 25 cm, und auch außerhalb des Landes bis zum Horizont.
use super::Strokes;
use crate::{
    desc::{Blend, Knot, LayerDesc, LayerKind, SplineDesc},
    field::Field,
    image::Heights,
    mask::{Mask, Setting, inside},
    noise::{fbm, ribs, ridges, smooth},
    way::Way,
};
use anyhow::{Context, Result};
use glam::Vec2;

enum Kind {
    Hills,
    Mountains,
    Rough,
    Crags,
    /// Richtung des Gefälles durch die Größe des Landes
    Tilt {
        along: Vec2,
    },
    Peak {
        at: Vec2,
        radius: f32,
    },
    /// Zielhöhe und Lage
    Plateau {
        level: f32,
        at: Vec2,
        radius: f32,
    },
    Valley(Way),
    Terraces,
    Cliff(Way),
    SeaFloor {
        half: f32,
        sea: f32,
    },
    Image(Heights),
    Strokes(Strokes),
}
pub(crate) struct Form {
    pub d: LayerDesc,
    pub mask: Mask,
    seed: u32,
    kind: Kind,
}
/// Was eine Schicht zum Entstehen braucht
pub(crate) struct Ground<'a> {
    pub size: f32,
    pub sea: Option<f32>,
    /// Höhe vor dieser Schicht
    pub height: &'a dyn Fn(Vec2) -> f32,
    pub image: &'a dyn Fn(&LayerDesc) -> Result<Heights>,
}
fn line(d: &LayerDesc) -> Result<Way> {
    let k = |p: &[f32; 2]| format!("{} {}\n", p[0], p[1]);
    let s = SplineDesc { name: d.name.clone(), rows: d.line()?.iter().map(k).collect(), ..Default::default() };
    debug_assert!(s.knots().is_ok_and(|k: Vec<Knot>| k.len() > 1));
    Way::new(&s, |_, _| 0.0)
}

impl Form {
    pub fn new(d: &LayerDesc, mask: Mask, seed: u32, g: &Ground) -> Result<Self> {
        use LayerKind::*;
        let kind = match d.kind {
            Tilt => {
                let to = d.angle.unwrap_or(180.0).to_radians();
                Kind::Tilt { along: Vec2::new(to.sin(), -to.cos()) / g.size.max(1.0) }
            }
            Hills => Kind::Hills,
            Mountains => Kind::Mountains,
            Rough => Kind::Rough,
            Crags => Kind::Crags,
            Peak => Kind::Peak { at: d.at.context("at")?.into(), radius: d.radius.unwrap_or(600.0).max(1.0) },
            Plateau => {
                let at = d.at.map(Vec2::from).unwrap_or_else(|| {
                    d.area.iter().map(|p| Vec2::from(*p)).sum::<Vec2>() / d.area.len().max(1) as f32
                });
                let level = d.height.map_or_else(|| (g.height)(at), |h| h.both()[1]);
                Kind::Plateau { level, at, radius: d.radius.unwrap_or(120.0) }
            }
            Valley => Kind::Valley(line(d)?),
            Terraces => Kind::Terraces,
            Cliff => Kind::Cliff(line(d)?),
            SeaFloor => Kind::SeaFloor { half: g.size * 0.5, sea: g.sea.unwrap_or(0.0) },
            Image => Kind::Image((g.image)(d)?),
            Strokes => Kind::Strokes(super::Strokes::new(d)?),
            Erosion | Slump | Smooth | River | Lake => anyhow::bail!("{:?} needs the whole land", d.kind),
        };
        Ok(Self { d: d.clone(), mask, seed, kind })
    }
    /// Höhe, die sie vom Boden davor übernahm: Eine Ebene ohne eigene Höhe liegt so hoch wie das, worauf sie entstand
    pub fn level(&self) -> f32 {
        if let Kind::Plateau { level, .. } = &self.kind { *level } else { 0.0 }
    }
    /// Verändert sie die Höhe? Pinsel für Boden und Pflanzen tun es nicht
    pub fn shapes(&self) -> bool {
        !matches!(&self.kind, Kind::Strokes(s) if !s.shapes())
    }
    /// Höhe nach dieser Schicht. `least`: Kleiner als das (in Metern) bleibt weg, so grob ist das Gitter dort
    pub fn apply(&self, p: Vec2, h: f32, least: f32, s: &Setting) -> f32 {
        let k = if self.mask.everywhere() {
            1.0
        } else {
            if self.mask.place(p) <= 0.0 {
                return h;
            }
            self.mask.weight(p, &s.facts(p, h), s)
        } * self.d.strength;
        if k == 0.0 {
            return h;
        }
        // Diese Arten wissen selbst, was aus der Höhe wird
        let direct = |new: f32| h + (new - h) * k;
        let d = &self.d;
        let v = match &self.kind {
            Kind::Hills => {
                let size = d.size.unwrap_or(400.0).max(0.1);
                let v = fbm(p / size, self.seed, d.octaves.unwrap_or(5), d.rough.unwrap_or(0.5), least / size);
                d.tall(40.0) * (0.5 + v * 0.85)
            }
            Kind::Mountains => {
                let size = d.size.unwrap_or(1800.0).max(0.1) * 1.4;
                let bend = d.warp.unwrap_or(0.35) * size;
                let q = p / (size * 1.4);
                let off =
                    Vec2::new(fbm(q, self.seed ^ 0xA1, 3, 0.5, 0.0), fbm(q + 31.7, self.seed ^ 0xB2, 3, 0.5, 0.0));
                let q = (p + off * bend * 0.7) / size;
                let r = ridges(q, self.seed, d.octaves.unwrap_or(7), d.sharp.unwrap_or(1.0), least / size);
                // Unten weit und sanft gewellt, oben steil
                let t = ((r - 0.16) / 0.68).max(0.0);
                let floor = fbm(p / (size * 0.16), self.seed ^ 0xC3, 4, 0.5, least / (size * 0.16)) * 0.035;
                d.tall(500.0) * (t * t.min(1.0).sqrt() + floor)
            }
            Kind::Rough => {
                let size = d.size.unwrap_or(6.0).max(0.1);
                d.tall(0.35) * fbm(p / size, self.seed, d.octaves.unwrap_or(4), d.rough.unwrap_or(0.5), least / size)
            }
            Kind::Crags => {
                let (size, tall) = (d.size.unwrap_or(16.0).max(0.1), d.tall(4.0));
                // Dem Hang folgen, nicht jeder Rinne, die der Regen schon hineingrub
                let g = s.fall(p, size * 0.6);
                let from = d.angle.unwrap_or(34.0);
                let steep = smooth(from - 7.0, from + 9.0, g.length().atan().to_degrees());
                if steep <= 0.0 {
                    return h;
                }
                let v = ribs(p / size, g * size, tall, self.seed, d.octaves.unwrap_or(3), least / size);
                // Scharf: breite Rippen mit engen Rinnen dazwischen
                let sharp = d.sharp.unwrap_or(0.6).clamp(0.0, 1.0);
                let v = v + (1.0 - (1.0 - v) * (1.0 - v) * 0.5 - v) * sharp;
                let uneven = 0.6 + 0.8 * fbm(p / (size * 6.0), self.seed ^ 0x77, 2, 0.5, 0.0);
                tall * 0.5 * v * steep * uneven.max(0.0)
            }
            Kind::Peak { at, radius } => {
                let t = 1.0 - p.distance(*at) / radius;
                if t <= 0.0 {
                    return h;
                }
                let sharp = d.sharp.unwrap_or(1.0);
                let r = ridges(p / (radius * 0.55), self.seed, 7, 1.0, least / (radius * 0.55));
                let side = (1.0 - t) * t * 4.0;
                let t = t.powf(1.0 + sharp * 0.7) * smooth(0.0, 0.25, t);
                d.tall(400.0) * t * (1.0 + (r - 0.62) * 1.5 * side.min(1.0))
            }
            // Weit draußen hört das Gefälle auf, sonst läge der Horizont im Boden oder in den Wolken
            Kind::Tilt { along } => {
                let t = p.dot(*along);
                -d.tall(50.0) * t / (1.0 + (t * 0.9).powi(4)).powf(0.25)
            }
            Kind::Plateau { level, at, radius } => {
                let soft = d.soft.unwrap_or(40.0).max(0.1);
                let e = if d.area.len() > 2 { inside(&d.area, p) } else { radius - p.distance(*at) };
                return direct(h + (level - h) * smooth(-soft, 0.0, e));
            }
            Kind::Valley(way) => {
                let half = d.wide(200.0) * 0.5;
                let Some(n) = way.within(p, half) else { return h };
                let edge = 1.0 - d.soft.unwrap_or(1.0).clamp(0.05, 1.0);
                -d.depth.unwrap_or(60.0) * (1.0 - smooth(edge, 1.0, n.away / half))
            }
            Kind::Terraces => {
                let step = d.step.unwrap_or(12.0).max(0.1);
                let broken = d.broken.unwrap_or(0.5).clamp(0.0, 1.0);
                let raw = h / step + fbm(p / (step * 9.0), self.seed, 3, 0.5, 0.0) * (0.6 + broken * 1.4);
                // Bänke sind verschieden hoch, und keine läuft um den ganzen Berg
                let t = raw + (raw * 2.3).sin() * 0.3 * broken;
                let wide = 1.0 + (raw * 2.3).cos() * 0.69 * broken;
                let (n, f) = (t.floor(), t - t.floor());
                let here = if broken > 0.0 {
                    let seed = self.seed.wrapping_add(n as i32 as u32 * 131);
                    crate::mask::patch(p, step * 5.0, 1.0 - broken * 0.85, seed)
                } else {
                    1.0
                };
                let sharp = d.sharp.unwrap_or(0.7).clamp(0.0, 1.0);
                let half = 0.5 - sharp * 0.44;
                return direct(h + (n + smooth(0.5 - half, 0.5 + half, f) - t) * step * sharp * here / wide);
            }
            Kind::Cliff(way) => {
                let tall = d.tall(30.0);
                let far = tall.abs() * 14.0 + 40.0;
                let Some(n) = way.within(p, far) else { return h };
                let soft = d.soft.unwrap_or(4.0).max(0.2);
                let end = 1.0 - smooth(0.0, tall.abs() * 3.0 + 1.0, (n.away - n.side.abs()).max(0.0));
                let end = end * (1.0 - smooth(far * 0.3, far, n.away));
                // Abseits der Kante ist es oben oder unten, egal wie sie genau läuft
                if n.side.abs() > tall.abs() * 0.6 + soft * 6.0 {
                    let v = if n.side > 0.0 { -tall * end } else { 0.0 };
                    return self.blend(h, v, k);
                }
                let bite = fbm(p / (tall.abs() * 0.9 + 2.0), self.seed, 5, 0.55, 0.0) * tall.abs() * 0.35;
                -tall * self.ledges(p, n.side + bite, soft, tall.abs()) * end
            }
            Kind::SeaFloor { half, sea } => {
                let q = p / half;
                let r = (q.x.powi(4) + q.y.powi(4)).powf(0.25);
                let wide = d.wide(500.0).max(0.1);
                let bend = fbm(p / (wide * 1.3), self.seed, 5, 0.5, least / wide) * wide * 0.55;
                let e = (1.0 - r) * half + bend - wide * 0.3;
                let deep = sea - d.depth.unwrap_or(40.0);
                return direct(h + (deep - h) * (1.0 - smooth(-wide * 0.25, wide * 0.7, e)));
            }
            Kind::Image(i) => i.at(p),
            Kind::Strokes(all) => return direct(all.apply(p, h, || calm(s.field, p, h))),
        };
        self.blend(h, v, k)
    }
    fn blend(&self, h: f32, v: f32, k: f32) -> f32 {
        let direct = |new: f32| h + (new - h) * k;
        match self.d.blend {
            Blend::Add => h + v * k,
            Blend::Set => direct(v),
            Blend::Max => direct(h.max(v)),
            Blend::Min => direct(h.min(v)),
        }
    }
    /// Wie weit eine Wand an dieser Stelle schon gefallen ist, 0 bis 1. Sie fällt in Absätzen, die vor- und
    /// zurückspringen, zusammenlaufen und wieder aufhören
    fn ledges(&self, p: Vec2, side: f32, soft: f32, tall: f32) -> f32 {
        let broken = self.d.broken.unwrap_or(0.5).clamp(0.0, 1.0);
        let count = if broken > 0.0 { (tall / 8.0).round().clamp(1.0, 5.0) } else { 1.0 };
        let (half, size) = (soft * 0.5 / count.sqrt(), tall * 0.55 + 2.0);
        let sum: f32 = (0..count as i32)
            .map(|i| {
                let jut = fbm(p / size, self.seed ^ (0x51 + i as u32 * 97), 4, 0.5, 0.0) * soft * 2.2 * broken;
                let back = (i as f32 - (count - 1.0) * 0.5) * soft * 0.7 * broken;
                smooth(-half, half, side + jut - back)
            })
            .sum();
        sum / count
    }
    pub fn strokes(&self) -> Option<&Strokes> {
        match &self.kind {
            Kind::Strokes(s) => Some(s),
            _ => None,
        }
    }
}
/// Mittlere Höhe um eine Stelle, zu der ein glättender Pinsel zieht
fn calm(f: Option<&Field>, p: Vec2, h: f32) -> f32 {
    let Some(f) = f else { return h };
    let r = f.step * 3.0;
    let ring = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|d| f.linear(p + d * r));
    (f.linear(p) + ring.iter().sum::<f32>()) / 5.0
}
