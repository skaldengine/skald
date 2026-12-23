//! Zum Ansehen: Skelett, stehende Füße, Wege und Zustand einer Figur als Linien in der Welt (Ansicht `debug 8`).
use super::super::animator::Animator;
use glam::{Quat, Vec3};
use skald_asset::motion::Spot;

/// Eine Linie in der Welt, `wide` in Pixeln bei 1080 Zeilen
pub struct Mark {
    pub a: Vec3,
    pub b: Vec3,
    pub wide: f32,
    pub color: [f32; 4],
}
const LEFT: [f32; 4] = [0.25, 0.62, 1.0, 1.0];
const RIGHT: [f32; 4] = [1.0, 0.5, 0.16, 1.0];
const MID: [f32; 4] = [0.92, 0.92, 0.92, 1.0];
const STAND: [f32; 4] = [0.2, 1.0, 0.35, 1.0];
const WANT: [f32; 4] = [1.0, 0.9, 0.2, 1.0];
const HAVE: [f32; 4] = [0.9, 0.25, 0.95, 1.0];

impl Animator {
    /// Linien und eine Zeile Text. `pos`: Platz der Figur
    pub fn marks(&self, pos: Vec3, out: &mut Vec<Mark>) -> String {
        for (k, p) in self.rig.parent.iter().enumerate().filter(|(_, p)| **p >= 0) {
            let (a, b, n) = (self.global[*p as usize].1, self.global[k].1, &self.rig.names[k]);
            let color = if n.ends_with("_l") {
                LEFT
            } else if n.ends_with("_r") {
                RIGHT
            } else {
                MID
            };
            out.push(Mark { a, b, wide: 3.0, color });
        }
        let Some(m) = &self.motion else { return String::new() };
        for at in m.plants.iter().filter_map(|p| p.standing()) {
            ring(at.with_y(self.lowest(pos.y)), 0.09, STAND, out);
        }
        // Platz im Spiel und gezeigte Figur können kurz auseinander liegen
        ring(pos, 0.3, [1.0, 1.0, 1.0, 0.35], out);
        let Some(r) = m.base.as_ref().map(|b| b.report()) else { return String::new() };
        let u = self.rig.unit();
        let from = Spot { pos: pos + m.drift.pos, yaw: m.place_yaw() + m.drift.yaw };
        for (way, color) in [(&r.want, WANT), (&r.have, HAVE)] {
            let mut a = from.pos;
            for s in way {
                let b = from.then(Spot { pos: s.pos * u, yaw: s.yaw });
                let ahead = Quat::from_rotation_y(b.yaw) * Vec3::NEG_Z * 0.22;
                out.push(Mark { a, b: b.pos, wide: 3.5, color });
                out.push(Mark { a: b.pos, b: b.pos + ahead, wide: 2.0, color });
                a = b.pos;
            }
        }
        let first = self.layers.iter().map(|l| format!("{} {:.2}", l.clip.name, l.t)).collect::<Vec<_>>().join(" + ");
        let base = format!("{}  {} {:.2}", r.state, r.take, r.t);
        if first.is_empty() { base } else { format!("{first}  |  {base}") }
    }
    /// Höhe des Bodens unter den Füßen, ungefähr
    fn lowest(&self, floor: f32) -> f32 {
        let low = self.global.iter().map(|g| g.1.y).fold(f32::MAX, f32::min);
        if (low - floor).abs() < 0.5 { low.min(floor + 0.3) } else { floor }
    }
}
fn ring(at: Vec3, r: f32, color: [f32; 4], out: &mut Vec<Mark>) {
    let p = |k: i32| at + Quat::from_rotation_y(k as f32 / 12.0 * std::f32::consts::TAU) * Vec3::X * r + Vec3::Y * 0.01;
    out.extend((0..12).map(|k| Mark { a: p(k), b: p(k + 1), wide: 3.0, color }));
}
