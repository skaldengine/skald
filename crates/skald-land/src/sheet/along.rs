use crate::{
    desc::AlongDesc,
    land::{Land, Use, lean},
    line::Line,
    noise::{hash, next},
};
use glam::{Vec2, Vec3, Vec3Swizzles};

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
        let n = if l.way.closed() && d.from + n as f32 * every > long - every * 0.5 { n.max(1) - 1 } else { n };
        let seed = self.desc.seed ^ l.name.bytes().fold(7, |h: u32, b| h.wrapping_mul(31).wrapping_add(b as u32));
        (0..=n)
            .filter_map(|k| {
                let mut dice = hash(k as i32, d.side.to_bits() as i32, seed);
                let mut luck = || (next(&mut dice) - 0.5) * 2.0 * d.jitter;
                let s = d.from + k as f32 * every + luck() * every * 0.4;
                let p = l.way.at(s);
                let flat = Vec2::new(p.dir.x, p.dir.z).normalize_or(Vec2::NEG_Y);
                let at = p.pos.xz() + Vec2::new(-flat.y, flat.x) * (d.side + luck() * 0.5);
                let half = p.width * 0.5;
                let on_road = d.side.abs() <= half && half > 0.0;
                let air = l.kind == crate::desc::SplineKind::Cable;
                if on_road && l.yields.iter().any(|i| self.lines[*i].under(at) > 0.0) {
                    return None;
                }
                let y = if air {
                    p.pos.y
                } else if on_road {
                    let y = p.pos.y + lean(&p, l.desc.crown(), d.side);
                    self.settle(l, Vec3::new(at.x, y, at.y), 0.0).y
                } else {
                    self.height(at, self.desc.cell, Use::Walk)
                };
                let yaw = (-flat.x).atan2(-flat.y).to_degrees() + d.turn + luck() * 180.0 * d.jitter;
                Some(Stand {
                    pos: Vec3::new(at.x, y - d.sink * d.scale, at.y),
                    yaw,
                    pitch: if d.pitch { p.grade.atan().to_degrees() } else { 0.0 },
                    scale: d.scale * (1.0 + luck() * 0.15),
                })
            })
            .collect()
    }
}
