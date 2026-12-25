//! Feste Kamerafahrten eines Spiels aus `calm.toml`, an denen `skald calm` die Ruhe des Bildes misst.
use crate::engine::Engine;
use anyhow::{Result, ensure};
use glam::{EulerRot, Quat, Vec2, Vec3};
use serde::Deserialize;
use skald_core::assets::Assets;
use skald_render::Camera;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    path: Vec<Path>,
}
/// Ohne `walk`, `turn`, `look`, `cam` und `target` filmt die Kamera des Spiels
#[derive(Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Path {
    pub name: String,
    pub scene: String,
    /// Spielzeit am Anfang der Fahrt in Sekunden
    #[serde(default)]
    pub at: f32,
    #[serde(default)]
    pub eval: String,
    pub bot: Option<String>,
    /// Anfang der Fahrt. Fehlt er, der Blick des Spiels in diesem Moment
    pub cam: Option<Vec3>,
    pub target: Option<Vec3>,
    pub fov: Option<f32>,
    /// Blick vorher drehen: nach rechts, nach oben, in Grad
    pub look: Option<Vec2>,
    /// Meter in der Sekunde nach rechts, oben und vorn
    pub walk: Option<Vec3>,
    /// Grad in der Sekunde nach rechts und oben
    pub turn: Option<Vec2>,
    /// Ohne Wind
    #[serde(default)]
    pub still: bool,
}

/// Fahrten des Spiels, auf Wunsch nur die genannten
pub fn load(a: &Assets, only: &[String]) -> Result<Vec<Path>> {
    ensure!(
        skald_files::exists(a.game.join("calm.toml")),
        "The game has no calm.toml with camera paths, see: skald docs calm"
    );
    let all = a.toml::<File>("calm.toml")?.path;
    let names = all.iter().map(|p| p.name.clone()).collect::<Vec<_>>().join(", ");
    for o in only {
        ensure!(all.iter().any(|p| p.name == *o), "calm.toml has no path '{o}'. Available: {names}");
    }
    Ok(all.into_iter().filter(|p| only.is_empty() || only.contains(&p.name)).collect())
}

/// Der Blick am Anfang einer Fahrt
#[derive(Clone, Copy)]
pub struct Begin {
    pos: Vec3,
    /// Nach rechts und nach oben, in Bogenmaß
    dir: Vec2,
    fov: f32,
    free: bool,
}
impl Path {
    /// `e` steht am Anfang der Fahrt
    pub fn begin(&self, e: &Engine) -> Begin {
        let c = e.game.world.borrow().cam;
        let pos = self.cam.unwrap_or(c.pos);
        let to = (self.target.unwrap_or(if self.cam.is_some() { pos + c.target - c.pos } else { c.target }) - pos)
            .normalize_or(Vec3::NEG_Z);
        let look = self.look.unwrap_or_default();
        let dir = Vec2::new(to.x.atan2(-to.z), to.y.asin()) + Vec2::new(look.x, look.y) * std::f32::consts::PI / 180.0;
        let free = [self.cam.is_some(), self.target.is_some(), self.look.is_some(), self.turn.is_some()];
        Begin { pos, dir, fov: self.fov.unwrap_or(c.fov), free: free.contains(&true) || self.walk.is_some() }
    }
    /// Die Kamera des Spiels nach so vielen Sekunden dorthin stellen, wo die Fahrt gerade ist
    pub fn place(&self, b: &Begin, t: f32, c: &mut Camera) {
        if !b.free {
            return;
        }
        let turn = self.turn.unwrap_or_default() * t;
        let dir = b.dir + turn * std::f32::consts::PI / 180.0;
        let ahead = |d: Vec2| Quat::from_euler(EulerRot::YXZ, -d.x, d.y.clamp(-1.5, 1.5), 0.0) * Vec3::NEG_Z;
        let flat = ahead(Vec2::new(b.dir.x, 0.0));
        let w = self.walk.unwrap_or_default() * t;
        let pos = b.pos + flat.cross(Vec3::Y) * w.x + Vec3::Y * w.y + flat * w.z;
        (c.pos, c.target, c.fov) = (pos, pos + ahead(dir) * 10.0, b.fov);
        (c.roll, c.sway, c.see_through, c.see_plants, c.aperture) = (0.0, 0.0, 0.0, 0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn right_is_right_and_up_is_up() {
        let p = Path { turn: Some(Vec2::new(90.0, 0.0)), walk: Some(Vec3::new(1.0, 0.0, 2.0)), ..Default::default() };
        let b = Begin { pos: Vec3::ZERO, dir: Vec2::ZERO, fov: 50.0, free: true };
        let mut c = Camera::default();
        p.place(&b, 1.0, &mut c);
        assert!(c.pos.distance(Vec3::new(1.0, 0.0, -2.0)) < 1e-5);
        assert!((c.target - c.pos).distance(Vec3::X * 10.0) < 1e-4);
        let up = Path { look: Some(Vec2::ZERO), turn: Some(Vec2::new(0.0, 45.0)), ..Default::default() };
        up.place(&b, 1.0, &mut c);
        assert!(c.target.y > 7.0);
    }
}
