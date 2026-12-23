//! Das Bild beschreiben: Kamera mit Wackeln, Dunst, Luftzug. Lichter und Netze kommen aus `lights` und `instances`.
use super::{Char, Entity, World};
use glam::Vec3;
use skald_render::{Camera, MistGpu, Tread, View};
use std::collections::HashMap;

impl World {
    /// Bild beschreiben. `slot` liefert zu Figuren die Nummer ihres verformbaren Netzes.
    pub fn view(&self, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>) -> View {
        let cam = self.shaken();
        let (lights, fires) = self.lights();
        let (env, air) = self.air();
        View {
            cam,
            env,
            air,
            time: self.clock(),
            dt: self.dt.max(1e-4),
            fade: self.fade,
            cut: self.cut,
            instances: self.instances(mesh, slot),
            lights,
            fires,
            particles: self.fx.view(1.0 - self.desk.fewer[1]),
            ribbons: self.fx.ribbons(cam.pos, &|x, z| self.surface(x, z)),
            stamps: self.stamps.clone(),
            ui: self.ui.items.clone(),
            water: self.water.clone(),
            drops: self.drops.clone(),
            mists: self.mists(),
            treads: self.treads(),
            backdrop: self.desk.backdrop,
            ..Default::default()
        }
    }
    /// Kamera mit dem Wackeln von `cam:shake`
    fn shaken(&self) -> Camera {
        let mut cam = self.cam;
        cam.focus = self.focus();
        cam.fov = self.desk.fov(cam.fov);
        let shake = self.shake * self.desk.settings.shake().sqrt();
        if shake > 0.0 {
            let (t, a) = (self.time * 31.0 + self.shake * 9.0, shake * shake);
            let n = |k: f32| (t * k).sin() * 0.6 + (t * k * 1.73 + k).sin() * 0.4;
            cam.target += Vec3::new(n(1.0), n(1.31), n(0.83)) * a * 0.10;
            cam.pos += Vec3::new(n(0.7), n(1.17), n(1.05)) * a * 0.035;
            cam.roll += n(0.9) * a * 1.1;
        }
        cam
    }
    fn mists(&self) -> Vec<MistGpu> {
        self.places()
            .flat_map(|s| &s.mist)
            .map(|m| MistGpu {
                pos: m.pos.into(),
                density: m.density,
                size: m.size.max(Vec3::splat(0.1)).into(),
                rise: m.rise,
            })
            .collect()
    }
    /// Füße und Flügel, denen Pflanzen nachgeben
    fn treads(&self) -> Vec<Tread> {
        let mut out = vec![];
        for e in self.entities.iter().filter(|e| e.visible) {
            let Some(c) = &e.char else { continue };
            if c.anim.rig.free.is_none() {
                out.push(Tread {
                    pos: e.pos.into(),
                    radius: 0.30 + c.desc.radius * 1.4 * e.scale.x,
                    vel: c.vel.into(),
                    gust: 0.0,
                });
            } else if c.anim.line.at.len() > 3 {
                out.extend(gusts(e, c));
            }
        }
        out
    }
}
/// Große Leiber ziehen Luft mit: drei Stellen vom Hals zum Schwanz
fn gusts(e: &Entity, c: &Char) -> [Tread; 3] {
    let (at, v0) = (&c.anim.line.at, c.vel.length());
    [1, at.len() / 3, at.len() * 2 / 3].map(|k| Tread {
        pos: at[k].into(),
        radius: 9.0 + 3.0 * c.desc.radius * e.scale.x,
        vel: ((at[k - 1] - at[k]).normalize_or_zero() * v0).into(),
        gust: (v0 / 25.0).min(2.5),
    })
}
