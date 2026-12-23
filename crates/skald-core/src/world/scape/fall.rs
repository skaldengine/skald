//! Bäume, die umfallen: Aus einer Pflanze des Landes wird ein loses Ding, das kippt, liegen bleibt und später verschwindet.
use super::trunks::is_plant;
use crate::{
    scene::{ColliderDesc, EntityDesc, Scale},
    world::World,
};
use glam::Vec3;

/// So viel Schwung hält ein Stamm von 1 m Radius, Ns. Die Biegung wächst mit der dritten Potenz der Dicke: 10 cm Stamm
/// bricht ein Auto mit 20 km/h, an 30 cm bleibt jedes stehen
const STRONG: f32 = 4.6e7;
/// kg je m³ Stamm, mit seinen Ästen
const DENSE: f32 = 1100.0;
/// So lange bleibt er liegen, s, und so lange verschwindet er
const LIE: f32 = 40.0;
const FADE: f32 = 2.0;
/// Mehr liegen nicht herum
const MOST: usize = 16;

impl World {
    /// Etwas prallt mit `impulse` Ns gegen den Körper einer Pflanze. Bricht sie, kommt zurück, welchen Teil davon sie noch
    /// aufgehalten hat
    pub(crate) fn break_plant(&mut self, body: u32, vel: Vec3, impulse: f32) -> Option<f32> {
        if !is_plant(body) || self.others.follows() {
            return None;
        }
        let s = self.scape.as_ref()?;
        let id = s.plant_of(body)?;
        let p = s.country.flora.plant(&s.country.land, id)?;
        let k = &s.country.flora.kinds[p.kind as usize].desc;
        let need = STRONG * (k.collide * p.size().x).powi(3);
        if k.mesh || impulse < need || !self.topple(id, vel) {
            return None;
        }
        Some((need / impulse).min(1.0))
    }
    /// Einen Baum umwerfen, in die Richtung von `vel` und so schnell. `false`: Dort steht keiner mit dieser Nummer
    pub fn topple(&mut self, id: u64, vel: Vec3) -> bool {
        let Some(s) = &self.scape else { return false };
        let Some(p) = s.country.flora.plant(&s.country.land, id) else { return false };
        let k = &s.country.flora.kinds[p.kind as usize].desc;
        let (model, radius, mesh) = (k.models[p.model as usize].clone(), k.collide.max(0.03), k.mesh);
        if !self.cut_plant(id) {
            return false;
        }
        // Auf einem Gerät, das einem Server folgt, steht er noch, bis der es sagt
        if self.others.follows() {
            return true;
        }
        let Some(high) = self.models.get(&model).map(|m| m.max.y).filter(|h| *h > 0.3 && !mesh) else { return true };
        let size = vec![radius, (high * 0.4 - radius).max(0.1)];
        let volume = std::f32::consts::PI * radius * radius * high * p.size().element_product();
        let d = EntityDesc {
            model,
            pos: p.pos + Vec3::Y * 0.05,
            rot: [p.yaw, 0.0, 0.0],
            scale: Scale::Each(p.size().to_array()),
            mass: (volume * DENSE).clamp(4.0, 4000.0),
            collider: Some(ColliderDesc {
                shape: "capsule".into(),
                size,
                offset: Vec3::Y * high * 0.45,
                material: "wood".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        // Ohne Körper verschwindet er einfach
        let Ok(thing) = self.spawn(&d) else { return true };
        let dir = vel.with_y(0.0).normalize_or(Vec3::X);
        let fast = vel.length().clamp(1.0, 30.0);
        self.phys.impulse(thing, dir * fast * 0.35, Vec3::Y.cross(dir) * (0.4 + fast * 0.08));
        let Some(s) = &mut self.scape else { return true };
        s.fallen.push((thing, 0.0));
        let old = s.fallen.len().saturating_sub(MOST);
        s.fallen.iter_mut().take(old).for_each(|f| f.1 = f.1.max(LIE));
        true
    }
    /// Einmal je Bild: Was lange genug lag, verschwindet
    pub(super) fn tend_fallen(&mut self) {
        let Some(mut s) = self.scape.take_if(|s| !s.fallen.is_empty()) else { return };
        s.fallen.retain_mut(|(thing, t)| {
            *t += self.dt;
            if *t >= LIE + FADE {
                self.remove(*thing);
                return false;
            }
            let Some(e) = self.get_mut(*thing) else { return false };
            if *t > LIE {
                e.dissolve = (*t - LIE) / FADE;
            }
            true
        });
        self.scape = Some(s);
    }
}
