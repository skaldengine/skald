//! Um einen herum, der steht: ein Schmied am Amboss, jemand am Brunnen. Ausweichen allein genügt dafür nicht, wenn auf
//! der einen Seite eine Wand ist, denn auf die andere käme man nur mit einem Schritt vom Ziel weg.
use super::{Mover, Phase, Walk, flat};
use glam::{Vec2, Vec3};
use skald_nav::Mesh;

/// Näher als das fängt er an, im Bogen zu gehen, Meter über die beiden Körper hinaus
const SOON: f32 = 1.1;
/// So viel Luft bleibt zwischen ihnen
const AIR: f32 = 0.1;

impl Walk {
    /// `me`: Nummer, Ort, Radius, Höhe. Rückgabe: `want`, wo nötig auf eine freie Stelle neben ihm gerichtet
    pub(super) fn past(&self, m: &Mover, me: (u32, Vec3, f32, f32), want: Vec2, net: &Mesh) -> Vec2 {
        let ((id, p, radius, height), top) = (me, want.length());
        let (Some(spot), true) = (m.spot, m.phase == Phase::Going && top > 0.25) else { return want };
        let dir = want / top;
        let left = m.corners.first().map_or(f32::MAX, |c| flat(c.at - p).length());
        let stands = |i: usize| {
            let f = &self.figs[i];
            let up = f.at.y - p.y;
            f.id != id && f.share >= 1.0 && f.vel.length() < 0.1 && up < height && -up < f.height
        };
        let mut best: Option<(f32, Vec3, f32)> = None;
        self.grid.near(flat(p), radius * 2.0 + SOON + 0.6, |i, d| {
            let f = &self.figs[i];
            let (to, room) = (flat(f.at - p), radius + f.radius + AIR);
            let on = to.dot(dir);
            // Im Weg ist nur, wer vor der nächsten Ecke steht
            let near = on > 0.0 && on < left + 0.2 && d < room + SOON && to.perp_dot(dir).abs() < room;
            if near && best.is_none_or(|b| d < b.0) && stands(i) {
                best = Some((d, f.at, room));
            }
        });
        let Some((_, at, room)) = best else { return want };
        let off = flat(at - p).perp_dot(dir);
        let side = |s: f32| {
            let q = flat(at) + dir.perp() * s * room;
            let goal = Vec3::new(q.x, p.y, q.y);
            let mut free = net.ray(spot, goal).wall.is_none();
            self.grid.near(q, radius + 0.5, |i, d| {
                free &= !stands(i) || self.figs[i].at == at || d >= radius + self.figs[i].radius;
            });
            free.then(|| (q - flat(p)).normalize_or(dir) * top)
        };
        // Zuerst die Seite, auf der er schon ist
        let s = if off >= 0.0 { 1.0 } else { -1.0 };
        side(s).or_else(|| side(-s)).unwrap_or(want)
    }
}
