//! Das Gelände als Kollisionsfläche für lose Teile: Kacheln, die unter ihnen entstehen, egal wie groß die Welt ist.
use super::{Phys, Tag, V, g, layer::*, sane};
use crate::assets::Height;
use glam::{Vec2, Vec3};
use rapier3d::{
    parry::{
        shape::{HeightField, HeightFieldCellStatus},
        utils::Array2,
    },
    prelude::*,
};
use std::collections::BTreeSet;

/// Kante einer Kachel in Metern und ihre Felder je Kante
const SIZE: f32 = 30.0;
const CELLS: usize = 32;
/// Mehr Kacheln bleiben nicht liegen, wenn niemand sie braucht
const KEEP: usize = 64;
/// Weiter voraus liegt kein Boden bereit, auch nicht unter einem Geschoss
const FAST: f32 = 90.0;
/// So weit ragt etwas Großes über seine Mitte hinaus
const AROUND: f32 = 3.0;

fn tile(x: f32) -> i32 {
    (x / SIZE).floor() as i32
}

impl Phys {
    /// Das Gelände hat sich geändert: Kacheln entstehen beim nächsten Bild neu.
    pub fn renew_soil(&mut self) {
        for k in std::mem::take(&mut self.soil).into_values() {
            self.w.remove_collider(k);
        }
    }
    pub fn renew_soil_where(&mut self, areas: Option<Vec<(Vec2, Vec2)>>) {
        match areas {
            Some(all) => all.into_iter().for_each(|(lo, hi)| self.lift_soil(lo, hi)),
            None => self.renew_soil(),
        }
    }
    /// Nur in diesem Rechteck hat es sich geändert. Wer dort schläft, liegt vielleicht gleich in der Luft
    pub fn renew_soil_in(&mut self, lo: Vec2, hi: Vec2) {
        self.lift_soil(lo, hi);
        let (lo, hi) = (lo - AROUND, hi + AROUND);
        self.mark(0, Vec3::new(lo.x, -1e5, lo.y), Vec3::new(hi.x, 1e5, hi.y));
    }
    fn lift_soil(&mut self, lo: Vec2, hi: Vec2) {
        let (a, b) = ((tile(lo.x), tile(lo.y)), (tile(hi.x), tile(hi.y)));
        let near = |k: &&(i32, i32)| k.0 >= a.0 && k.0 <= b.0 && k.1 >= a.1 && k.1 <= b.1;
        for k in self.soil.keys().filter(near).copied().collect::<Vec<_>>() {
            self.w.remove_collider(self.soil.remove(&k).unwrap());
        }
        let (lo, hi) = (lo - AROUND, hi + AROUND);
        let there = |b: &RigidBody| {
            let p = g(b.translation());
            b.is_dynamic() && b.is_sleeping() && p.x >= lo.x && p.z >= lo.y && p.x <= hi.x && p.z <= hi.y
        };
        let asleep: Vec<RigidBodyHandle> = self.w.bodies.iter().filter(|b| there(b.1)).map(|b| b.0).collect();
        asleep.into_iter().for_each(|h| self.w.bodies[h].wake_up(true));
    }
    /// Kacheln unter allen losen Teilen und dort, wo sie in den nächsten Bildern sein werden.
    pub fn tiles(&mut self, h: &Height, dt: f32) {
        let mut want = BTreeSet::new();
        // Was schläft, hat seine Kacheln längst. Nur wer aufräumt, muss auch danach fragen
        let all = self.soil.is_empty() || self.soil.len() > KEEP.max(self.soil_most);
        let mut last = None;
        // Autos spüren den Boden selbst, siehe `car.rs`
        let car = |c: &ColliderHandle| self.w.colliders[*c].collision_groups().memberships.contains(CAR);
        let rolls = |b: &RigidBody| b.colliders().first().is_some_and(car);
        for (_, b) in self.w.bodies.iter().filter(|b| b.1.is_dynamic() && (all || !b.1.is_sleeping()) && !rolls(b.1)) {
            crate::tally::add("body asked for its soil", 1);
            let p = g(b.translation());
            let r = 3.0 + sane::near(b.linvel() * dt * 4.0, FAST);
            let area = [tile(p.x - r), tile(p.x + r), tile(p.z - r), tile(p.z + r)];
            // Tausend Kisten eines Haufens brauchen dieselben Kacheln
            if last.replace(area) != Some(area) {
                (area[0]..=area[1]).for_each(|x| want.extend((area[2]..=area[3]).map(|z| (x, z))));
            }
        }
        for k in want.iter().filter(|k| !self.soil.contains_key(k)).copied().collect::<Vec<_>>() {
            let c = self.w.insert_collider(build(h, k), None);
            self.soil.insert(k, c);
        }
        if all {
            if self.soil.len() > KEEP.max(want.len()) {
                for k in self.soil.keys().filter(|k| !want.contains(k)).copied().collect::<Vec<_>>() {
                    self.w.remove_collider(self.soil.remove(&k).unwrap());
                }
            }
            self.soil_most = want.len() + want.len() / 4;
        }
    }
}
impl Phys {
    /// Kacheln sofort anlegen, für jemanden, der dort gleich danach tastet
    pub(super) fn lay(&mut self, h: &Height, lo: Vec3, hi: Vec3) {
        for x in tile(lo.x)..=tile(hi.x) {
            for k in (tile(lo.z)..=tile(hi.z)).map(|z| (x, z)) {
                if self.soil.contains_key(&k) {
                    continue;
                }
                let c = self.w.insert_collider(build(h, k), None);
                let bounds = self.w.colliders[c].compute_aabb();
                self.w.broad_phase.set_aabb(&self.w.integration_parameters, c, bounds);
                self.soil.insert(k, c);
            }
        }
    }
}
fn build(h: &Height, (kx, kz): (i32, i32)) -> ColliderBuilder {
    crate::tally::add("soil tile", 1);
    let (n, step) = (CELLS + 1, SIZE / CELLS as f32);
    let (x0, z0) = (kx as f32 * SIZE, kz as f32 * SIZE);
    let mut a = Array2::zeros(n, n);
    for i in 0..n {
        for j in 0..n {
            // Zeilen laufen entlang z, Spalten entlang x
            a[(i, j)] = h.wide(x0 + j as f32 * step, z0 + i as f32 * step);
        }
    }
    let mid = Vec3::new(x0 + SIZE * 0.5, 0.0, z0 + SIZE * 0.5);
    let mut field = HeightField::new(a, V::new(SIZE, 1.0, SIZE));
    if h.is_land() {
        // Wo eine Höhle den Boden öffnet, fällt man hinein
        let open = |i: usize, j: usize| h.open(x0 + (j as f32 + 0.5) * step, z0 + (i as f32 + 0.5) * step);
        for k in (0..CELLS * CELLS).filter(|k| open(k / CELLS, k % CELLS)) {
            field.set_cell_status(k / CELLS, k % CELLS, HeightFieldCellStatus::CELL_REMOVED);
        }
    }
    ColliderBuilder::new(SharedShape::new(field))
        .translation(super::v(mid))
        .friction(0.9)
        .user_data(Tag::new(0, 0, EARTH).pack())
        .collision_groups(group(SOIL, Group::ALL ^ FIXED))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ColliderDesc;
    use glam::Quat;
    fn hill() -> Height {
        let n = 1025;
        Height::new(n, -512.0, 1.0, (0..n * n).map(|k| (k / n) as f32 * 0.05).collect())
    }
    /// Kugel fallen lassen, gibt ihren Ort nach `n` Bildern zurück
    fn drop(p: &mut Phys, h: &Height, at: Vec3, n: usize) -> Vec3 {
        let d = ColliderDesc { shape: "sphere".into(), size: vec![0.2], ..Default::default() };
        p.dynamic(5, &d, "", at + Vec3::Y * (h.at(at.x, at.z) + 1.0), Quat::IDENTITY, Vec3::ONE, 1.0).unwrap();
        let mut y = Vec3::ZERO;
        for _ in 0..n {
            p.tiles(h, 1.0 / 60.0);
            p.step(1.0 / 60.0, |_, q, _| y = q);
        }
        y
    }
    #[test]
    fn soil_carries_far_from_the_origin() {
        let h = hill();
        for at in [Vec3::new(10.0, 0.0, -8.0), Vec3::new(-433.0, 0.0, 389.9)] {
            let mut p = Phys::default();
            let y = drop(&mut p, &h, at, 90);
            assert!((y.y - h.at(y.x, y.z) - 0.2).abs() < 0.05, "{y} {}", h.at(y.x, y.z));
            assert!(p.soil.len() <= 4);
        }
    }
    #[test]
    fn new_soil_carries_after_a_change() {
        let (mut p, low) = (Phys::default(), hill());
        let high = low.moved(Vec3::Y * 3.0);
        let at = drop(&mut p, &low, Vec3::ZERO, 90);
        p.renew_soil();
        assert!(p.soil.is_empty());
        p.remove(5);
        let y = drop(&mut p, &high, at.with_y(0.0), 90);
        assert!((y.y - high.at(y.x, y.z) - 0.2).abs() < 0.05, "{y}");
    }
    #[test]
    fn who_sleeps_on_ground_that_goes_falls() {
        let (mut p, high) = (Phys::default(), hill());
        let low = high.moved(Vec3::NEG_Y * 2.0);
        let at = drop(&mut p, &high, Vec3::ZERO, 400);
        let count = p.soil.len();
        p.renew_soil_in(Vec2::splat(200.0), Vec2::splat(210.0));
        assert_eq!(p.soil.len(), count, "far away nothing changes");
        p.renew_soil_in(Vec2::new(at.x, at.z) - 1.0, Vec2::new(at.x, at.z) + 1.0);
        let mut y = at;
        for _ in 0..90 {
            p.tiles(&low, 1.0 / 60.0);
            p.step(1.0 / 60.0, |_, q, _| y = q);
        }
        assert!(y.y < at.y - 1.5, "{at} {y}");
    }
    #[test]
    fn who_sleeps_on_a_wide_field_is_not_asked_again() {
        let (mut p, h) = (Phys::default(), hill());
        let d = ColliderDesc { shape: "sphere".into(), size: vec![0.2], ..Default::default() };
        for k in 0..100u32 {
            let at = Vec3::new((k % 10) as f32 * 90.0 - 400.0, 90.0, (k / 10) as f32 * 90.0 - 400.0);
            p.dynamic(k + 1, &d, "", at, Quat::IDENTITY, Vec3::ONE, 1.0).unwrap();
        }
        p.tiles(&h, 1.0 / 60.0);
        assert!(p.soil.len() > KEEP, "{}", p.soil.len());
        p.w.bodies.iter_mut().for_each(|b| b.1.sleep());
        let count = p.soil.len();
        let asked = crate::tally::count("body asked for its soil", || (0..60).for_each(|_| p.tiles(&h, 1.0 / 60.0)));
        assert_eq!((asked, p.soil.len()), (0, count));
    }
    #[test]
    fn a_new_zone_leaves_the_soil_elsewhere_alone() {
        let (mut p, h) = (Phys::default(), hill());
        for (id, x) in [(1, 0.0), (2, 300.0)] {
            let d = ColliderDesc { shape: "sphere".into(), size: vec![0.2], ..Default::default() };
            p.dynamic(id, &d, "", Vec3::new(x, 90.0, 0.0), Quat::IDENTITY, Vec3::ONE, 1.0).unwrap();
        }
        p.tiles(&h, 1.0 / 60.0);
        let count = p.soil.len();
        let zone = Height::new(41, -20.0, 1.0, vec![9.0; 41 * 41]).moved(Vec3::X * 300.0);
        let new = h.with(&zone);
        p.renew_soil_where(new.changes(&h));
        let made = crate::tally::count("soil tile", || p.tiles(&new, 1.0 / 60.0));
        assert!(made > 0 && made < count, "{made} of {count} tiles were made again");
    }
    #[test]
    fn unused_tiles_disappear() {
        let (mut p, h) = (Phys::default(), hill());
        drop(&mut p, &h, Vec3::ZERO, 1);
        for k in 0..80 {
            let b = &mut p.w.bodies[p.bodies[&5]];
            b.set_translation(super::super::v(Vec3::new(-400.0 + k as f32 * 10.0, 90.0, 0.0)), true);
            p.tiles(&h, 1.0 / 60.0);
        }
        assert!(p.soil.len() <= KEEP, "{}", p.soil.len());
    }
}
