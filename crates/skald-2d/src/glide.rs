//! Von oben gesehen an Rauten und Sechsecken vorbei: Der Kasten rückt aus allem heraus, in dem er steckt, und gleitet
//! dabei an den Kanten entlang. Nur wo es solche Formen gibt, für Kästen allein ist der andere Weg genauer.
use crate::{
    mover::{Mover, SKIN},
    solid::Solid,
};
use glam::Vec2;

/// So oft wird je Stück Weg herausgerückt, für Ecken aus mehreren Formen
const ROUNDS: usize = 6;

impl Mover {
    pub(crate) fn glide(&mut self, near: &[Solid], mut at: Vec2, by: Vec2) -> Vec2 {
        let half = self.half;
        let worst = |at: Vec2| {
            let all = near.iter().filter(|s| !s.one_way).filter_map(|s| s.push(at, half).map(|p| (p.0, p.1, s.owner)));
            all.max_by(|a, b| a.1.total_cmp(&b.1))
        };
        // In Stücken, die nirgends hindurchspringen
        let n = (by.length() / (half.min_element().max(0.05) * 0.8)).ceil().clamp(1.0, 64.0);
        let mut go = by / n;
        (self.wall, self.ceiling, self.ground, self.against) = (0.0, false, false, [(0, 0.0); 2]);
        for _ in 0..n as i32 {
            let from = at;
            at += go;
            for _ in 0..ROUNDS {
                let Some((dir, deep, owner)) = worst(at) else { break };
                let k = usize::from(dir.y.abs() > dir.x.abs());
                if self.vel[k] * dir[k] < 0.0 {
                    self.against[k] = (owner, self.vel[k]);
                }
                at += dir * (deep + SKIN);
                go -= dir * go.dot(dir).min(0.0);
                self.vel -= dir * self.vel.dot(dir).min(0.0);
                if dir.x.abs() > 0.9 {
                    self.wall = -dir.x.signum();
                }
            }
            if worst(at).is_some_and(|w| w.1 > 0.01) {
                // Zu eng: Er bleibt, wo er noch Platz hatte
                return from;
            }
        }
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{Form, Solids};
    fn rhomb(mid: Vec2, open: u8) -> Solid {
        let half = Vec2::new(1.0, 0.5);
        Solid { form: Form::Cut(half, open), ..Solid::rect(mid - half, mid + half) }
    }
    fn mover() -> Mover {
        Mover { top_down: true, ..Mover::new(Vec2::splat(0.2)) }
    }
    #[test]
    fn slides_along_a_wall_of_rhombs_without_a_hitch() {
        // Eine Wand schräg nach rechts unten, frei nur nach rechts oben und links unten
        let mut all = Solids::default();
        (0..12).for_each(|i| all.add(rhomb(Vec2::new(i as f32, i as f32 * -0.5), 1 << 1 | 1 << 5)));
        let mut m = mover();
        let mut at = Vec2::new(1.5, 1.0);
        let mut last = at;
        for i in 0..90 {
            m.vel = Vec2::new(0.0, -4.0);
            at = m.step(&all, at, 1, 1.0 / 60.0);
            // Einmal an der Wand, geht es gleichmäßig weiter
            if i > 40 {
                assert!((at - last - Vec2::new(1.6, -0.8) / 60.0).length() < 0.004, "{i} {}", at - last);
            }
            last = at;
        }
        assert!(at.x > 2.5, "{at}");
    }
    #[test]
    fn fast_things_do_not_pass_through_and_nobody_is_pressed_into_a_corner() {
        let mut all = Solids::default();
        (-6..6).for_each(|i| all.add(rhomb(Vec2::new(0.0, i as f32), 255)));
        let mut m = mover();
        m.vel = Vec2::new(200.0, 0.0);
        let at = m.step(&all, Vec2::new(-2.5, 0.0), 1, 1.0 / 60.0);
        assert!(at.x < -0.1, "{at}");
        assert!(all.hit(at - 0.199, at + 0.199, 1).is_none());
    }
    #[test]
    fn from_the_side_a_rhomb_is_its_box() {
        let mut all = Solids::default();
        all.add(rhomb(Vec2::ZERO, 255));
        let mut m = Mover::new(Vec2::splat(0.2));
        let mut at = Vec2::new(0.9, 2.0);
        for _ in 0..60 {
            m.vel.y -= 0.5;
            at = m.step(&all, at, 1, 1.0 / 60.0);
        }
        assert!(m.ground && (at.y - 0.7).abs() < 1e-4, "{at}");
    }
}
