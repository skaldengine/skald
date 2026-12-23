//! Sichtbar machen, was sonst niemand sieht: Netz, Wege, Sichtfelder, Geräusche, Noten von Plätzen.
use super::{Ai, Phase, seek::Found};
use crate::{fx::beam, world::World};
use glam::{Quat, Vec3};
use skald_render::RibbonVert;

#[derive(Default)]
pub struct Show {
    pub mesh: bool,
    pub paths: bool,
    pub senses: bool,
    pub places: bool,
    pub cover: bool,
    /// Letzte Suche nach Plätzen und wann
    found: Vec<(f32, Vec<Found>)>,
}
/// Farbe je Flächenart: Boden, Wasser, tiefes Wasser, eigene, Tür
fn tone(area: u8) -> [f32; 3] {
    match area {
        1 => [0.1, 0.55, 0.9],
        2 => [0.1, 0.9, 0.8],
        3 => [0.5, 0.1, 0.9],
        a if a >= skald_nav::DOOR => [1.0, 0.8, 0.1],
        _ => [0.9, 0.35, 0.1],
    }
}
impl Show {
    pub fn any(&self) -> bool {
        self.mesh || self.paths || self.senses || self.places || self.cover
    }
    pub(super) fn seeks(&mut self, f: &[Found], now: f32) {
        if self.places {
            self.found.retain(|s| now - s.0 < 3.0 && now >= s.0);
            self.found.push((now, f.to_vec()));
        }
    }
}
impl World {
    /// Linien der Anzeige als leuchtende Bänder
    pub(crate) fn ai_lines(&self, out: &mut Vec<RibbonVert>) {
        if !self.ai.show.any() {
            return;
        }
        let eye = self.cam.pos;
        let k = 0.9 / self.scene.env.exposure.max(0.05);
        let mut line = |a: Vec3, b: Vec3, c: [f32; 3], wide: f32| {
            beam(out, eye, (a, b), wide, [c[0] * k, c[1] * k, c[2] * k, 1.0]);
        };
        if self.ai.show.mesh {
            self.ai.mesh_lines(self.cam.target, &mut line);
        }
        if self.ai.show.paths {
            self.path_lines(&mut line);
        }
        if self.ai.show.senses {
            self.sense_lines(&mut line);
        }
        for c in self.ai.nav.iter().filter(|_| self.ai.show.cover).flat_map(|n| n.shields(self.cam.target, 40.0)) {
            // Grün: man schaut darüber, gelb: daran vorbei, blau: gar nicht
            let tone = match (c.low, c.lean) {
                (true, _) => [0.2, 1.0, 0.3],
                (_, [false, false]) => [0.2, 0.4, 1.0],
                _ => [1.0, 0.8, 0.1],
            };
            let foot = c.at + Vec3::Y * 0.1;
            line(foot, foot + c.dir * 0.4, tone, 0.04);
            line(foot, foot + Vec3::Y * if c.low { 0.9 } else { 1.7 }, tone, 0.03);
        }
        for f in self.ai.show.found.iter().filter(|_| self.ai.show.places).flat_map(|f| &f.1) {
            let c = [1.0 - f.score, f.score, 0.1];
            line(f.at, f.at + Vec3::Y * (0.15 + f.score), c, 0.05);
        }
    }
    fn path_lines(&self, line: &mut dyn FnMut(Vec3, Vec3, [f32; 3], f32)) {
        let up = Vec3::Y * 0.12;
        for (id, m) in &self.ai.walk.list {
            let Some(e) = self.get(*id) else { continue };
            let c = match m.phase {
                Phase::Stuck | Phase::Blocked => [1.0, 0.1, 0.1],
                Phase::Hopping => [1.0, 0.7, 0.1],
                _ => [0.2, 1.0, 0.3],
            };
            let (Some(p), Some(nav)) = (&m.path, &self.ai.nav) else { continue };
            let mut last = e.pos;
            for k in nav.nets[m.net].mesh.corners(p, m.leg, e.pos, 24, true) {
                line(last + up, k.at + up, c, 0.035);
                last = k.at;
            }
            line(last, last + Vec3::Y * 0.6, c, 0.05);
        }
    }
    fn sense_lines(&self, line: &mut dyn FnMut(Vec3, Vec3, [f32; 3], f32)) {
        let s = &self.ai.senses;
        for (id, d) in &s.list {
            let Some(e) = self.get(*id) else { continue };
            let level = s.tracks.iter().filter(|t| t.0.0 == *id).map(|t| t.1.aware).fold(0.0, f32::max);
            let c = [0.3 + level, 0.9 - 0.8 * level, 0.15];
            let ahead =
                |a: f32| e.pos + Vec3::Y * 0.15 + e.rot * Quat::from_rotation_y(a) * Vec3::NEG_Z * d.range * 0.35;
            let half = d.fov.to_radians() * 0.5;
            let arc = |k: i32| ahead(half * (k as f32 / 6.0));
            let own = e.pos + Vec3::Y * 0.15;
            line(own, arc(-6), c, 0.025);
            line(own, arc(6), c, 0.025);
            (-6..6).for_each(|k| line(arc(k), arc(k + 1), c, 0.025));
        }
        for ((who, _), t) in &s.tracks {
            let Some(e) = self.get(*who) else { continue };
            let c = if t.seen { [1.0, 0.15, 0.1] } else { [1.0, 0.7, 0.1] };
            line(e.pos + Vec3::Y * 1.6, t.at + Vec3::Y, c, 0.02 + 0.03 * t.aware);
        }
        for h in &s.heard {
            line(h.from, h.from + Vec3::Y * (0.4 + 1.4 * h.loud), [0.6, 0.3, 1.0], 0.04);
        }
    }
}
impl Ai {
    fn mesh_lines(&self, at: Vec3, line: &mut dyn FnMut(Vec3, Vec3, [f32; 3], f32)) {
        let Some(n) = &self.nav else { return };
        let up = Vec3::Y * 0.07;
        for (a, b, area, wall) in n.nets[0].mesh.lines(at, 40.0) {
            let c = if wall { [1.0, 0.25, 0.15] } else { tone(area).map(|v| v * 0.5) };
            line(a + up, b + up, c, if wall { 0.03 } else { 0.018 });
        }
        for j in n.nets[0].mesh.jumps().filter(|j| j.from.distance(at) < 40.0) {
            let top = Vec3::Y * (0.5 + (j.to.y - j.from.y).max(0.0));
            let mid = j.from.lerp(j.to, 0.5).with_y(j.from.y) + top;
            line(j.from, mid, [1.0, 0.6, 0.1], 0.02);
            line(mid, j.to, [1.0, 0.6, 0.1], 0.02);
        }
    }
}
