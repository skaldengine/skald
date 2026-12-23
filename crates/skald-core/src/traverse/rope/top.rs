//! Von oben ans Seil: rückwärts über die Kante, dann hängt sie daran.
use super::{APART, Swing};
use crate::traverse::{
    ctx::{Ctx, Me, level, yaw_of},
    ledge::Lip,
    limb::{LEFT, RIGHT},
    way::{Then, Way},
};
use crate::world::CLIMB;
use glam::Vec3;

impl Swing {
    /// Ein Seil, das neben den Füßen über eine Kante hinabhängt
    pub fn from_top(me: &Me, dir: Vec3, cx: &Ctx) -> Option<Way> {
        let s = cx.s;
        let ropes = cx.w.entities.of(CLIMB).filter_map(|e| Some((e.id, e.rope.as_deref()?)));
        let mut near: Vec<_> = ropes
            .filter(|(_, c)| c.desc.climb && c.desc.end.is_none())
            .filter_map(|(id, c)| {
                let d = c.p[0] - me.pos;
                let low = me.pos.y - c.p.last()?.y;
                let fits = level(d).length() < 1.7 * s && (-0.4 * s..2.2 * s).contains(&d.y) && low > 1.8 * s;
                fits.then_some((level(d).length(), id, c))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (_, id, c) = near.into_iter().next()?;
        let out = level(c.p[0] - me.pos).normalize_or(dir);
        // Wo kein sauberer Rand zu fühlen ist, zeigt das Seil selbst, wo es hinabgeht
        let l = cx.brink(me, out).or_else(|| {
            let (edge, d) = (c.p[0].with_y(me.pos.y), level(c.p[0] - me.pos).length());
            let past = edge + out * 0.35 * s + Vec3::Y * 0.3 * s;
            (d < 0.95 * s && cx.floor(past, 1.8 * s).is_none()).then_some(Lip { p: edge, n: out, id: 0 })
        })?;
        // Hände knapp unter der Kante, die Füße stehen darunter an der Wand
        // Kein `clamp`: Für kleine Figuren reicht auch ein Seil, das kürzer ist als beide Grenzen zusammen
        let at = (c.p[0].y - l.p.y + 0.12 * s).min(c.len - 0.3).max(0.5 * s);
        let hand = c.at(at);
        let mut end = Self::new(id, at, hand, me, false);
        end.face = -l.n;
        let up = (Vec3::Y + l.n * 0.42).normalize();
        let feet = hand - up * 0.70 * s - end.face * 0.21 * s - Vec3::Y * 0.96 * s;
        let mut w = Way::new("rope_on", "tr_mantle", me, yaw_of(-l.n), Then::Rope(id, at));
        w.floor = f32::MIN;
        w = w.to(0.36, l.p - l.n * 0.02 * s - Vec3::Y * 0.22 * s, 24.0);
        w = w.to(0.34, l.p.lerp(feet, 0.62).with_y(l.p.y - 0.72 * s) + l.n * 0.12 * s, 30.0).to(0.36, feet, 0.0);
        for k in [LEFT, RIGHT] {
            end.at[k] = at - if k == LEFT { 0.0 } else { APART * s };
            w = w.grab(if k == LEFT { 0.10 } else { 0.42 }, k, end.grip(k, c.p[0]), 0, 0.22);
        }
        Some(w)
    }
    /// Ruhig am Seil, `at` Meter unter seinem Anfang
    pub fn hold(id: u32, at: f32, me: &Me, cx: &Ctx) -> Option<Self> {
        Some(Self::new(id, at, super::cord(id, cx)?.at(at), me, false))
    }
}
