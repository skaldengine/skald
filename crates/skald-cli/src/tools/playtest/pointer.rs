//! Zielen auf dem Bild statt mit der Kamera: Mauszeiger oder rechter Stick, in Spielen von oben. `aim = "pointer"`
use super::{fight::Act, plan::Plan, sight::Sight, style::Style};
use glam::{Vec2, Vec3};
use skald_core::{input::Input, scene::Rng, world::Entity};

/// Näher lässt er niemanden an sich heran, Meter
const SPACE: f32 = 5.0;
/// Rechter Stick am Anschlag, Grad in der Sekunde
const FULL: f32 = 150.0;

#[derive(Default)]
pub struct Pointer {
    /// Worauf er gerade zeigt. Die Hand braucht einen Moment bis zum nächsten Ziel
    mark: Option<Vec3>,
    side: f32,
    turn: f32,
}
impl Pointer {
    /// Schießen und Abstand halten: seitlich um den Gegner, rückwärts, wenn er nah ist, und nicht in die Ecke
    pub fn fight(&mut self, s: &Sight, foe: &Entity, home: Vec3, plan: &Plan, st: &Style, r: &mut Rng) -> Act {
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        let to = flat(foe.pos - s.pos);
        let (d, to) = (to.length(), to.normalize_or(Vec3::NEG_Z));
        if s.t > self.turn {
            self.turn = s.t + r.range(1.5, 4.0);
            self.side = if r.f() < 0.5 { -1.0 } else { 1.0 };
        }
        if d > plan.reach.unwrap_or(2.4) {
            return Act { way: to, ..Default::default() };
        }
        let side = Vec3::new(-to.z, 0.0, to.x) * self.side;
        let back = to * ((SPACE - d) / SPACE).max(0.0) * 1.6;
        let way = (side * 0.6 - back + flat(home - s.pos) * 0.06).clamp_length_max(1.0);
        let press = Some("dodge").filter(|_| d < 1.7 && r.f() < 0.06 * st.skill);
        Act { way, press, hold: Some("attack"), ..Default::default() }
    }
    /// Zeiger oder Stick stellen. `to`: Gegner, `off`: Grad, um die er danebenliegt
    pub fn point(&mut self, i: &mut Input, s: &Sight, to: Option<Vec3>, off: f32, stick: impl Fn(Vec3) -> Vec2) {
        i.look = Vec2::ZERO;
        let Some(to) = to else {
            self.mark = None;
            i.at = s.on_screen(s.chest()).filter(|_| !i.pad);
            return;
        };
        let k = 1.0 - (-9.0 * i.dt).exp();
        let mark = self.mark.map_or(to, |m| m.lerp(to, k));
        self.mark = Some(mark);
        let way = Vec3::new(mark.x - s.pos.x, 0.0, mark.z - s.pos.z);
        if i.pad {
            // `stick` bringt seinen Fehlwinkel schon mit
            let v = stick(way.normalize_or(Vec3::NEG_Z));
            i.look = Vec2::new(v.x, -v.y) * FULL * i.dt;
        } else {
            let way = glam::Quat::from_rotation_y((off * 0.35).to_radians()) * way;
            i.at = s.on_screen(Vec3::new(s.pos.x + way.x, mark.y, s.pos.z + way.z));
        }
    }
}
