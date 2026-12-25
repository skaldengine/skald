use crate::{desc::ShapeDesc, stand::Near};
use glam::{IVec3, Vec3};

pub const BOX: i32 = 8;
const N: usize = BOX as usize;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hull {
    pub lo: Vec3,
    pub hi: Vec3,
    pub kind: u16,
}
pub fn hulls(near: &Near, at: IVec3) -> Vec<Hull> {
    let lo = at * BOX;
    let stock = &near.stand.maker.stock;
    const M: i32 = BOX + 2;
    let cells: Vec<_> = (0..M * M * M).map(|i| near.get(lo + IVec3::new(i % M, i / (M * M), i / M % M) - 1)).collect();
    let get = |p: IVec3| cells[((p.x + 1) + (p.z + 1) * M + (p.y + 1) * M * M) as usize];
    let full = |p: IVec3| {
        let k = stock.kind(get(p));
        k.solid && k.shape != ShapeDesc::Slab
    };
    let bare = |p: IVec3| crate::cell::SIDES.iter().any(|s| !full(p + *s));
    let mut open = [[[None; N]; N]; N];
    let mut out = vec![];
    for y in 0..BOX {
        for z in 0..BOX {
            for x in 0..BOX {
                let p = IVec3::new(x, y, z);
                let k = stock.kind(get(p));
                if !k.solid || !bare(p) {
                    continue;
                }
                if k.shape == ShapeDesc::Slab {
                    let a = (lo + p).as_vec3();
                    out.push(Hull { lo: a, hi: a + Vec3::new(1.0, 0.5, 1.0), kind: get(p).kind() });
                } else {
                    open[y as usize][z as usize][x as usize] = Some((k.desc.sound.as_str(), get(p).kind()));
                }
            }
        }
    }
    for y in 0..N {
        for z in 0..N {
            for x in 0..N {
                let Some((sound, kind)) = open[y][z][x] else { continue };
                let same = |c: &Option<(&str, u16)>| c.is_some_and(|c| c.0 == sound);
                let w = open[y][z][x..].iter().take_while(|c| same(c)).count();
                let d = open[y][z..].iter().take_while(|r| r[x..x + w].iter().all(same)).count();
                let layer =
                    |l: &[[Option<(&str, u16)>; N]; N]| l[z..z + d].iter().all(|r| r[x..x + w].iter().all(same));
                let h = open[y..].iter().take_while(|l| layer(l)).count();
                for l in &mut open[y..y + h] {
                    l[z..z + d].iter_mut().for_each(|r| r[x..x + w].fill(None));
                }
                let a = (lo + IVec3::new(x as i32, y as i32, z as i32)).as_vec3();
                out.push(Hull { lo: a, hi: a + Vec3::new(w as f32, h as f32, d as f32), kind });
            }
        }
    }
    out
}
