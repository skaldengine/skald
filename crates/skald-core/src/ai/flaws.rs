//! Fehler in `[nav]`, die erst die fertige Szene zeigt: Türen ohne Ding, Plätze und Leitern abseits des Netzes.
use super::Nav;
use crate::world::World;
use glam::Vec3;

impl Nav {
    /// Jeder Fehler als Satz für `skald check`
    pub fn flaws(&self, w: &World) -> Vec<String> {
        let mut out = vec![];
        // Zonen können noch bringen, was jetzt fehlt
        if !w.scene.zone.is_empty() {
            return out;
        }
        for d in self.doors.iter().filter(|d| d.id == 0) {
            let n = &d.desc.name;
            out.push(format!("[[nav.door]] '{n}': the scene has no fixed entity with this name and a collider"));
        }
        let on = |p: Vec3| self.nets.iter().any(|n| n.mesh.nearest(p, 0.8, 1.2).is_some());
        for s in &self.desc.spot {
            let around = |k: i32| s.pos + glam::Quat::from_rotation_y(k as f32 * 0.785) * Vec3::Z * s.ring;
            if !(0..8).any(|k| on(around(k))) {
                let name = if s.name.is_empty() { &s.kind } else { &s.name };
                out.push(format!(
                    "[[nav.spot]] '{name}' at {} is not on the navigation mesh. Move it to open ground",
                    s.pos
                ));
            }
        }
        for h in &self.desc.link {
            for p in [h.from, h.to].into_iter().filter(|p| !on(*p)) {
                out.push(format!("[[nav.link]]: {p} is not on the navigation mesh. Move this end to open ground"));
            }
        }
        out
    }
}
