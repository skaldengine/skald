//! Steht etwas Festes noch auf etwas anderem? Gefragt wird an vielen Stellen unter ihm: Was liegt dort direkt an seiner
//! Unterseite? Und dann, ob es auf diesen Stellen stehen bliebe oder kippte.
use super::{Phys, Tag, g, layer::group, v};
use glam::{Vec2, Vec3};
use rapier3d::{
    parry::bounding_volume::{Aabb, BoundingVolume},
    prelude::*,
};

/// So weit darf die Unterseite über dem liegen, worauf sie steht, m
const GAP: f32 = 0.06;
/// Abstand der Stellen, m, und wie viele es je Richtung höchstens sind
const CELL: f32 = 0.25;
const MOST: f32 = 10.0;
/// Dazu höchstens etwa so viele über Pfosten und anderem Schmalen
const THIN: usize = 400;
/// In so viele Richtungen könnte es kippen
const WAYS: u32 = 16;

impl Phys {
    /// Hat sich in der Nähe dieses Dings etwas Festes geändert?
    pub(crate) fn is_shaken(&self, id: u32, shaken: &[(Vec3, Vec3)]) -> bool {
        let Some((low, high)) = self.bounds_of(id, None) else { return false };
        let (low, high) = (low - GAP * 2.0, high + GAP * 2.0);
        shaken.iter().any(|(a, b)| low.cmple(*b).all() && high.cmpge(*a).all())
    }
    /// Steht dieses feste Ding, oder nur das Stück `part` davon, noch auf dem Boden oder etwas Festem und kippt nicht?
    /// Was nur neben oder über ihm ist, hält es nicht. `ground`: Höhe des Geländes
    pub(crate) fn stands_on(&self, id: u32, part: Option<u32>, ground: impl Fn(f32, f32) -> f32) -> bool {
        self.feel_feet(id, part, ground, |_| {})
    }
    /// Dasselbe, und `on` erfährt für jede tragende Stelle, was dort trägt: `None` ist das Gelände
    pub(crate) fn feel_feet(
        &self,
        id: u32,
        part: Option<u32>,
        ground: impl Fn(f32, f32) -> f32,
        mut on: impl FnMut(Option<Tag>),
    ) -> bool {
        let Some((low, high)) = self.bounds_of(id, part) else { return true };
        let mine = |t: &Tag| t.id == id && part.is_none_or(|k| t.part == k);
        let size = Vec2::new(high.x - low.x, high.z - low.z);
        let count = (size / CELL).ceil().clamp(Vec2::splat(2.0), Vec2::splat(MOST));
        let cell = size / count;
        let (mut held, mut mid, mut all) = (vec![], Vec2::ZERO, 0.0f32);
        let grid = (0..(count.x * count.y) as u32).map(|k| {
            let at = Vec2::new((k % count.x as u32) as f32, (k / count.x as u32) as f32);
            (Vec2::new(low.x, low.z) + cell * (at + 0.5), true)
        });
        let posts = self.posts(id, low, high, cell).into_iter().map(|p| (p, false));
        for (p, even) in grid.chain(posts) {
            let layers = self.layers(p, low.y - 1.0, high.y + 1.0);
            let own = layers.iter().filter(|l| mine(&l.0));
            let (foot, thick) = own.fold((f32::MAX, 0.0f32), |(f, t), l| {
                // Ein Netz ohne Unterseite reicht für diese Frage bis zu seinem tiefsten Punkt
                let from = l.1.max(low.y);
                (f.min(from), t + (l.2 - from).max(0.0))
            });
            if foot == f32::MAX {
                continue;
            }
            if even {
                mid += p * (thick + 1e-4);
                all += thick + 1e-4;
            }
            // Zwei, die auf gleicher Höhe ineinanderstecken, trügen sich sonst gegenseitig
            let under = |l: &(Tag, f32, f32)| l.0.id != id && l.1 < foot - 0.01 && l.2 >= foot - GAP;
            let (soil, stone) = (ground(p.x, p.y) >= foot - GAP, layers.iter().find(|l| under(*l)));
            if soil || stone.is_some() {
                held.push(p);
                on(stone.map(|l| l.0).filter(|_| !soil));
            }
        }
        if all == 0.0 {
            return true;
        }
        // Gibt es eine Seite, auf der es gar nichts mehr hält, fällt es dorthin
        let (mid, slack) = (mid / all, cell.max_element() * 0.5);
        !held.is_empty()
            && (0..WAYS).all(|k| {
                let way = Vec2::from_angle(k as f32 * std::f32::consts::TAU / WAYS as f32);
                held.iter().any(|p| (*p - mid).dot(way) >= -slack)
            })
    }
    /// Stellen über allem, was so schmal ist, dass das Raster daran vorbeigehen kann
    fn posts(&self, id: u32, low: Vec3, high: Vec3, cell: Vec2) -> Vec<Vec2> {
        let f = QueryFilter::only_fixed().groups(group(Group::GROUP_3, Group::GROUP_1));
        let q = self.w.query_pipeline_with_filter(f);
        let near = Aabb::new(v(low - Vec3::Y * GAP), v(high));
        let mut out = vec![];
        for (_, c) in q.intersect_aabb_conservative(near) {
            let b = c.compute_aabb();
            let (from, to) = (g(b.mins).max(low), g(b.maxs).min(high));
            let (from, to) = (Vec2::new(from.x, from.z), Vec2::new(to.x, to.z));
            let slim = (to - from).cmplt(cell * 2.0).any() && (to - from).cmpgt(Vec2::ZERO).all();
            if Tag::of(c.user_data).id != id && slim && out.len() < THIN {
                out.extend((0..9).map(|k| {
                    from.lerp(to, 0.5) + (to - from) * Vec2::new((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0) / 3.0
                }));
            }
        }
        out
    }
    /// Quader um den festen Körper eines Dings oder um das, was von ihm noch steht
    pub(crate) fn bounds_of(&self, id: u32, part: Option<u32>) -> Option<(Vec3, Vec3)> {
        let ruin = self.ruins.get(&id).and_then(|h| self.w.bodies.get(*h)).map(|b| b.colliders()).unwrap_or_default();
        let all = self.fixed.get(&id).into_iter().chain(ruin).filter_map(|c| self.w.colliders.get(*c));
        let all = all.filter(|c| part.is_none_or(|k| Tag::of(c.user_data).part == k));
        let b = all.map(|c| c.compute_aabb()).reduce(|a, b| a.merged(&b))?;
        Some((g(b.mins), g(b.maxs)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{boxed, turned};
    use super::*;
    use glam::Quat;

    /// Ein Balken von 4 m auf zwei Pfosten. Welche Pfosten stehen, sagt `posts`
    fn beam(posts: &[(u32, f32)], q: Quat) -> bool {
        let mut p = Phys::default();
        turned(&mut p, 1, Vec3::Y * 3.1, Vec3::new(2.0, 0.1, 0.1), q);
        for (id, x) in posts {
            boxed(&mut p, *id, q * Vec3::X * *x + Vec3::Y * 1.5, Vec3::new(0.15, 1.5, 0.15));
        }
        p.step(1.0 / 60.0, |_, _, _| {});
        p.stands_on(1, None, |_, _| 0.0)
    }
    #[test]
    fn a_beam_needs_a_post_on_both_sides_of_its_middle() {
        for q in [Quat::IDENTITY, Quat::from_rotation_y(0.7)] {
            assert!(beam(&[(2, -1.8), (3, 1.8)], q));
            assert!(beam(&[(2, 0.0)], q), "it is balanced");
            assert!(!beam(&[(2, -1.8)], q), "it would tip over");
            assert!(!beam(&[], q));
        }
    }
    #[test]
    fn the_ground_carries_and_what_hangs_above_does_not() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::Y * 2.0, Vec3::splat(0.5));
        boxed(&mut p, 2, Vec3::Y * 3.0, Vec3::splat(0.5));
        // Gleich hoch und ineinander: Keiner trägt den anderen
        boxed(&mut p, 3, Vec3::new(0.8, 2.0, 0.0), Vec3::splat(0.5));
        p.step(1.0 / 60.0, |_, _, _| {});
        assert!(!p.stands_on(1, None, |_, _| 0.0) && p.stands_on(2, None, |_, _| 0.0));
        assert!(p.stands_on(1, None, |_, _| 1.5) && !p.stands_on(3, None, |_, _| 1.3));
        assert!(p.is_shaken(1, &[(Vec3::new(-0.1, 0.0, -0.1), Vec3::new(0.1, 1.45, 0.1))]));
        assert!(!p.is_shaken(1, &[(Vec3::splat(5.0), Vec3::splat(6.0))]));
    }
}
