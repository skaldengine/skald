use crate::assets::Height;
use glam::Vec3;

const CLOSE: f32 = 5e-4;
const STRIDE: f32 = 0.1;
const LEAP: f32 = 0.35;
const HALVES: usize = 14;

pub(super) fn meet(h: &Height, from: Vec3, dir: Vec3, max: f32) -> Option<(f32, Vec3)> {
    let mut dist = 0.0;
    for _ in 0..3 {
        let p = from + dir * dist;
        let normal = h.normal(p.x, p.z);
        let lean = normal.dot(dir);
        if lean > -0.02 {
            break;
        }
        let go = (h.at(p.x, p.z) - p.y) * normal.y / lean;
        dist += go;
        if go.abs() < CLOSE {
            return (0.0..=max).contains(&dist).then_some((dist, normal));
        }
    }
    search(h, from, dir, max)
}
fn search(h: &Height, from: Vec3, dir: Vec3, max: f32) -> Option<(f32, Vec3)> {
    let over = |t: f32| {
        let p = from + dir * t;
        p.y - h.at(p.x, p.z)
    };
    let (mut a, mut gap) = (0.0, over(0.0));
    while a < max {
        let mut b = (a + STRIDE.max(gap * LEAP)).min(max);
        gap = over(b);
        if gap > 0.0 {
            a = b;
            continue;
        }
        for _ in 0..HALVES {
            let m = (a + b) * 0.5;
            if over(m) > 0.0 { a = m } else { b = m }
        }
        let p = from + dir * b;
        return Some((b, h.normal(p.x, p.z)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const REACH: f32 = 2.5;

    fn waves() -> Height {
        let (n, step) = (481, 0.25);
        let y = |i: usize, j: usize| {
            let (x, z) = (i as f32 * step, j as f32 * step);
            1.5 * (x * 0.45 + (z * 0.31).sin()).sin() + 0.8 * (z * 0.83 + x * 0.21).cos()
        };
        Height::new(n, -60.0, step, (0..n * n).map(|k| y(k / n, k % n)).collect())
    }
    fn rays(h: &Height, high: f32) -> Vec<(Vec3, Vec3)> {
        let mut all = vec![];
        for k in 0..2400 {
            let (x, z) = ((k % 49) as f32 * 1.13 - 27.0, (k / 49) as f32 * 1.07 - 26.0);
            let (s, c) = (k as f32 * 0.7).sin_cos();
            let down = [0.06, 0.1, 0.13, 0.4, 0.9][k % 5];
            let flat = (1.0f32 - down * down).sqrt();
            all.push((Vec3::new(x, h.at(x, z) + high, z), Vec3::new(s * flat, -down, c * flat)));
        }
        all
    }
    fn lowest(h: &Height, from: Vec3, dir: Vec3) -> f32 {
        let gap = |k: i32| {
            let p = from + dir * (k as f32 * REACH / 250.0);
            p.y - h.at(p.x, p.z)
        };
        (0..=250).map(gap).fold(f32::MAX, f32::min)
    }
    #[test]
    fn a_ray_that_ends_above_the_land_meets_nothing() {
        let h = waves();
        for high in [0.6, 3.0, 10.0] {
            let free: Vec<_> = rays(&h, high).into_iter().filter(|(p, d)| lowest(&h, *p, *d) > 0.01).collect();
            assert!(free.len() > 1000, "only {} rays from {high} m stay in the air", free.len());
            let wrong = free.iter().filter(|(p, d)| meet(&h, *p, *d, REACH).is_some()).count();
            assert_eq!(wrong, 0, "of {} rays from {high} m that end in the air", free.len());
        }
    }
    #[test]
    fn a_ray_into_the_land_meets_it_on_its_surface() {
        let h = waves();
        let mut met = 0;
        for (p, d) in [0.1, 0.4, 1.0].into_iter().flat_map(|high| rays(&h, high)) {
            let end = p + d * REACH;
            if end.y > h.at(end.x, end.z) - 0.02 {
                continue;
            }
            let (dist, normal) = meet(&h, p, d, REACH).unwrap_or_else(|| panic!("{p} {d} goes through the land"));
            let at = p + d * dist;
            assert!((at.y - h.at(at.x, at.z)).abs() < 2e-3 && normal.y > 0.2, "{p} {d}: {at} {normal}");
            met += 1;
        }
        assert!(met > 1000, "only {met} rays end in the land");
    }
}
