use super::Nav;
use crate::world::World;
use glam::Vec3;

impl Nav {
    pub fn flaws(&self, w: &World) -> Vec<String> {
        let mut out = vec![];
        if !w.scene.zone.is_empty() {
            return out;
        }
        for d in self.doors.iter().filter(|d| d.id == 0) {
            let n = &d.desc.name;
            out.push(format!("[[nav.door]] '{n}': the scene has no fixed entity with this name and a collider"));
        }
        let on = |p: Vec3| self.nets.iter().any(|n| n.mesh.nearest(p, 0.8, 1.2).is_some());
        for h in &self.desc.link {
            for p in [h.from, h.to].into_iter().filter(|p| !on(*p) && !self.unknown(*p)) {
                out.push(format!("[[nav.link]]: {p} is not on the navigation mesh. Move this end to open ground"));
            }
        }
        out
    }
}
