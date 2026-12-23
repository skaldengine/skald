//! Aus einer ertasteten Kante einen Weg machen: überspringen, hinaufziehen, hinaufspringen, sich hinablassen.
use super::{
    ctx::{Ctx, Me, level, yaw_of},
    ledge::{Lip, Shelf},
    limb::{FOOT, LEFT, RIGHT},
    way::{Then, Way, edge_grip, flat_grip, sole_grip},
};
use crate::anim::Grip;
use glam::Vec3;

impl Ctx<'_> {
    /// Tritt an einer Wand: von `at` aus gegen sie, der Ballen liegt an
    pub fn wall_foot(&self, at: Vec3, n: Vec3, reach: f32) -> Option<(Grip, u32)> {
        let h = self.feel.ray(at + n * 0.35 * self.s, -n, (0.35 + reach) * self.s)?;
        if h.dist < 0.02 * self.s || h.normal.y < -0.35 {
            return None;
        }
        let sole = (h.normal * 0.5 + Vec3::Y).normalize();
        Some((sole_grip(h.pos + n * 0.065 * self.s, sole, n), h.entity))
    }
    /// Über eine niedrige Mauer, eine Hand stützt
    pub fn vault(&self, me: &Me, l: &Lip, sh: &Shelf) -> Option<Way> {
        let (s, into) = (self.s, -l.n);
        let high = l.p.y - me.pos.y;
        let back = sh.back.map_or(l.p.y - 6.0 * s, |b| b.y);
        if !(0.35 * s..1.3 * s).contains(&high) || sh.depth > 0.95 * s || back > l.p.y - 0.3 * s {
            return None;
        }
        let v = level(me.vel).length().clamp(3.4 * s, 6.5 * s);
        let near = l.p + l.n * 0.55 * s;
        let first = level(near - me.pos).dot(into).max(0.0) / v;
        let over = l.p + into * (sh.depth * 0.5 + 0.08 * s) - Vec3::Y * 0.56 * s;
        let far = l.p + into * (sh.depth + 0.75 * s);
        let falls = back < l.p.y - 1.7 * s;
        let land = far.with_y(if falls { l.p.y - 0.95 * s } else { back });
        let then = if falls { Then::Fall(into * v * 0.8 - Vec3::Y * 2.5) } else { Then::Walk(into * v) };
        let t0 = first.max(0.06);
        let t1 = level(over - near).length() / v * 1.12;
        let t2 = level(land - over).length() / v * 1.1;
        let up = (l.p.y - 1.15 * s).max(me.pos.y);
        let side = l.right() * -0.2 * s;
        let palm = flat_grip(l.p + into * (sh.depth * 0.5).min(0.13 * s) + side, Vec3::Y, into);
        let mut w = Way::new("vault", "tr_vault", me, yaw_of(into), then)
            .to(t0, near.with_y(up), 14.0)
            .to(t1, over, 50.0)
            .to(t2.max(0.16), land, 0.0)
            .grab((t0 - 0.1).max(0.0), LEFT, palm, l.id, 0.12)
            .drop(t0 + t1 + 0.05, LEFT, 0.18);
        (w.rock, w.floor) = (Some(l.rock(sh.depth)), w.floor.min(land.y));
        (w.clear(self, t0) && self.fits(&me.build, land + Vec3::Y * 0.02)).then_some(w)
    }
    /// Hinauf und oben stehen. Von einer niedrigen Kante aus mit einem Bein, von einer hohen mit Zug aus den Armen.
    pub fn mantle(&self, me: &Me, l: &Lip, room: Vec3, name: &'static str) -> Way {
        let (s, up) = (self.s, Vec3::Y);
        let (into, r) = (-l.n, l.right());
        let high = l.p.y - me.pos.y;
        let at = |out: f32, down: f32| l.p + l.n * out * s - up * down * s;
        let hangs = name == "climb_up";
        // Vor einer nahen Wand bleibt der Kopf zurück
        let deep = self.behind(l);
        let bow = (deep / (0.8 * s)).clamp(0.1, 1.0);
        let mut w = Way::new(name, "tr_mantle", me, yaw_of(into), Then::Walk(Vec3::ZERO));
        (w.on, w.rock) = (l.id, Some(l.rock(9.0)));
        let palm = |k: f32| flat_grip(l.p + into * 0.07 * s + r * k * s, up, into);
        let edge = |k: f32| {
            let e = self.grope(l, k * s).unwrap_or(Lip { p: l.p + r * k * s, ..*l });
            edge_grip(&e)
        };
        if high > 1.3 * s {
            // Erst an die Kante kommen, dann ziehen
            if !hangs {
                let far = level(me.pos - l.p).length();
                let rise = (high - 1.75 * s).max(0.0);
                w = w.to(0.16 + rise * 0.28 + (far - 0.5 * s).max(0.0) * 0.12, at(0.36, high.min(1.75 * s) / s), 0.0);
            }
            let t = if hangs { 0.0 } else { w.len() };
            let t = if hangs { t } else { (t - 0.1).max(0.0) };
            for (k, x) in [(LEFT, -0.21), (RIGHT, 0.21)] {
                w = if hangs { w } else { w.grab(t, k, edge(x), l.id, 0.1) };
            }
            for (k, x, down) in [(FOOT, -0.13, 1.42), (FOOT + 1, 0.13, 1.25)] {
                if let Some((g, on)) = self.wall_foot(at(0.0, down) + r * x * s, l.n, 0.35) {
                    w = w.grab(t + 0.06 * k as f32, k, g, on, 0.16);
                }
            }
            w = w.to(0.24, at(0.35, 1.36), 4.0);
            w = w.to(0.20, at(0.28, 0.88), 22.0 * bow);
            let t = w.len() - 0.10;
            w = w.grab(t, LEFT, palm(-0.21), l.id, 0.14).grab(t + 0.07, RIGHT, palm(0.21), l.id, 0.14);
        } else {
            let v = level(me.vel).length().clamp(1.8 * s, 4.5 * s);
            let near = level(me.pos - at(0.42, 0.0)).length();
            w = w.to((near / v).max(0.08), at(0.42, 0.0).with_y(me.pos.y.max(l.p.y - 1.3 * s)), 16.0);
            let t = (w.len() - 0.08).max(0.0);
            w = w.grab(t, LEFT, palm(-0.21), l.id, 0.12).grab(t + 0.03, RIGHT, palm(0.21), l.id, 0.12);
        }
        // Ein Knie hoch, Fuß auf die Kante, über ihm aufrichten
        let foot = |k: f32, d: f32| {
            let d = d.min(deep / s - 0.12).max(0.04);
            let q = l.p + into * d * s + r * k * s + up * 0.3 * s;
            let (p, n) = self.floor(q, 0.6 * s).unwrap_or((q - up * 0.3 * s, up));
            sole_grip(p, n, l.n)
        };
        let lift = w.len();
        w = w.to(0.22, at(0.16, 0.50), 42.0 * bow);
        w = w.to(0.24, at(-(deep / s - 0.24).clamp(0.0, 0.10), 0.28), 38.0 * bow);
        w = w.to(0.26, room, 0.0);
        w = w.tread(lift, FOOT + 1, foot(0.13, 0.17), l.id, 0.26).tread(
            lift + 0.16,
            FOOT,
            foot(-0.12, 0.30),
            l.id,
            0.40,
        );
        w.drop(lift + 0.40, LEFT, 0.2).drop(lift + 0.46, RIGHT, 0.2)
    }
    /// Zu einer Kante springen und sich daran hängen
    pub fn leap(&self, me: &Me, l: &Lip, name: &'static str) -> Way {
        let s = self.s;
        let braced = self.braced(l);
        let to = self.hang_at(l, braced);
        let d = to - me.pos;
        let mut w = Way::new(name, "tr_leap", me, yaw_of(-l.n), Then::Hang(*l));
        (w.on, w.rock) = (l.id, Some(l.rock(9.0)));
        let time = 0.24 + 0.13 * d.length() / s;
        if d.y > 0.15 * s {
            // In die Knie, dann ab
            w = w.to(0.10, me.pos - Vec3::Y * 0.10 * s, 8.0);
        }
        let mid = me.pos + d * 0.55 + l.n * 0.07 * s + Vec3::Y * (0.10 * s + 0.08 * level(d).length());
        w = w.to(time * 0.55, mid, 0.0).to(time * 0.45, to, 0.0);
        let t = w.len() - 0.13;
        for (k, x) in [(LEFT, -0.22), (RIGHT, 0.22)] {
            let e = self.grope(l, x * s).unwrap_or(*l);
            w = w.grab(t + 0.03 * k as f32, k, edge_grip(&e), l.id, 0.12);
        }
        for k in [FOOT, FOOT + 1] {
            w = w.drop(0.0, k, 0.12);
        }
        w
    }
    /// Im Flug eine Kante fassen: kurz, der Schwung geht in das Pendeln über
    pub fn catch(&self, me: &Me, l: &Lip) -> Way {
        let s = self.s;
        let to = self.hang_at(l, self.braced(l));
        let mut w = Way::new("catch", "tr_leap", me, yaw_of(-l.n), Then::Hang(*l));
        (w.on, w.rock) = (l.id, Some(l.rock(9.0)));
        let time = (to.distance(me.pos) / me.vel.length().max(3.0 * s) * 1.3).clamp(0.10, 0.34);
        w = w.to(time, to, 0.0);
        for (k, x) in [(LEFT, -0.22), (RIGHT, 0.22)] {
            let e = self.grope(l, x * s).unwrap_or(*l);
            w = w.grab(0.02 * k as f32, k, edge_grip(&e), l.id, time * 0.8);
        }
        w
    }
    /// Von oben an die Kante: umdrehen, hinknien, hinablassen
    pub fn let_down(&self, me: &Me, l: &Lip) -> Way {
        let (s, up, r) = (self.s, Vec3::Y, l.right());
        let to = self.hang_at(l, self.braced(l));
        let mut w = Way::new("let_down", "tr_mantle", me, yaw_of(-l.n), Then::Hang(*l));
        w.floor = f32::MIN;
        (w.on, w.rock) = (l.id, Some(l.rock(9.0)));
        w = w.to(0.32, l.p - l.n * 0.12 * s - up * 0.30 * s, 30.0);
        w = w.to(0.30, l.p + l.n * 0.26 * s - up * 0.78 * s, 34.0);
        w = w.to(0.34, to, 0.0);
        for (k, x) in [(LEFT, -0.21), (RIGHT, 0.21)] {
            let e = self.grope(l, x * s).unwrap_or(Lip { p: l.p + r * x * s, ..*l });
            let palm = flat_grip(e.p - l.n * 0.07 * s, up, -l.n);
            w = w.grab(0.18, k, palm, l.id, 0.14).grab(0.60, k, edge_grip(&e), l.id, 0.14);
        }
        w
    }
    /// Kante unter den Füßen, wenn es in Richtung `d` hinabgeht
    pub fn brink(&self, me: &Me, d: Vec3) -> Option<Lip> {
        let s = self.s;
        for k in 0..9 {
            let q = me.pos + d * (0.1 * k as f32) * s + Vec3::Y * 0.3 * s;
            if self.floor(q, 1.6 * s).is_some() {
                continue;
            }
            // Gewachsener Fels ist am Rand rund: tiefer tasten und weiter innen auflegen, bis es passt
            let out = me.pos + d * (0.1 * k as f32 + 0.2) * s;
            return [(0.08, 0.0), (0.08, 0.10), (0.20, 0.0), (0.20, 0.12), (0.35, 0.10)].into_iter().find_map(
                |(low, deep)| {
                    let h = self.feel.ray(out - Vec3::Y * low * s, -d, 0.6 * s)?;
                    let n = level(h.normal).normalize_or(d);
                    self.crown(h.pos - n * deep * s, n, (low + 0.17) * s, 0.12 * s)
                },
            );
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traverse::probe::{boxes, with};
    #[test]
    fn plans_fit_the_obstacle() {
        let g = boxes("plan", &[([0.0, 0.5, 6.0], [2.0, 0.5, 0.2])]);
        with(&g, |cx, me| {
            let l = cx.lips(me.pos.with_z(6.9), Vec3::NEG_Z, 0.3, 3.0, 1.2)[0];
            let sh = cx.shelf(me, &l);
            let w = cx.vault(me, &l, &sh).unwrap();
            let end = w.stops.last().unwrap().pos;
            assert!(end.y.abs() < 0.02 && end.z < 5.4 && w.len() < 1.3, "{w:?}");
            let m = cx.mantle(me, &l, sh.room.unwrap(), "mantle");
            assert!((m.stops.last().unwrap().pos.y - 1.0).abs() < 0.02);
            assert!(m.clear(cx, 0.0));
        });
    }
}
