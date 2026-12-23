//! Wo alles vor einem Augenblick war: Ein Schuss gilt dem, was der Schütze auf seinem Bildschirm sah.
use super::stage::Stage;
use crate::world::{CHAR, World};
use glam::{Quat, Vec3};
use std::collections::VecDeque;

pub struct Stand {
    ent: u32,
    pos: Vec3,
    rot: Quat,
    bones: Vec<(Quat, Vec3)>,
}
#[derive(Default)]
pub struct Past(VecDeque<(f64, Vec<Stand>)>);

impl Past {
    pub fn clear(&mut self) {
        self.0.clear();
    }
    /// Den jetzigen Augenblick merken. `most`: so viele Millisekunden reicht das Gedächtnis
    pub fn keep(&mut self, w: &World, stage: &Stage, most: f32) {
        if most <= 0.0 {
            return;
        }
        let old = stage.secs - most as f64 / 1000.0 - 0.05;
        let mut list = vec![];
        while self.0.len() > 1 && self.0[1].0 < old {
            // Den Platz des ältesten gleich wieder benutzen
            list = self.0.pop_front().map(|p| p.1).unwrap_or_default();
        }
        let mut n = 0;
        for e in stage.live.keys().filter_map(|id| w.get(*id)) {
            let bones = e.char.as_ref().map_or(&[][..], |c| &c.anim.global);
            if n == list.len() {
                list.push(Stand { ent: 0, pos: Vec3::ZERO, rot: Quat::IDENTITY, bones: vec![] });
            }
            let s = &mut list[n];
            (s.ent, s.pos, s.rot) = (e.id, e.pos, e.rot);
            s.bones.clear();
            s.bones.extend_from_slice(bones);
            n += 1;
        }
        list.truncate(n);
        self.0.push_back((stage.secs, list));
    }
    /// Alles außer `without` dorthin stellen, wo es zur Sekunde `t` war. Gibt zurück, wo es jetzt ist und wohin es kam
    pub fn go(&self, w: &mut World, t: f64, without: Option<u32>) -> Vec<(Stand, Vec3)> {
        let k = self.0.partition_point(|p| p.0 <= t);
        let (Some(a), Some(b)) = (self.0.get(k.saturating_sub(1)), self.0.get(k).or(self.0.back())) else {
            return vec![];
        };
        let u = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) as f32 } else { 0.0 };
        let mut now = vec![];
        for s in a.1.iter().filter(|s| Some(s.ent) != without) {
            let Some(e) = w.get_mut(s.ent) else { continue };
            let next = b.1.binary_search_by_key(&s.ent, |s| s.ent).map_or(s, |k| &b.1[k]);
            // Dazwischen ist es gesprungen
            let next = if next.pos.distance(s.pos) > 3.0 { s } else { next };
            let mut old = Stand { ent: s.ent, pos: e.pos, rot: e.rot, bones: vec![] };
            (e.pos, e.rot) = (s.pos.lerp(next.pos, u), s.rot.slerp(next.rot, u));
            if let Some(c) = &mut e.char
                && c.anim.global.len() == s.bones.len()
                && next.bones.len() == s.bones.len()
            {
                let mid = s.bones.iter().zip(&next.bones).map(|(a, b)| (a.0.slerp(b.0, u), a.1.lerp(b.1, u)));
                old.bones = std::mem::replace(&mut c.anim.global, mid.collect());
            }
            now.push((old, e.pos));
        }
        now
    }
    /// Zurück in die Gegenwart. Was inzwischen jemand versetzt hat, bleibt dort
    pub fn back(w: &mut World, now: Vec<(Stand, Vec3)>) {
        for (s, then) in now {
            let Some(e) = w.get_mut(s.ent) else { continue };
            if e.pos == then {
                (e.pos, e.rot) = (s.pos, s.rot);
            }
            if let Some(c) = e.char.as_mut().filter(|_| !s.bones.is_empty()) {
                c.anim.global = s.bones;
            }
        }
    }
}
/// Was ein Schuss trifft
pub struct Shot {
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
    /// Fester Körper oder Figur, 0 = Gelände
    pub entity: u32,
    /// Getroffene Stelle einer Figur, ab 0
    pub part: Option<usize>,
}
/// Das Nächste auf dem Strahl: Festes oder die treffbare Stelle einer Figur
pub fn ray(w: &World, from: Vec3, dir: Vec3, max: f32, without: Option<u32>) -> Option<Shot> {
    let d = dir.try_normalize()?;
    // `max` kommt aus dem Skript: ohne Länge trifft er nichts
    if max.is_nan() || max < 0.0 {
        return None;
    }
    let solid = w.phys.ray(from, d, max, w.height.as_deref());
    let mut best = solid.map(|h| Shot { pos: h.pos, normal: h.normal, dist: h.dist, entity: h.entity, part: None });
    let figures = w.entities.of(CHAR).filter(|e| Some(e.id) != without && e.visible);
    for (e, c) in figures.filter_map(|e| Some((e, e.char.as_ref().filter(|c| c.hurtable)?))) {
        // Weit daneben
        let mid = e.pos + Vec3::Y * c.desc.height * e.scale.x * 0.5;
        let along = (mid - from).dot(d).clamp(0.0, max);
        if (from + d * along).distance(mid) > c.desc.height * e.scale.x + 1.0 {
            continue;
        }
        let body = (e.pos + Vec3::Y * c.desc.radius, e.pos + Vec3::Y * (c.desc.height - c.desc.radius), c.desc.radius);
        let zones = c.hurt.iter().map(|(a, b, r)| (c.anim.global[*a].1, c.anim.global[*b].1, r * e.scale.x));
        for (k, (a, b, r)) in zones.chain(c.hurt.is_empty().then_some(body)).enumerate() {
            if let Some(t) = capsule(from, d, a, b, r)
                && t <= max
                && best.as_ref().is_none_or(|s| t < s.dist)
            {
                let pos = from + d * t;
                let axis = (b - a).normalize_or_zero();
                let on = a + axis * (pos - a).dot(axis).clamp(0.0, a.distance(b));
                let normal = (pos - on).normalize_or(-d);
                best = Some(Shot { pos, normal, dist: t, entity: e.id, part: Some(k) });
            }
        }
    }
    best
}
/// Wo der Strahl die Kapsel zuerst berührt
fn capsule(o: Vec3, d: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<f32> {
    let ball = |c: Vec3| {
        let (m, q) = ((o - c).dot(d), (o - c).length_squared() - r * r);
        if q <= 0.0 {
            return Some(0.0);
        }
        let h = m * m - q;
        (h >= 0.0 && m < 0.0).then(|| -m - h.sqrt())
    };
    let (ba, oa) = (b - a, o - a);
    let (baba, bard, baoa) = (ba.dot(ba), ba.dot(d), ba.dot(oa));
    let k2 = baba - bard * bard;
    let mut side = None;
    if baba > 1e-8 && k2 > 1e-8 {
        let (k1, k0) = (baba * oa.dot(d) - baoa * bard, baba * oa.length_squared() - baoa * baoa - r * r * baba);
        let h = k1 * k1 - k2 * k0;
        if h >= 0.0 {
            let t = (-k1 - h.sqrt()) / k2;
            let y = baoa + t * bard;
            side = (t >= 0.0 && y > 0.0 && y < baba).then_some(t);
        }
    }
    [side, ball(a), ball(b)].into_iter().flatten().min_by(f32::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_ray_meets_a_capsule_from_all_sides() {
        let (a, b) = (Vec3::ZERO, Vec3::Y * 2.0);
        let near = |o: Vec3, d: Vec3, want: Option<f32>| {
            let t = capsule(o, d, a, b, 0.5);
            assert!(t.zip(want).map_or(t == want, |(a, b)| (a - b).abs() < 1e-4), "{o} {d}: {t:?} {want:?}");
        };
        near(Vec3::new(3.0, 1.0, 0.0), Vec3::NEG_X, Some(2.5));
        near(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y, Some(2.5));
        near(Vec3::new(0.0, -3.0, 0.0), Vec3::Y, Some(2.5));
        near(Vec3::new(3.0, 1.0, 0.0), Vec3::X, None);
        near(Vec3::new(3.0, 1.0, 0.6), Vec3::NEG_X, None);
        near(Vec3::new(3.0, 2.4, 0.0), Vec3::NEG_X, Some(2.7));
    }
}
