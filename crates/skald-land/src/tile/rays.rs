use super::{Key, Patch, QUADS, SIDE, SKIRT, rim};
use glam::Vec2;

const HALF: usize = QUADS / 2 + 1;

pub(super) struct Ground<'a> {
    pub fine: &'a Patch,
    pub wide: Option<&'a Patch>,
    pub far: Option<&'a Patch>,
}
fn low(fine: &Patch, wide: &Patch, i: i32, j: i32) -> f32 {
    let over = |i, j| (wide.mid(i, j) - fine.at(i, j)).max(0.0);
    let sunk = (0..9).map(|k| over(i + k % 3 - 1, j + k / 3 - 1)).fold(0.0, f32::max);
    wide.at(i / 2, j / 2) - sunk
}
pub(super) fn outer(key: Key) -> [bool; 4] {
    let (x, z) = (key.x.rem_euclid(2) == 1, key.z.rem_euclid(2) == 1);
    [!z, x, z, !x]
}
pub(super) fn rims_only(key: Key, lo: Vec2, edge: f32, step: f32) -> impl Fn(Vec2) -> bool {
    let [_, x, z, _] = outer(key);
    let out = lo + Vec2::new(x as u8 as f32, z as u8 as f32) * edge;
    move |p| (p - out).abs().min_element() < step * 1.5
}
impl Ground<'_> {
    fn top(&self) -> Vec<f32> {
        let even: Vec<f32> = (0..HALF * HALF)
            .map(|k| ((k % HALF * 2) as i32, (k / HALF * 2) as i32))
            .map(|(i, j)| self.wide.map_or_else(|| self.fine.at(i, j), |w| low(self.fine, w, i, j)))
            .collect();
        let at = |i: usize, j: usize| even[j * HALF + i];
        let mid = |i: usize, j: usize| (at(i / 2, j / 2) + at(i.div_ceil(2), j.div_ceil(2))) * 0.5;
        (0..SIDE * SIDE).map(|k| mid(k % SIDE, k / SIDE)).collect()
    }
    fn beyond(&self, side: usize) -> Option<impl Fn(usize) -> f32> {
        let (wide, far) = (self.wide?, self.far?);
        let at = |q: usize| {
            let r = rim(side, q * 4);
            low(wide, far, (r % SIDE / 2) as i32, (r / SIDE / 2) as i32)
        };
        let all: Vec<f32> = (0..=QUADS / 4).map(at).collect();
        Some(move |k: usize| {
            let (a, b) = (all[k / 4], all[k.div_ceil(4)]);
            a + (b - a) * (k % 4) as f32 * 0.25
        })
    }
    pub fn heights(&self, key: Key, skirt: f32) -> Vec<f32> {
        let mut all = self.top();
        all.reserve_exact(SKIRT);
        for (side, open) in outer(key).into_iter().enumerate() {
            let other = open.then(|| self.beyond(side)).flatten();
            for k in 0..SIDE {
                let y = all[rim(side, k)] - skirt;
                all.push(other.as_ref().map_or(y, |o| y.min(o(k))));
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Land, land::tests::valley, tile::Tile};
    const NEAR: f32 = 2e-3;
    fn some(l: &Land) -> Vec<Tile> {
        let at = |level: u8, k: i32| Key { level, x: k * 3 - 4, z: 5 - k * 2 };
        (0..4).flat_map(|level| (0..4).map(move |k| at(level, k))).map(|k| l.tile(k, false)).collect()
    }
    #[test]
    fn rays_never_hit_ground_above_the_picture() {
        let l = valley();
        for t in some(&l) {
            assert_eq!(t.rays.len(), SIDE * SIDE + SKIRT);
            for (c, y) in t.v.iter().zip(&t.rays) {
                assert!(*y <= c.y.min(c.coarse) + NEAR, "{:?}: {y} above {} and {}", t.key, c.y, c.coarse);
            }
            let lost = t.v.iter().zip(&t.rays).map(|(c, y)| c.y - y).fold(0.0, f32::max);
            assert!(lost <= t.skirt(l.desc.cell) * 2.0, "{:?}: {lost} below, error {}", t.key, t.error);
        }
    }
    #[test]
    fn equal_neighbours_leave_no_gap_for_rays() {
        let l = valley();
        for a in some(&l) {
            let b = l.tile(Key { x: a.key.x + 1, ..a.key }, false);
            for j in 0..SIDE {
                let (p, q) = (a.rays[j * SIDE + QUADS], b.rays[j * SIDE]);
                assert!((p - q).abs() < NEAR, "{:?} at {j}: {p} and {q}", a.key);
            }
        }
    }
    #[test]
    fn a_coarser_neighbour_leaves_no_gap_for_rays() {
        let l = valley();
        for a in some(&l) {
            let (up, half) = (a.key.parent(), |v: i32| v.rem_euclid(2) as usize * QUADS / 2);
            for side in (0..4).filter(|s| outer(a.key)[*s]) {
                let (x, z) = [(0, -1), (1, 0), (0, 1), (-1, 0)][side];
                let b = l.tile(Key { x: up.x + x, z: up.z + z, ..up }, false);
                for k in (0..SIDE).step_by(2) {
                    let r = rim(side, k);
                    let (i, j) = (half(a.key.x) + r % SIDE / 2, half(a.key.z) + r / SIDE / 2);
                    let (i, j) = [(i, QUADS), (0, j), (i, 0), (QUADS, j)][side];
                    let (top, hem) = (a.rays[r], a.rays[SIDE * SIDE + side * SIDE + k]);
                    let other = b.rays[j * SIDE + i];
                    let along = if side % 2 == 0 { i } else { j };
                    let along = if side < 2 { QUADS - along } else { along };
                    let its = b.rays[SIDE * SIDE + (side + 2) % 4 * SIDE + along];
                    assert!(hem <= other + NEAR, "{:?} side {side} at {k}: {hem} above {other}", a.key);
                    assert!(its <= top + NEAR, "{:?} side {side} at {k}: {its} above {top}", b.key);
                }
            }
        }
    }
}
