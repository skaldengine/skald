use glam::{IVec3, Mat4, Vec3};
use std::collections::HashMap;

const SIZES: [f32; 4] = [2.0, 8.0, 32.0, 128.0];
const HEAD: usize = 4;
const MOST: usize = 255;

pub fn table(all: &[Mat4]) -> Vec<u32> {
    let mut cells: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut used = 0;
    for (k, m) in all.iter().enumerate() {
        let half: Vec3 = [m.x_axis, m.y_axis, m.z_axis].iter().map(|a| a.truncate().abs()).sum();
        let level = SIZES.iter().position(|s| half.max_element() * 2.0 <= *s).unwrap_or(SIZES.len() - 1);
        let on = |p: Vec3| (p / SIZES[level]).floor().as_ivec3();
        let (lo, hi) = (on(m.w_axis.truncate() - half), on(m.w_axis.truncate() + half));
        used |= 1 << level;
        for (x, y, z) in
            (lo.x..=hi.x).flat_map(|x| (lo.y..=hi.y).flat_map(move |y| (lo.z..=hi.z).map(move |z| (x, y, z))))
        {
            cells.entry(key(level, IVec3::new(x, y, z))).or_default().push(k as u32);
        }
    }
    let bits = (cells.len() * 2).next_power_of_two().trailing_zeros().max(4);
    let mut out = vec![0; HEAD + (2 << bits)];
    (out[0], out[1]) = (bits, used);
    for (key, mut list) in cells {
        list.dedup();
        let list = &list[list.len().saturating_sub(MOST)..];
        let first = out.len() - HEAD - (2 << bits);
        let mut at = slot(key, bits);
        while out[HEAD + at * 2 + 1] != 0 {
            at = (at + 1) & ((1 << bits) - 1);
        }
        out[HEAD + at * 2] = key;
        out[HEAD + at * 2 + 1] = (first << 8 | list.len()) as u32;
        out.extend_from_slice(list);
    }
    out
}
fn key(level: usize, c: IVec3) -> u32 {
    let [x, y, z] = c.to_array().map(|v| v as u32 & 1023);
    (level as u32) << 30 | x << 20 | y << 10 | z
}
fn slot(key: u32, bits: u32) -> usize {
    (key.wrapping_mul(2_654_435_761) >> (32 - bits)) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::raster::tests::{number, text};
    use glam::Quat;

    fn at(t: &[u32], p: Vec3) -> Vec<u32> {
        let (bits, mut out) = (t[0], vec![]);
        for (level, size) in SIZES.iter().enumerate().filter(|(l, _)| t[1] >> l & 1 != 0) {
            let want = key(level, (p / *size).floor().as_ivec3());
            let mut at = slot(want, bits);
            while t[HEAD + at * 2 + 1] != 0 {
                if t[HEAD + at * 2] == want {
                    let (first, n) = (t[HEAD + at * 2 + 1] as usize >> 8, t[HEAD + at * 2 + 1] as usize & 255);
                    out.extend_from_slice(&t[HEAD + (2 << bits) + first..][..n]);
                }
                at = (at + 1) & ((1 << bits) - 1);
            }
        }
        out.sort();
        out
    }
    fn stain(p: Vec3, half: f32) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(half), Quat::from_rotation_y(0.7), p)
    }
    #[test]
    fn a_place_knows_every_decal_that_lies_on_it() {
        let place =
            |k: usize| Vec3::new((k * 37 % 101) as f32 - 50.0, (k % 7) as f32 - 3.0, (k * 53 % 97) as f32 - 48.0);
        let all: Vec<Mat4> =
            (0..500).map(|k| stain(place(k), 0.1 + (k % 9) as f32)).chain([stain(Vec3::ZERO, 300.0)]).collect();
        let t = table(&all);
        for p in (0..200).map(|k| place(k) + Vec3::new(0.3, 0.1, -0.4)) {
            let inside = |m: &Mat4| m.inverse().transform_point3(p).abs().max_element() <= 1.0;
            let found = at(&t, p);
            let missing: Vec<_> =
                (0..all.len()).filter(|k| inside(&all[*k]) && !found.contains(&(*k as u32))).collect();
            assert_eq!(missing, [0; 0], "{p}");
            assert!(found.len() < 250, "{} decals are looked at", found.len());
        }
    }
    #[test]
    fn of_too_many_decals_the_newest_stay() {
        let t = table(&vec![stain(Vec3::ONE, 0.2); 300]);
        let found = at(&t, Vec3::ONE);
        assert_eq!((found.len(), found[0]), (MOST, 45));
        assert_eq!(at(&table(&[]), Vec3::ONE), [0; 0]);
    }
    #[test]
    fn the_shader_divides_space_alike() {
        let t = text("decals_grid.slang").unwrap();
        assert_eq!(number(&t, "CELLS_BEGIN") as usize, HEAD);
        assert_eq!(number(&t, "CELL_LEVELS") as usize, SIZES.len());
        assert_eq!(number(&t, "SMALLEST_CELL") as f32, SIZES[0]);
        assert!(SIZES.windows(2).all(|s| s[1] == s[0] * number(&t, "CELL_STEP") as f32));
    }
}
