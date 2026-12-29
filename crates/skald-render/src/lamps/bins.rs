use super::{LightGpu, Shape};
use glam::{IVec3, Vec3, Vec4};

const GRID: i32 = 16;
const CELLS: usize = (GRID * GRID * GRID) as usize;
const OPEN: f32 = 0.87;
const MOST: usize = 1 << 18;

fn wide(l: &LightGpu) -> f32 {
    match l.kind {
        k if k == Shape::Tube as u32 => l.size[0],
        k if k > Shape::Spot as u32 => l.size[0].hypot(l.size[1]),
        _ => 0.0,
    }
}
pub fn reaches(pos: Vec3, far: f32, level: [f32; 4]) -> bool {
    let lv = Vec4::from(level);
    let (size, half) = (1.0 / lv.w, GRID as f32 * 0.5);
    let mid = lv.truncate() + half * size;
    (pos - mid).abs().max_element() < far + (half + OPEN) * size
}
pub fn bins(table: &[LightGpu], level: [f32; 4]) -> Vec<u32> {
    let lv = Vec4::from(level);
    let (low, size) = (lv.truncate(), 1.0 / lv.w);
    let mut found: Vec<(u32, u32)> = vec![];
    for (slot, l) in (0u32..).zip(table).filter(|l| l.1.color.iter().any(|c| *c > 0.0)) {
        let (pos, far) = (Vec3::from(l.pos), (l.range + wide(l) + OPEN * size) * 1.0001 + 0.01);
        let cell = |p: Vec3| ((p - low) * lv.w).clamp(Vec3::splat(-1.0), Vec3::splat(GRID as f32)).floor().as_ivec3();
        let (a, b) = (cell(pos - far).max(IVec3::ZERO), cell(pos + far).min(IVec3::splat(GRID - 1)));
        for z in a.z..=b.z {
            for y in a.y..=b.y {
                for x in a.x..=b.x {
                    let mid = low + (IVec3::new(x, y, z).as_vec3() + 0.5) * size;
                    if mid.distance_squared(pos) < far * far {
                        found.push((((z * GRID + y) * GRID + x) as u32, slot));
                    }
                }
            }
        }
        if found.len() > MOST {
            let all = [CELLS as u32 * 2, table.len() as u32];
            return all.repeat(CELLS).into_iter().chain(0..table.len() as u32).collect();
        }
    }
    let mut out = vec![0; CELLS * 2 + found.len()];
    found.iter().for_each(|f| out[f.0 as usize * 2 + 1] += 1);
    let mut at = CELLS as u32 * 2;
    for c in out[..CELLS * 2].chunks_exact_mut(2) {
        (c[0], at) = (at, at + c[1]);
        c[1] = 0;
    }
    for (cell, slot) in found {
        let c = cell as usize * 2;
        let to = out[c] + out[c + 1];
        (out[to as usize], out[c + 1]) = (slot, out[c + 1] + 1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lamps::Lamp;
    const LEVEL: [f32; 4] = [-1024.0, -1024.0, -1024.0, 1.0 / 128.0];

    fn town(n: u32, wide: f32) -> Vec<LightGpu> {
        let shapes = [Shape::Point, Shape::Spot, Shape::Rect, Shape::Tube, Shape::Disc];
        let part = |k: u32, f: f32| (k as f32 * f).fract() - 0.5;
        let one = |k: u32| Lamp {
            shape: shapes[k as usize % 5],
            pos: Vec3::new(part(k, 0.618_034) * wide, part(k, 0.414_214) * 200.0, part(k, 0.754_878) * wide),
            range: 4.0 + (k % 23) as f32 * 3.0,
            size: [1.0 + (k % 4) as f32 * 6.0, 2.0],
            color: Vec3::splat(if k % 9 == 0 { 0.0 } else { 1.0 }),
            ..Default::default()
        };
        (0..n).map(|k| LightGpu::new(&one(k), None)).collect()
    }
    fn cell(all: &[u32], c: usize) -> &[u32] {
        let (from, n) = (all[c * 2] as usize, all[c * 2 + 1] as usize);
        &all[from..from + n]
    }
    #[test]
    fn every_cell_holds_the_lamps_that_reach_it_in_their_order() {
        let table = town(4000, 2600.0);
        let all = bins(&table, LEVEL);
        let mut looks = 0;
        for c in 0..CELLS {
            let own = cell(&all, c);
            looks += own.len();
            assert!(own.is_sorted_by(|a, b| a < b), "{own:?}");
            let k = c as i32;
            let mid = (IVec3::new(k % GRID, k / GRID % GRID, k / (GRID * GRID)).as_vec3() + 0.5) * 128.0 - 1024.0;
            for (slot, l) in (0u32..).zip(&table) {
                let far = Vec3::from(l.pos).distance(mid) - 128.0 * 0.87 - wide(l);
                let shines = l.color[0] > 0.0 && far < l.range;
                assert!(!shines || own.contains(&slot), "lamp {slot} is missing in cell {c}");
            }
        }
        assert!(looks < 4000 * 8 && looks * 500 < CELLS * table.len(), "{looks} looks");
    }
    #[test]
    fn lamps_that_reach_everywhere_do_not_fill_the_memory() {
        let mut table = town(500, 100.0);
        table.iter_mut().for_each(|l| l.range = 1e5);
        let all = bins(&table, LEVEL);
        assert_eq!(all.len(), CELLS * 2 + 500);
        assert!((0..CELLS).all(|c| cell(&all, c).len() == 500));
        assert_eq!(bins(&[], LEVEL).len(), CELLS * 2);
    }
    #[test]
    fn only_lamps_no_cell_can_see_are_left_out() {
        let table = town(4000, 6000.0);
        let all = bins(&table, LEVEL);
        let used: std::collections::HashSet<u32> = all[CELLS * 2..].iter().copied().collect();
        let kept = |l: &LightGpu| reaches(l.pos.into(), l.range + wide(l), LEVEL);
        assert!((0u32..).zip(&table).all(|(k, l)| kept(l) || !used.contains(&k)));
        let n = table.iter().filter(|l| kept(l)).count();
        assert!((300..1200).contains(&n), "{n} of 4000 lamps are kept");
    }
}
