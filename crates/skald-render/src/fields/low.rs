use super::{
    Fields, Looks, Soil, Sort, Tall,
    store::{FieldGpu, KindGpu},
};
use crate::{View, frame::Eye, res::Resources};
use anyhow::Result;
use glam::Vec3;
use skald_gpu::Cmd;

const LOW: f32 = 2.5;
const MOST: usize = 1 << 14;
const SWAY: f32 = 0.25;

#[derive(Clone, Default)]
pub struct Low {
    pub fields: u64,
    pub blocks: u64,
    pub count: u32,
    pub rows: u64,
    pub tall: Vec<Tall>,
}

fn is_low(res: &Resources, k: &KindGpu) -> bool {
    res.meshes.get(k.mesh as usize).is_none_or(|m| m.max.y - m.min.y <= LOW)
}
fn end(looks: &Looks, near: f32) -> f32 {
    match looks.wind && near > 0.0 {
        true if looks.far > 0.0 => looks.far.min(near),
        true => near,
        false => looks.far,
    }
}
fn seen(eye: &Eye, [x, y, z, r]: [f32; 4], far: f32) -> Option<f32> {
    let (mid, r) = (Vec3::new(x, y, z), r + SWAY);
    let away = eye.pos.distance(mid) - r;
    (r > 0.0 && (far <= 0.0 || away <= far) && eye.sees(mid, r)).then_some(away)
}

impl Fields {
    pub fn low(
        &mut self,
        cmd: &Cmd,
        res: &Resources,
        v: &View,
        eye: &Eye,
        (near, sheet): (f32, &dyn Fn(u32) -> u32),
    ) -> Result<Low> {
        self.update(cmd, v);
        let (mut all, mut blocks): (Vec<FieldGpu>, Vec<(f32, [u32; 2])>) = (vec![], vec![]);
        let mut tall = vec![];
        self.makes.follow(res, &v.fields);
        let makes: Vec<_> = self.makes.all.iter().map(|m| (m.kinds(sheet), m.reach())).collect();
        let made: Vec<_> = makes.iter().map(|(k, reach)| (cmd.data(k), *reach)).collect();
        for (f, make) in self.makes.each(v) {
            let kinds = &makes[make as usize].0;
            let Some(at) = self.bed(f) else { continue };
            if kinds.iter().all(|k| k.mesh == u32::MAX) {
                continue;
            }
            let nr = all.len() as u32;
            f.tall(nr, kinds, &mut tall);
            let far = end(&f.looks, if kinds.iter().all(|k| is_low(res, k)) { near } else { 0.0 });
            let g = FieldGpu::of(f, at, made[make as usize], v);
            all.push(FieldGpu { far, fewer: if far == f.looks.far { g.fewer } else { 0.0 }, ..g });
            let here = f.blocks.iter().enumerate();
            blocks.extend(here.filter_map(|(k, b)| Some((seen(eye, *b, far)?, [nr, k as u32]))));
        }
        if let Some(g) = &v.growth
            && let Some(f) = g.field(cmd, res, v, sheet)?
        {
            let nr = all.len() as u32;
            all.push(f);
            let trees = g.tall(res, sheet);
            g.soil().tall(nr, &trees, &mut tall);
            g.soil().seen(&g.sorts, g.limit, eye, |away, slot| blocks.push((away, [nr, slot])));
        }
        if blocks.len() > MOST {
            blocks.select_nth_unstable_by(MOST, |a, b| a.0.total_cmp(&b.0));
            blocks.truncate(MOST);
        }
        let blocks: Vec<[u32; 2]> = blocks.into_iter().map(|b| b.1).collect();
        Ok(Low {
            fields: if all.is_empty() { 0 } else { cmd.data(&all) },
            blocks: if blocks.is_empty() { 0 } else { cmd.data(&blocks) },
            count: blocks.len() as u32,
            rows: 0,
            tall,
        })
    }
}
impl Soil {
    fn seen(&self, sorts: &[Sort], limit: [f32; 3], eye: &Eye, mut out: impl FnMut(f32, u32)) {
        for b in self.beds().values() {
            let reach = |k: &u16| {
                let s = &sorts[*k as usize];
                s.far * limit[!s.grass as usize]
            };
            let far = b.kinds.iter().map(reach).fold(0.0, f32::max);
            if far <= 0.0 || seen(eye, b.mid.extend(b.radius).into(), far).is_none() {
                continue;
            }
            for (ball, slot) in b.balls.iter().zip(b.slots()) {
                if let Some(away) = seen(eye, *ball, far).filter(|_| self.is_there(*slot)) {
                    out(away, *slot);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::{BLOCK, Seed};
    use glam::{Mat4, Quat, Vec2};

    fn eye() -> Eye {
        let ahead = [0.0, 0.0, -1.0, 0.0];
        Eye {
            pos: Vec3::ZERO,
            view: Mat4::IDENTITY,
            vp: Mat4::IDENTITY,
            vp_clean: Mat4::IDENTITY,
            jitter: Vec2::ZERO,
            frustum: [ahead; 5],
            lod_px: 500.0,
            lod: 1.0,
            res: Vec2::ONE,
            focal: 500.0,
        }
    }
    #[test]
    fn only_blocks_in_front_and_near_enough_are_looked_at() {
        let at = |z: f32, far: f32| seen(&eye(), [0.0, 0.0, z, 1.0], far);
        assert_eq!(at(-10.0, 0.0), Some(8.75));
        assert!(at(-10.0, 9.0).is_some() && at(-10.0, 8.0).is_none(), "too far away");
        assert!(at(1.0, 0.0).is_some() && at(2.0, 0.0).is_none(), "behind the camera");
        assert!(seen(&eye(), [0.0, 0.0, 0.0, -1e9], 0.0).is_none(), "an empty block");
    }
    #[test]
    fn grass_ends_early_and_stones_do_not() {
        let at = |wind: bool, far: f32, near: f32| end(&Looks { wind, far, ..Default::default() }, near);
        assert_eq!((at(true, 0.0, 6.0), at(true, 30.0, 6.0), at(true, 4.0, 6.0)), (6.0, 6.0, 4.0));
        assert_eq!((at(true, 0.0, 0.0), at(true, 30.0, 0.0)), (0.0, 30.0), "no limit");
        assert_eq!((at(false, 0.0, 6.0), at(false, 30.0, 6.0)), (0.0, 30.0));
    }
    #[test]
    fn a_block_on_its_way_to_the_card_waits() {
        let sort = Sort {
            model: String::new(),
            far: 40.0,
            detail: 1.0,
            wind: true,
            rt: false,
            rt_detail: 1.0,
            grass: true,
            reach: 0.0,
        };
        let seeds = (0..BLOCK * 2).map(|i| Seed::new(Vec3::NEG_Z * i as f32 * 0.1, Quat::IDENTITY, 1.0, 0, 0.5));
        let mut s = Soil::new(std::slice::from_ref(&sort));
        s.resize([Some(1.0)].into_iter());
        s.put(1, seeds.collect(), false, false);
        let count = |s: &Soil, limit: f32| {
            let mut n = 0;
            s.seen(std::slice::from_ref(&sort), [limit, 1.0, 1.0], &eye(), |_, _| n += 1);
            n
        };
        assert_eq!(count(&s, 1.0), 0);
        s.arrived();
        assert_eq!((count(&s, 1.0), count(&s, 0.1), count(&s, 0.0)), (2, 1, 0));
    }
}
