//! Alle Lichter eines Bildes: Feuer mit ihrem Flackern, Lampen der Szene, der Dinge und der Effekte.
use super::World;
use crate::scene::{FireDesc, LightDesc};
use glam::Vec3;
use skald_render::LightGpu;

/// Ort und Größe, dann Farbe und Hitze, wie `View::fires` es erwartet
type FireGpu = [f32; 8];

impl World {
    pub(super) fn lights(&self) -> (Vec<LightGpu>, Vec<FireGpu>) {
        let (mut lights, mut fires) = (vec![], vec![]);
        for (f, k) in self.fires() {
            lights.push(glow(&f, self.clock() + k * 1.7));
            let heat = (f.power / 6.0).min(1.0);
            fires.push([f.pos.x, f.pos.y, f.pos.z, f.scale, f.tint[0], f.tint[1], f.tint[2], heat]);
        }
        let lamp = |l: &LightDesc, pos: Vec3, k: f32| {
            let t = self.clock();
            let flicker = 1.0 + l.flicker * ((t * 11.0 + k).sin() * 0.6 + (t * 23.0 + k * 2.0).sin() * 0.4);
            light(pos, l.color, l.power * flicker, l.radius, l.range)
        };
        lights.extend(self.places().flat_map(|s| &s.light).map(|l| lamp(l, l.pos, l.pos.x)));
        lights.extend(self.fx.lights().into_iter().map(|(p, c, power, range)| light(p, c, power, 0.15, range)));
        for e in self.entities.iter().filter(|e| e.visible) {
            if let Some(l) = e.light.as_ref().filter(|l| l.power > 0.0) {
                lights.push(lamp(l, e.pos + e.rot * l.pos, e.id as f32));
            }
        }
        lights.extend(self.weather.flash_light());
        (lights, fires)
    }
    /// Brennende Feuer in der Welt, jedes mit einer Zahl, damit nicht alle im Takt flackern
    fn fires(&self) -> impl Iterator<Item = (FireDesc, f32)> {
        let carried = self
            .entities
            .iter()
            .filter(|e| e.visible)
            .filter_map(|e| e.fire.map(|f| (FireDesc { pos: e.pos + e.rot * f.pos, ..f }, e.id as f32)));
        let all = self.places().filter_map(|s| s.fire).map(|f| (f, 0.0)).chain(carried);
        all.filter(|(f, _)| f.power > 0.0 && f.scale > 0.0)
    }
}
fn light(pos: Vec3, color: [f32; 3], power: f32, radius: f32, range: f32) -> LightGpu {
    LightGpu { pos: pos.into(), radius, color: color.map(|k| k * power), range, dir: [0.0; 3], cone: 0.0 }
}
/// Licht eines Feuers zur Zeit `t`
fn glow(f: &FireDesc, t: f32) -> LightGpu {
    let fl = 0.86 + 0.09 * (t * 11.3).sin() * (t * 7.1).cos() + 0.05 * (t * 23.7 + (t * 3.1).sin() * 2.0).sin();
    let w = Vec3::new((t * 5.3).sin() * 0.03, (t * 6.7).sin() * 0.04, (t * 4.9).cos() * 0.03);
    let color = if f.tint == [1.0; 3] { [1.0, 0.42, 0.12] } else { f.tint };
    light(f.pos + Vec3::new(0.0, 0.42, 0.0) * f.scale + w, color, f.power * fl, 0.20 * f.scale, 24.0)
}
