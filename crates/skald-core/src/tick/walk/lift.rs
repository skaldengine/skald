//! Getragen, statt auf dem Boden zu stehen: Tiere, die schwimmen, und Figuren, die fliegen.
use super::step::Mover;
use crate::world::Char;
use glam::Vec3;

/// Wasser unter oder über einem Tier
#[derive(Clone, Copy, Debug)]
pub(super) struct Pool {
    /// Höhe der Füße, wenn es darin schwimmt
    pub line: f32,
    /// Strömung, y: wie schnell der Spiegel steigt
    pub flow: Vec3,
}

impl Mover<'_> {
    /// Trägt das Wasser das Tier? Nicht, wo es noch stehen kann. An der Grenze bleibt, was gerade gilt
    pub fn afloat(&self, c: &Char, p: Vec3, pool: &Pool) -> bool {
        let (now, line) = (c.stance.float, pool.line);
        let floor = self.below(p, self.snap + (p.y - line).max(0.0)).y;
        floor < line - if now { 0.0 } else { 0.06 * self.size } && p.y <= line + if now { 0.4 * self.size } else { 0.0 }
    }
    /// Im Wasser liegen: Wer hineinspringt, taucht ein und kommt wieder hoch
    pub fn float(&self, c: &mut Char, mut p: Vec3, pool: &Pool, dt: f32) -> Vec3 {
        c.vy += ((pool.line - p.y) * 16.0 - (c.vy - pool.flow.y) * 5.0) * dt.min(0.05);
        let up = self.room(c, p, c.vy * dt);
        let g = self.below(p, self.snap - up.min(0.0));
        p.y += up;
        if p.y < g.y {
            (p.y, c.vy) = (g.y, c.vy.max(0.0));
        }
        let st = &mut c.stance;
        st.push *= (-2.0 * dt).exp();
        (st.on, st.normal, st.stood, st.sliding, st.rope) = (0, Vec3::Y, false, false, p);
        (st.float, st.fly, c.grounded) = (true, false, true);
        p
    }
    /// Fliegen: `vel.y` hebt und senkt sie. Sinkt sie bis auf den Boden oder ins Wasser, ist der Flug zu Ende
    pub fn fly(&self, c: &mut Char, mut p: Vec3, pool: Option<&Pool>, dt: f32) -> Vec3 {
        let up = self.room(c, p, c.vel.y * dt);
        let g = self.below(p, self.snap - up.min(0.0));
        p.y = (p.y + up).max(g.y);
        let low = pool.map_or(g.y, |l| l.line.max(g.y));
        let st = &mut c.stance;
        st.push *= (-3.0 * dt).exp();
        (st.on, st.normal, st.stood, st.sliding, st.float, st.rope) = (0, Vec3::Y, false, false, false, p);
        (c.vy, c.grounded) = (up / dt.max(1e-4), false);
        if c.want.y <= 0.0 && p.y <= low + 0.02 * self.size {
            // Den Rest macht im nächsten Bild der Boden oder das Wasser
            (st.fly, c.vel.y, c.want.y) = (false, 0.0, 0.0);
        }
        p
    }
    /// So weit geht es nach oben, bis der Kopf anstößt
    fn room(&self, c: &mut Char, p: Vec3, up: f32) -> f32 {
        if up <= 0.0 || !self.solid || !self.foot.near {
            return up;
        }
        let room = self.phys.headroom(&self.build, p, up);
        if room < up {
            (c.vy, c.vel.y) = (0.0, 0.0);
        }
        room.min(up)
    }
}
