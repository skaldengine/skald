//! Wo Dinge zu einem Zeitpunkt der Zwischenszene stehen: wie in der Szene, oder wohin ihre Spuren sie gebracht haben.
use super::{cut::text, eval::vec};
use crate::pose;
use glam::Vec3;
use skald_core::{
    tick::Staged,
    world::{Entity, World},
};
use skald_edit::Value;

pub struct Set<'a> {
    pub w: &'a World,
    pub now: &'a [Staged],
}
/// `"name:knochen"` in seine Teile
pub fn split(name: &str) -> (&str, &str) {
    name.split_once(':').unwrap_or((name, ""))
}
pub fn ahead(yaw: f32) -> Vec3 {
    let r = yaw.to_radians();
    Vec3::new(-r.sin(), 0.0, -r.cos())
}
/// Wohin etwas auf dem Kompass blickt
pub fn yaw_of(e: &Entity) -> f32 {
    let f = e.rot * Vec3::NEG_Z;
    e.char.as_ref().map_or((-f.x).atan2(-f.z).to_degrees(), |c| c.yaw)
}
impl<'a> Set<'a> {
    fn find(&self, name: &str) -> Option<(&'a Entity, Option<&'a Staged>)> {
        let e = self.w.get(self.w.find(name)?)?;
        Some((e, self.now.iter().find(|s| s.id == e.id)))
    }
    /// Ort eines Dings oder eines Knochens. Knochen stehen noch im letzten Bild, der Weg seither kommt dazu
    pub fn spot(&self, name: &str) -> Option<Vec3> {
        let (name, bone) = split(name);
        let (e, s) = self.find(name)?;
        let last = e.prev.w_axis.truncate();
        let pos = match s {
            // Woran es hängt, weiß erst das Bild
            Some(s) if s.hang.is_some() => last,
            Some(s) => s.pos.unwrap_or(e.pos),
            None => e.pos,
        };
        let bone = Some(bone).filter(|b| !b.is_empty()).and_then(|b| e.char.as_ref()?.anim.bone_pos(b));
        Some(bone.map_or(pos, |b| b + pos - last))
    }
    pub fn yaw(&self, name: &str) -> f32 {
        self.find(split(name).0).map_or(0.0, |(e, s)| s.and_then(|s| s.yaw).unwrap_or_else(|| yaw_of(e)))
    }
    /// `"name"`, `"name:knochen"` oder eine Stelle
    pub fn point(&self, v: &Value, key: &str, off: &str) -> Option<Vec3> {
        let p = v.get(key)?;
        let Some(name) = p.as_str() else { return pose::vec3(p) };
        Some(self.spot(name)? + vec(v, off).unwrap_or(Vec3::ZERO))
    }
    /// Eine Stelle in den Achsen des Dings, mit dem die Kamera dieser Einstellung fährt
    pub fn ride(&self, shot: &Value, p: Vec3) -> Vec3 {
        let on = text(shot, "on");
        let Some(at) = Some(on).filter(|n| !n.is_empty()).and_then(|n| self.spot(n)) else { return p };
        let f = ahead(self.yaw(on));
        at + f.cross(Vec3::Y) * p.x + Vec3::Y * p.y - f * p.z
    }
}
