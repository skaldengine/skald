//! Was ein Aufprall unter dem Blech anrichtet: ein leckender Kühler, ein krummer Flügel, eine verbogene Spurstange. Ob
//! man das beim Fahren spürt, entscheidet das Spiel mit `car.frail`. Von allein tut es niemand.
use super::{Garage, Vehicle};
use crate::{fx::FxDesc, world::World};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_drive::{car::Hurt, desc::Side, smooth};

/// So weit schlagen die Räder bei der krummsten Spurstange ein, Bogenmaß
const BENT: f32 = 0.024;
/// Ab so viel verlorener Kraft dampft es
const STEAM: f32 = 0.12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wounds {
    /// Vorn, hinten, links, rechts, 0 bis 1
    pub sides: [f32; 4],
    /// Verbogen nach links (−1) oder rechts (1)
    pub bent: f32,
}
impl Wounds {
    /// Ein Stoß mit `hard` m/s, `at` in den Achsen des Autos, gemessen an seinen halben Maßen
    pub(super) fn hit(&mut self, side: Side, hard: f32, at: Vec3) {
        let much = ((hard - 1.5).max(0.0) / 15.0).powf(1.2).min(1.0);
        let i = match side {
            Side::Front => 0,
            Side::Rear => 1,
            Side::Left => 2,
            Side::Right => 3,
            Side::Top => return self.sides.iter_mut().for_each(|s| *s = (*s + much * 0.3).min(1.0)),
        };
        self.sides[i] = (self.sides[i] + much).min(1.0);
        // Nur an der Vorderachse zieht es: Der Stoß drückt das getroffene Rad nach innen
        if at.z < 0.0 {
            self.bent = (self.bent - at.x.clamp(-1.0, 1.0) * much).clamp(-1.0, 1.0);
        }
    }
    pub fn mend(&mut self, share: f32) {
        self.sides.iter_mut().for_each(|s| *s *= 1.0 - share);
        self.bent *= 1.0 - share;
    }
    pub fn felt(&self, frail: f32) -> Hurt {
        let [front, rear, left, right] = self.sides;
        Hurt {
            power: 0.5 * front.powf(1.5) * frail,
            drag: (0.3 * front + 0.2 * rear + 0.1 * (left + right)) * frail,
            down: [front, rear].map(|s| 0.75 * s * frail),
            pull: self.bent * BENT * frail,
        }
    }
}
impl Vehicle {
    pub(super) fn feel(&mut self) {
        self.car.hurt = if self.frail > 0.0 { self.wounds.felt(self.frail) } else { Hurt::default() };
    }
}
impl Garage {
    /// Dampf aus dem Kühler, solange der Motor darunter leidet
    pub(super) fn steam(&self, w: &mut World) {
        for v in self.cars.values().filter(|v| v.car.hurt.power > STEAM) {
            let ([l, _, h], (pos, rot)) = (v.make.desc.size, v.pose());
            let at = pos + rot * Vec3::new(0.0, h * 0.62, -l * 0.40);
            let much = smooth(STEAM, 0.5, v.car.hurt.power);
            // Etwa zwölf bis dreißig Wolken je Sekunde
            if at.distance(w.eye_near(at)) > 90.0 || (12.0 + 18.0 * much) * w.dt < self.seed as f32 % 97.0 / 97.0 {
                continue;
            }
            let d = FxDesc {
                pos: at,
                area: Vec3::new(0.35, 0.05, 0.2),
                vel: v.car.s.vel * 0.5 + Vec3::Y * 1.3,
                spread: 0.4,
                size: 0.16,
                grow: 5.0,
                life: 1.3,
                drag: 1.2,
                wind: 0.7,
                color: [0.86, 0.87, 0.9, 0.05 + 0.12 * much],
                ..Default::default()
            };
            w.puff(&d, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_on_the_left_corner_pulls_and_costs_power() {
        let mut a = Wounds::default();
        a.hit(Side::Front, 12.0, Vec3::new(-0.8, 0.0, -1.0));
        let h = a.felt(1.0);
        assert!(h.power > 0.1 && h.pull > 0.0 && h.down[0] > 0.3 && h.down[1] == 0.0, "{h:?}");
        assert_eq!(a.felt(0.0), Hurt::default());
        a.mend(1.0);
        assert_eq!(a.felt(1.0), Hurt::default());
        let mut soft = Wounds::default();
        soft.hit(Side::Front, 1.4, Vec3::NEG_Z);
        assert_eq!(soft, Wounds::default());
    }
}
