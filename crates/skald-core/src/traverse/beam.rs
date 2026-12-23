//! Balancieren: Ist der Grund schmal, werden Füße voreinandergesetzt, und die Figur bleibt auf seiner Mitte.
use super::{
    Frame, Travel,
    ctx::{Ctx, Me, damp, dir_of, level},
};
use glam::Vec3;

/// Halbe Breite, unter der ein Balken ein Balken ist
const HALF: f32 = 0.30;

impl Ctx<'_> {
    /// Abstand zum Rand zur Seite `side`, höchstens HALF
    fn rim(&self, at: Vec3, side: Vec3) -> f32 {
        let s = self.s;
        (1..=6)
            .map(|k| k as f32 * 0.05)
            .take_while(|d| self.floor(at + (side * *d + Vec3::Y * 0.2) * s, 0.75 * s).is_some())
            .last()
            .unwrap_or(0.0)
    }
}
impl Travel {
    pub(super) fn beam(&mut self, me: &mut Me, cx: &Ctx, f: &mut Frame) {
        let s = cx.s;
        let v = level(me.vel);
        let dir = if v.length() > 0.3 * s { v.normalize() } else { dir_of(me.yaw) };
        let r = dir.cross(Vec3::Y);
        // Billig: erst zwei Strahlen, nur auf einem Grat mehr
        let drop = |d: f32| cx.floor(me.pos + (r * d + Vec3::Y * 0.2) * s, 0.75 * s).is_none();
        let slim = me.grounded && drop(HALF) && drop(-HALF);
        self.narrow += (f32::from(slim) - self.narrow) * damp(if slim { 9.0 } else { 5.0 }, cx.dt);
        if slim {
            let (a, b) = (cx.rim(me.pos, r), cx.rim(me.pos, -r));
            // Sanft zur Mitte. Wer zur Seite will, darf hinunter
            let off = (a - b) * 0.5 * s;
            let wants = self.ask.way().dot(r).abs() > 0.75;
            me.nudge = if wants { Vec3::ZERO } else { r * off * damp(6.0, cx.dt) };
            me.most = Some(1.7 * s);
        }
        if self.narrow > 0.3 {
            f.clip = "tr_balance";
        }
    }
}
