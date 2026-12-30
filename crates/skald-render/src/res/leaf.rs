use super::{GpuMesh, Resources, flags::CUTOUT};
use skald_asset::{Format, Texture};
use std::{
    collections::HashMap,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

const WIDE: u32 = 128;
const SOLID: u8 = 128;
const MOST: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Leaf {
    pub color: [f32; 3],
    pub hides: [f32; 2],
    pub sss: f32,
    pub ao: f32,
    pub vary: f32,
}
type Asked = (u64, u32, bool);
pub(super) type Seen = Mutex<HashMap<(u64, usize), (Asked, [f32; 4])>>;

pub(super) struct Dots {
    size: [usize; 2],
    blocks: Vec<u8>,
    stamp: u64,
}
impl Dots {
    pub fn of(t: &Texture) -> Option<Self> {
        static STAMPS: AtomicU64 = AtomicU64::new(1);
        let [w, h, _] = t.size;
        let small = |k: &usize| (w >> k).max(h >> k) <= WIDE;
        let k = (0..t.offsets.len()).find(small).or(t.offsets.len().checked_sub(1))?;
        let size = [w, h].map(|v| (v >> k).max(1) as usize);
        let from = *t.offsets.get(k)? as usize;
        let bytes = size[0].div_ceil(4) * size[1].div_ceil(4) * 16;
        let blocks = t.data.get(from..from + bytes).filter(|_| t.format == Format::Bc7Srgb)?.to_vec();
        Some(Self { size, blocks, stamp: STAMPS.fetch_add(1, Ordering::Relaxed) })
    }
    fn dot(&self, uv: [f32; 2]) -> [u8; 4] {
        let [x, y] = [0, 1].map(|k| ((uv[k] - uv[k].floor()) * self.size[k] as f32) as usize);
        let (x, y) = (x.min(self.size[0] - 1), y.min(self.size[1] - 1));
        let from = (y / 4 * self.size[0].div_ceil(4) + x / 4) * 16;
        let mut all = [0; 64];
        bcdec_rs::bc7(&self.blocks[from..from + 16], &mut all, 16);
        let at = (y % 4 * 4 + x % 4) * 4;
        [0, 1, 2, 3].map(|k| all[at + k])
    }
    fn mean(&self, spots: &[[u16; 2]], tile: f32, cut: bool) -> [f32; 4] {
        let (mut sum, mut n) = ([0.0; 3], 0.0);
        for s in spots {
            let c = self.dot(s.map(|v| v as f32 / 65535.0 * tile));
            if !cut || c[3] >= SOLID {
                sum.iter_mut().zip(c).for_each(|(s, c)| *s += linear(c));
                n += 1.0;
            }
        }
        let [r, g, b] = sum.map(|s| s / f32::max(n, 1.0));
        [r, g, b, n / spots.len().max(1) as f32]
    }
}
fn linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

impl Resources {
    pub(crate) fn leaf_looks<'a>(&'a self, mesh: &'a GpuMesh) -> impl Iterator<Item = Leaf> + 'a {
        (0..mesh.info.cover.len()).filter_map(move |k| self.leaf(mesh, k))
    }
    fn leaf(&self, mesh: &GpuMesh, k: usize) -> Option<Leaf> {
        let id = *self.material_ids.get(mesh.material_names.get(k)?)? as usize;
        let (m, d, c) = (self.materials.get(id)?, &self.descs.get(id)?.1, &mesh.info.cover[k]);
        let cut = m.flags & CUTOUT != 0;
        let dots = self.dots.get(&d.a.set).filter(|_| d.a.uv && !c.spots.is_empty());
        let [r, g, b, solid] = match dots {
            Some(s) => {
                let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
                if seen.len() > MOST {
                    seen.clear();
                }
                let asked = (s.stamp, m.a.tile.to_bits(), cut);
                let new = || (asked, s.mean(&c.spots, m.a.tile, cut));
                let kept = seen.entry((mesh.key, k)).or_insert_with(new);
                if kept.0 != asked {
                    *kept = new();
                }
                let c = kept.1;
                [c[0] * m.a.tint[0], c[1] * m.a.tint[1], c[2] * m.a.tint[2], c[3]]
            }
            None => {
                let solid = self.sets.get(&d.a.set).filter(|_| cut).map_or(1.0, |s| s.solid);
                [m.mean[0], m.mean[1], m.mean[2], solid]
            }
        };
        Some(Leaf {
            color: [r, g, b].map(|v| v * (0.82 + 0.36 * c.tone)),
            hides: c.hides.map(|v| v * solid),
            sss: m.sss,
            ao: c.ao,
            vary: m.vary,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn block([r, g, b, a]: [u8; 4]) -> [u8; 16] {
        let ends = [r, g, b, a].iter().rev().fold(0u128, |all, c| {
            let c = (*c >> 1) as u128;
            all << 14 | c << 7 | c
        });
        (1u128 << 6 | ends << 7 | 3u128 << 63).to_le_bytes()
    }
    fn picture(leaf: [u8; 4], rest: [u8; 4]) -> Texture {
        let cell = |i: usize| block(if i % 4 == 1 && i / 4 < 2 { leaf } else { rest });
        skald_asset::volume([16, 16, 1], Format::Bc7Srgb, (0..16).flat_map(cell).collect())
    }
    fn near(a: [f32; 4], b: [f32; 4]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01)
    }
    const GREEN: [u8; 4] = [81, 101, 49, 255];

    #[test]
    fn a_green_blade_on_a_brown_picture_is_green_from_afar() {
        let at = |x: f32, y: f32| [(x * 65535.0) as u16, (y * 65535.0) as u16];
        let green = [0, 1, 2].map(|k| linear(GREEN[k]));
        let want = [green[0], green[1], green[2], 1.0];
        let blade: Vec<_> = (0..64).map(|k| at(0.26 + (k % 8) as f32 * 0.03, 0.02 + (k / 8) as f32 * 0.06)).collect();
        let brown = Dots::of(&picture(GREEN, [120, 80, 40, 255])).unwrap();
        assert!(near(brown.mean(&blade, 1.0, false), want), "{:?}", brown.mean(&blade, 1.0, false));
        let empty = Dots::of(&picture(GREEN, [0; 4])).unwrap();
        let card: Vec<_> = (0..64).map(|k| at((k % 8) as f32 / 8.0 + 0.01, (k / 8) as f32 / 8.0 + 0.01)).collect();
        let seen = empty.mean(&card, 1.0, true);
        assert!(near(seen, [green[0], green[1], green[2], 0.125]), "{seen:?}");
        assert!(brown.mean(&card, 1.0, false)[0] > green[0] * 1.5, "the whole picture is brown");
        assert_eq!(empty.mean(&[at(0.9, 0.9)], 1.0, true), [0.0; 4]);
        assert!(near(brown.mean(&[at(0.15, 0.1)], 2.0, false), want), "a picture that repeats");
    }
    #[test]
    fn the_dots_are_the_small_picture_of_a_large_one() {
        let mut t = picture(GREEN, GREEN);
        t.size = [512, 256, 1];
        let bytes = |k: u32| (512u64 >> k) * (256 >> k);
        t.offsets = vec![0, bytes(0), bytes(0) + bytes(1)];
        t.data = vec![0; (bytes(0) + bytes(1) + bytes(2)) as usize];
        let s = Dots::of(&t).unwrap();
        assert_eq!((s.size, s.blocks.len()), ([128, 64], 128 * 64));
        t.format = Format::Bc5;
        assert!(Dots::of(&t).is_none());
    }
}
