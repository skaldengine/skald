//! Was man einem Auto nach einem Rennen ansieht: Schrammen je Seite und Dreck. Die Zahlen reisen gepackt am Ding zum
//! Shader (`material_scars.slang`).
use super::Vehicle;
use crate::world::World;
use skald_drive::{Surfaces, desc::Side};

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Scars {
    /// Vorn, hinten, links, rechts, 0 bis 1
    pub sides: [f32; 4],
    /// 0 bis 1
    pub dirt: f32,
}
impl Scars {
    pub fn bits(&self) -> u32 {
        let six = |x: f32| (x.clamp(0.0, 1.0) * 63.0).round() as u32;
        let sides = self.sides.iter().enumerate().fold(0, |all, (i, x)| all | six(*x) << (i * 6));
        sides | ((self.dirt.clamp(0.0, 1.0) * 255.0).round() as u32) << 24
    }
    pub(super) fn hit(&mut self, side: Side, much: f32) {
        let i = match side {
            Side::Front => 0,
            Side::Rear => 1,
            Side::Left => 2,
            Side::Right => 3,
            // Auf dem Dach: überall ein wenig
            Side::Top => return self.sides.iter_mut().for_each(|s| *s = (*s + much * 0.5).min(1.0)),
        };
        self.sides[i] = (self.sides[i] + much).min(1.0);
    }
}
impl Vehicle {
    /// Staub von losem Boden, Spritzer von nasser Straße
    pub(super) fn soil(&mut self, all: &Surfaces, dt: f32) {
        let speed = (self.car.s.vel.length() / 20.0).min(1.5);
        for o in self.car.out.wheels.iter().filter(|o| o.touching) {
            let (s, wet) = (all.get(o.surface), o.wet.min(1.0));
            let much = (s.dust.min(1.0) + s.loose * wet) * 0.009 + wet * 0.0012;
            self.scars.dirt = (self.scars.dirt + much * speed * dt * (1.0 - self.scars.dirt)).min(1.0);
        }
    }
    pub(super) fn show_scars(&self, w: &mut World, body: u32) {
        let bits = self.scars.bits();
        let dirt = bits & 0xff00_0000;
        let round = self.wheels.iter().chain(&self.calipers).map(|t| (*t, dirt));
        let rest = self.parts.iter().map(|p| p.thing).chain(self.cabin.lamps()).map(|t| (t, bits));
        for (thing, bits) in rest.chain(round).chain([(body, bits)]).filter(|t| t.0 > 0) {
            if let Some(e) = w.get_mut(thing) {
                e.scars = bits;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed() {
        let mut s = Scars::default();
        assert_eq!(s.bits(), 0);
        s.hit(Side::Rear, 2.0);
        assert_eq!(s.bits(), 63 << 6);
        s.dirt = 1.0;
        assert_eq!(s.bits(), 63 << 6 | 255 << 24);
    }
}
