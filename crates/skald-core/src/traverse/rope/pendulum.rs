//! Das Pendel: ein Gewicht am straffen Seil, vor einer Wand hält es Abstand mit den Beinen.
use super::{Load, Swing};
use crate::traverse::{
    Ask,
    ctx::{Ctx, Me, damp, level},
    jump::GRAVITY,
};
use glam::Vec3;

/// Schwung aus den Beinen, m/s²
const PUMP: f32 = 4.4;
/// Abstand der Hüfte von der Wand beim Abseilen
const WALL: f32 = 0.60;

impl Swing {
    /// Steht vor den Füßen eine Wand, geht sie an ihr
    pub(super) fn feel_wall(&mut self, me: &Me, cx: &Ctx) {
        let s = cx.s;
        let hips = me.pos + Vec3::Y * 0.75 * s;
        let reach = if self.wall.is_some() { 1.35 } else { 0.95 } * s;
        let dir = self.wall.map_or(self.face, |n| -level(n).normalize_or(-self.face));
        let hit = cx.feel.ray(hips, dir, reach).filter(|h| h.normal.y.abs() < 0.55);
        let calm = self.v.length() < if self.wall.is_some() { 6.0 } else { 3.2 } * s;
        self.gap = hit.as_ref().map_or(9.0, |h| h.dist);
        self.front = hit.as_ref().map_or(self.front, |h| h.pos);
        self.wall = hit.filter(|_| calm).map(|h| h.normal);
    }
    /// Pendel mit straffem Seil. `tie`: wo es über ihr gehalten wird und wie viele Meter vom Anfang, `under`: wer noch
    /// darunter hängt
    pub(super) fn fall(&mut self, tie: (Vec3, f32), under: Option<Load>, ask: &Ask, s: f32, dt: f32) {
        const PARTS: usize = 4;
        let h = dt / PARTS as f32;
        let way = ask.way();
        let long = (self.s - tie.1).max(0.1 * s);
        for _ in 0..PARTS {
            let mut a = Vec3::NEG_Y * GRAVITY;
            // Hängt der andere mit seinem ganzen Gewicht am Seil, zieht er sie mit
            if let Some(l) = under {
                let d = l.hand - self.hand;
                let taut = d.length() > (l.s - self.s) * 0.97;
                a += d.normalize_or(Vec3::NEG_Y) * GRAVITY * f32::from(taut);
            }
            if let Some(n) = self.wall {
                // Die Beine drücken sich ab und gehen seitwärts
                let n = level(n).normalize_or(-self.face);
                let r = Vec3::Y.cross(n);
                let gap = self.gap - WALL * s;
                a += n * (-gap * 60.0 - self.v.dot(n) * 9.0).clamp(-30.0, 60.0 * f32::from(self.gap < 1.2 * s));
                a += r * (ask.side(r) * 1.6 * s - self.v.dot(r)) * 6.0;
            } else if self.swings && way.length() > 0.2 {
                let d = way.normalize();
                let beat = if self.v.dot(d) > -0.25 * s { 1.0 } else { 0.25 };
                a += way * PUMP * s * beat;
            }
            // Zu zweit kommt keiner je so frei in Schwung
            let calm = match (self.swings, under.is_some() || tie.1 > 0.0) {
                (false, _) => 1.1,
                (true, false) => 0.10,
                (true, true) => 0.35,
            };
            self.v = (self.v + a * h) * (-calm * h).exp();
            self.hand += self.v * h;
            let d = self.hand - tie.0;
            let len = d.length();
            if len > long {
                let n = d / len;
                self.hand = tie.0 + n * long;
                self.v -= n * self.v.dot(n).max(0.0);
            }
        }
    }
    pub(super) fn turn(&mut self, ask: &Ask, dt: f32, s: f32) {
        let fast = level(self.v);
        let to = match self.wall {
            Some(n) => -level(n),
            None if self.swings && fast.length() > 1.6 * s && fast.dot(self.face) > -0.2 * fast.length() => fast,
            None if ask.way().length() > 0.3 && self.swings => ask.way(),
            None => self.face,
        };
        self.face = self.face.lerp(to.normalize_or(self.face), damp(5.0, dt)).normalize_or(self.face);
    }
}
