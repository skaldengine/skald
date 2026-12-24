//! Flügel: Sie schlagen, so kräftig das Steigen und das Tempo es brauchen, gleiten dazwischen, bremsen vor der Landung
//! und liegen am Boden zusammengefaltet an der Flanke. Ruhelage im Modell: ausgebreitet zur Seite.
use super::{
    Beast,
    plan::{Plan, Span},
};
use crate::{
    anim::{
        animator::Frame,
        math::{damp, mix, smooth},
    },
    scene::quat_deg,
};
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default)]
pub struct Wings {
    /// 0 = zusammengelegt, 1 = ausgebreitet
    pub open: f32,
    /// Stelle im Schlag, 0 = oben
    phase: f32,
    /// Wie kräftig sie schlagen, 0 = gleiten
    power: f32,
    /// Aufgestellt gegen die Luft, 0..1
    brake: f32,
}

/// Wie viel Kraft der Flug braucht. `speed`: m/s waagrecht, `cruise`: so schnell tragen die Flügel von selbst
fn need(speed: f32, rise: f32, cruise: f32) -> f32 {
    (0.22 + rise * 0.24 + (1.0 - speed / cruise).max(0.0) * 0.8).clamp(0.0, 1.0)
}

impl Beast {
    /// Flügel weiterdrehen und ihre Knochen legen
    pub(super) fn spread(&mut self, f: &Frame, p: &Plan, d: &Span, global: &mut [(Quat, Vec3)]) {
        let (dt, s, m) = (f.dt, f.i.scale, &self.motion);
        let (speed, rise) = (f.i.vel.length(), m.rise);
        let cruise = 9.0 * (p.h * s).sqrt();
        // Auch wer springt oder fällt, breitet sie aus
        let open = if self.flies || self.air && rise < -2.0 { 1.0 } else { 0.0 };
        let w = &mut self.wings;
        if self.fresh {
            w.open = open;
        }
        w.open += (open - w.open) * damp(if open > 0.0 { 7.0 } else { 3.0 }, dt);
        let want = if self.flies { need(speed, rise, cruise) } else { 0.0 };
        // Im ruhigen Flug ein paar Schläge, dann wieder gleiten
        let rest = 0.5 + 0.5 * (self.time * 0.9 + self.nr).sin();
        let want = if want < 0.4 { want * smooth(rest) } else { want };
        w.power += (want - w.power) * damp(2.5, dt);
        // Vor der Landung stellt es sie auf
        let slows = self.flies && rise < -0.4 && speed < 0.5 * cruise;
        w.brake += (slows as u32 as f32 - w.brake) * damp(3.0, dt);
        let rate = d.beat / s.max(0.05).sqrt() * (0.75 + 0.5 * w.power);
        w.phase = (w.phase + rate * dt * w.open).fract();
        let w = *w;

        for (side, bones) in [-1.0, 1.0].into_iter().zip(&d.sides) {
            let n = (bones.len() - 1).max(1) as f32;
            let hold = f.rig.parent[bones[0]].max(0) as usize;
            let body = global[hold].0;
            let mut last = (body, global[hold].1, hold);
            let mut fold = 0.0;
            for (k, &b) in bones.iter().enumerate() {
                let x = k as f32 / n;
                // Außen läuft der Schlag nach, und beim Heben knickt der Flügel ein
                let (sin, cos) = ((w.phase - 0.11 * x) * TAU).sin_cos();
                let lifts = (-sin).max(0.0) * w.power;
                let flap = 7.0 + (cos * (24.0 + 26.0 * x) - 6.0) * w.power + 10.0 * w.brake;
                fold += d.fold.get(k).copied().unwrap_or(0.0) * (1.0 - w.open * (1.0 - 0.16 * lifts));
                let up = mix(-64.0, flap, smooth(w.open));
                let twist = -sin * 13.0 * w.power * x + 32.0 * w.brake;
                let q = body * quat_deg([0.0, twist * w.open, side * up]) * quat_deg([-side * fold, 0.0, 0.0]);
                let at = last.1 + last.0 * ((f.rig.bind[b] - f.rig.bind[last.2]) * s);
                global[b] = (q, at);
                last = (q, at, b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::need;
    #[test]
    fn climbing_and_hovering_cost_strength_sinking_none() {
        let cruise = 9.0;
        assert!(need(12.0, 0.0, cruise) < 0.3 && need(12.0, 3.0, cruise) > 0.8 && need(0.0, 0.0, cruise) > 0.9);
        assert_eq!(need(12.0, -2.0, cruise), 0.0);
    }
}
