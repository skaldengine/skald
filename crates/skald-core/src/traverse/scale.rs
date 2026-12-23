//! Über einen schmalen Absatz hinauf: hinaufziehen, die Füße auf den Absatz, und von dort in einem Zug weiter nach oben.
use super::{
    ctx::{Ctx, Me, yaw_of},
    ledge::Lip,
    way::{Reach, Stop, Way},
};
use glam::Vec3;

impl Ctx<'_> {
    /// Von der Kante `l`, über der zum Stehen kein Platz ist, auf die nächste, hinter der welcher ist
    pub fn scale(&self, me: &Me, l: &Lip) -> Option<Way> {
        let (s, up) = (self.s, Vec3::Y);
        let base = l.p + l.n * 0.30 * s;
        let next = self.lips(base, -l.n, 0.35 * s, 1.45 * s, 1.2 * s);
        // Breiter als ein Fuß muss der Absatz sein, und der Leib davor Platz haben
        let perch = l.p + l.n * 0.03 * s;
        let deep = self.behind(l);
        if deep < 0.16 * s || !self.feel.free(perch + up * 1.05 * s, 0.13 * s) {
            return None;
        }
        next.into_iter().find_map(|b| {
            let room = self.shelf(me, &b).room.filter(|_| b.n.dot(l.n) > 0.5)?;
            let first = self.mantle(me, l, perch, "climb_up");
            let there = Me { pos: perch, vel: Vec3::ZERO, yaw: yaw_of(-l.n), ..me.clone() };
            let w = first.and(self.mantle(&there, &b, room, "climb_up"));
            w.clear(self, 0.3).then_some(w)
        })
    }
    /// So weit ist es über einer Kante bis zur nächsten Wand
    pub fn behind(&self, l: &Lip) -> f32 {
        let from = l.p + (l.n * 0.05 + Vec3::Y * 0.18) * self.s;
        self.feel.ray(from, -l.n, 1.2 * self.s).map_or(1.2 * self.s, |h| h.dist - 0.05 * self.s)
    }
}
impl Way {
    /// Danach gleich den zweiten Weg gehen
    fn and(mut self, b: Way) -> Self {
        let t = self.len();
        self.stops.extend(b.stops[1..].iter().map(|s| Stop { t: s.t + t, ..*s }));
        self.reaches.extend(b.reaches.iter().map(|r| Reach { t: r.t + t, ..*r }));
        self.on = if b.on == self.on { b.on } else { 0 };
        (self.then, self.next) = (b.then, b.rock.map(|r| (t, r)));
        self
    }
}
