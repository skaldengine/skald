use crate::MistGpu;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec3Swizzles};

const SIDE: usize = 32;
const FIELDS: usize = 1024;
const SPARE: f32 = 0.02;
const WIDE: f32 = 1.6;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MistMapGpu {
    cells_at: [f32; 4],
    rays_at: [f32; 4],
    cells: [u32; FIELDS],
    rays: [u32; FIELDS],
}

type Bounds = (Vec2, Vec2);

pub fn list(mists: &[MistGpu], cam: Vec3, reach: f32) -> Vec<u32> {
    let mut out: Vec<u32> = bytemuck::cast_slice(mists).to_vec();
    out.extend(bytemuck::cast_slice::<_, u32>(&[map(mists, cam, reach)]));
    out
}
fn map(mists: &[MistGpu], cam: Vec3, reach: f32) -> MistMapGpu {
    let mut m = MistMapGpu::zeroed();
    let here: Vec<Bounds> = mists.iter().map(|m| around(m, 0.0)).collect();
    let half = Vec2::splat(reach * WIDE);
    m.cells_at = mark(&here, (cam.xz() - half, cam.xz() + half), &mut m.cells);
    let near: Vec<Bounds> = mists.iter().map(|m| around(m, reach * 1.001 + 0.01)).collect();
    let all = near.iter().fold((Vec2::MAX, Vec2::MIN), |all, b| (all.0.min(b.0), all.1.max(b.1)));
    m.rays_at = mark(&near, all, &mut m.rays);
    m
}
fn around(m: &MistGpu, more: f32) -> Bounds {
    let half = |axis: [f32; 3]| (Vec3::from(axis) / Vec3::from(axis).length_squared()).xz().abs();
    let (at, half) = (Vec3::from(m.pos).xz(), half(m.x) + half(m.y) + half(m.z) + more);
    (at - half, at + half)
}
fn mark(boxes: &[Bounds], (low, high): Bounds, fields: &mut [u32; FIELDS]) -> [f32; 4] {
    let scale = SIDE as f32 / (high - low).max(Vec2::splat(0.01));
    let last = SIDE as f32 - 1.0;
    for (k, (from, to)) in boxes.iter().enumerate() {
        let from = ((from - low) * scale - SPARE).floor().max(Vec2::ZERO);
        let to = ((to - low) * scale + SPARE).floor().min(Vec2::splat(last));
        if from.x > to.x || from.y > to.y {
            continue;
        }
        for z in from.y as usize..=to.y as usize {
            for field in &mut fields[z * SIDE + from.x as usize..=z * SIDE + to.x as usize] {
                *field |= 1 << k;
            }
        }
    }
    [low.x, low.y, scale.x, scale.y]
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;

    const CAM: Vec3 = Vec3::new(40.0, 3.0, 300.0);

    struct Dice(u32);
    impl Dice {
        fn next(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(747796405).wrapping_add(2891336453);
            (self.0 >> 8) as f32 / 16777216.0
        }
        fn within(&mut self, low: f32, high: f32) -> f32 {
            low + (high - low) * self.next()
        }
        fn place(&mut self, (low, high): (Vec3, Vec3)) -> Vec3 {
            low + (high - low) * Vec3::new(self.next(), self.next(), self.next())
        }
        fn way(&mut self) -> Vec3 {
            let (y, turn) = (self.within(-1.0, 1.0), self.within(0.0, std::f32::consts::TAU));
            let flat = (1.0 - y * y).sqrt();
            Vec3::new(flat * turn.cos(), y, flat * turn.sin())
        }
    }
    fn mist(pos: Vec3, size: Vec3, turn: [f32; 2]) -> MistGpu {
        let q = Quat::from_rotation_y(turn[0]) * Quat::from_rotation_x(turn[1]);
        let [x, y, z] = [Vec3::X / size.x, Vec3::Y / size.y, Vec3::Z / size.z].map(|a| (q * a).to_array());
        MistGpu { pos: pos.into(), x, y, z, kind: 1, density: 0.005, ..MistGpu::zeroed() }
    }
    fn road() -> Vec<MistGpu> {
        let one = |k: usize| {
            let (way, big) = (k as f32 * 90.0 - 900.0, if k % 5 == 4 { 0.1 } else { 1.0 });
            let pos = Vec3::new((way * 0.004).sin() * 160.0, 4.0, way);
            mist(pos, Vec3::new(44.0, 11.0, 84.0) * big, [(way * 0.004).cos() * 0.6, 0.05])
        };
        (0..32).map(one).collect()
    }
    fn puffs() -> Vec<MistGpu> {
        let mut dice = Dice(7);
        let mut one = |_| {
            let pos = dice.place((Vec3::new(-60.0, 0.0, 200.0), Vec3::new(140.0, 9.0, 400.0)));
            let size = dice.place((Vec3::splat(0.05), Vec3::new(12.0, 3.0, 5.0)));
            mist(pos, size, [dice.within(-3.0, 3.0), dice.within(-1.0, 1.0)])
        };
        (0..11).map(&mut one).collect()
    }
    fn local(m: &MistGpu, p: Vec3) -> Vec3 {
        Vec3::from([m.x, m.y, m.z].map(|a| Vec3::from(a).dot(p)))
    }
    fn hit(m: &MistGpu, o: Vec3, d: Vec3, far: f32) -> bool {
        let (q, v) = (local(m, o - Vec3::from(m.pos)), local(m, d));
        let (a, b) = ((-1.0 - q) / v, (1.0 - q) / v);
        a.min(b).max_element().max(0.0) < a.max(b).min_element().min(far)
    }
    fn field(at: [f32; 4], p: Vec3) -> Option<usize> {
        let q = (p.xz() - Vec2::new(at[0], at[1])) * Vec2::new(at[2], at[3]);
        let inside = q.min_element() >= 0.0 && q.max_element() < SIDE as f32;
        inside.then(|| q.y as usize * SIDE + q.x as usize)
    }
    fn whole(mists: &[MistGpu], more: f32) -> (Vec3, Vec3) {
        let all =
            mists.iter().map(|m| around(m, more)).fold((Vec2::MAX, Vec2::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        (all.0.extend(-20.0).xzy(), all.1.extend(40.0).xzy())
    }

    #[test]
    fn no_ray_misses_a_mist_however_long_and_slanted_it_is() {
        for (mists, reach) in [(road(), 70.0), (road(), 400.0), (road(), 6000.0), (puffs(), 70.0), (puffs(), 5.0)] {
            let (map, mut dice, room) = (map(&mists, CAM, reach), Dice(3), whole(&mists, reach * 1.2));
            let (mut hits, mut far) = (0, 0);
            for n in 0..200_000 {
                let (o, mut d) = (dice.place(room), dice.way());
                if n % 2 == 0 {
                    d = (d * Vec3::new(1.0, 0.05, 1.0)).normalize();
                }
                let bits = field(map.rays_at, o).map_or(0, |k| map.rays[k]);
                for (k, m) in mists.iter().enumerate().filter(|(_, m)| hit(m, o, d, reach)) {
                    hits += 1;
                    far += usize::from(!hit(m, o, d, reach * 0.7));
                    assert!(bits >> k & 1 == 1, "a ray of {reach} m from {o} to {d} misses mist {k}");
                }
            }
            assert!(hits > 300 && far > 40, "{hits} hits, {far} of them far away, say nothing for {reach} m");
        }
    }
    #[test]
    fn every_place_in_a_mist_finds_it() {
        for (mists, reach) in [(road(), 70.0), (road(), 400.0), (puffs(), 70.0)] {
            let (map, mut dice) = (map(&mists, CAM, reach), Dice(5));
            let mut found = 0;
            for _ in 0..200_000 {
                let p =
                    CAM + dice.place((Vec3::splat(-2.0 * reach), Vec3::splat(2.0 * reach))) * Vec3::new(1.0, 0.1, 1.0);
                let bits = field(map.cells_at, p).map_or(u32::MAX, |k| map.cells[k]);
                for (k, _) in
                    mists.iter().enumerate().filter(|(_, m)| local(m, p - Vec3::from(m.pos)).abs().max_element() < 1.0)
                {
                    found += 1;
                    assert!(bits >> k & 1 == 1, "{p} is in mist {k}, which the map does not know");
                }
            }
            assert!(found > 20, "only {found} places are in a mist");
        }
    }
    #[test]
    fn along_a_road_a_ray_asks_only_the_mists_around_it() {
        let mean = |reach: f32| {
            let mists = road();
            let map = map(&mists, CAM, reach);
            let ask = |m: &MistGpu| map.rays[field(map.rays_at, m.pos.into()).unwrap()].count_ones() as f32;
            mists.iter().map(ask).sum::<f32>() / mists.len() as f32
        };
        assert!(mean(70.0) < 6.0, "{} of 32 mists at 70 m", mean(70.0));
        assert!(mean(300.0) < 12.0, "{} of 32 mists at 300 m", mean(300.0));
    }
}
