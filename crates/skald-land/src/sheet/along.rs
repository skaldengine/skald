//! Dinge in gleichen Abständen entlang einer Linie: Pfosten, Laternen, Bäume einer Allee.
use crate::{
    desc::AlongDesc,
    land::{Land, Use, lean},
    line::Line,
    noise::{hash, next},
};
use glam::{Vec2, Vec3, Vec3Swizzles};

/// Wie ein Ding steht, Winkel in Grad wie in einer Szene
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub scale: f32,
}
impl Land {
    pub fn along(&self, l: &Line, d: &AlongDesc) -> Vec<Stand> {
        let long = l.way.length();
        let to = if d.to > 0.0 { d.to.min(long) } else { long + d.to };
        let every = d.every.max(0.2);
        let n = ((to - d.from) / every).max(0.0) as usize;
        // Auf einem Rundkurs steht am Ende schon das erste
        let n = if l.way.closed() && d.from + n as f32 * every > long - every * 0.5 { n.max(1) - 1 } else { n };
        let seed = self.desc.seed ^ l.name.bytes().fold(7, |h: u32, b| h.wrapping_mul(31).wrapping_add(b as u32));
        (0..=n)
            .map(|k| {
                let mut dice = hash(k as i32, d.side.to_bits() as i32, seed);
                let mut luck = || (next(&mut dice) - 0.5) * 2.0 * d.jitter;
                let s = d.from + k as f32 * every + luck() * every * 0.4;
                let p = l.way.at(s);
                let flat = Vec2::new(p.dir.x, p.dir.z).normalize_or(Vec2::NEG_Y);
                let at = p.pos.xz() + Vec2::new(-flat.y, flat.x) * (d.side + luck() * 0.5);
                let half = p.width * 0.5;
                let on_road = d.side.abs() <= half && half > 0.0;
                let air = l.kind == crate::desc::SplineKind::Cable;
                let y = if air {
                    p.pos.y
                } else if on_road {
                    p.pos.y + lean(&p, l.desc.crown(), d.side)
                } else {
                    self.height(at, self.desc.cell, Use::Walk)
                };
                // Vorn ist −z, positives Gieren dreht nach links
                let yaw = (-flat.x).atan2(-flat.y).to_degrees() + d.turn + luck() * 180.0 * d.jitter;
                Stand {
                    pos: Vec3::new(at.x, y - d.sink * d.scale, at.y),
                    yaw,
                    pitch: if d.pitch { p.grade.atan().to_degrees() } else { 0.0 },
                    scale: d.scale * (1.0 + luck() * 0.15),
                }
            })
            .collect()
    }
}
