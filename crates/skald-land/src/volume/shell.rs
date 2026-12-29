use super::{
    RIM, Shell, Volume,
    bricks::{Bricks, SIDE, Space},
    mouth::{INNER, OUTER},
    nets,
    room::Room,
};
use crate::{
    land::{Land, Use},
    noise::smooth,
};
use glam::{IVec2, IVec3, Vec2, Vec3, Vec3Swizzles};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

struct Ground<'a> {
    land: &'a Land,
    space: &'a Space,
    known: HashMap<IVec2, f32>,
}
impl<'a> Ground<'a> {
    fn new(land: &'a Land, space: &'a Space, bricks: &Bricks) -> Self {
        let columns: HashSet<(usize, IVec2)> = bricks.all.iter().map(|(l, lo)| (*l, lo.xz())).collect();
        let mut spots = HashSet::new();
        for (l, lo) in columns {
            for k in 0..SIDE * SIDE {
                let p = lo + IVec2::new((k % SIDE) as i32, (k / SIDE) as i32) * (1i32 << l);
                spots.extend([p, p + IVec2::X, p - IVec2::X, p + IVec2::Y, p - IVec2::Y]);
            }
        }
        let mut new = Self { land, space, known: HashMap::new() };
        let spots: Vec<IVec2> = spots.into_iter().collect();
        new.known = spots.into_par_iter().map(|p| (p, new.height(p))).collect();
        new
    }
    fn height(&self, p: IVec2) -> f32 {
        let far = || self.land.height(self.space.at(IVec3::new(p.x, 0, p.y)).xz(), self.space.step, Use::Walk);
        self.known.get(&p).copied().unwrap_or_else(far)
    }
    fn slant(&self, p: IVec2) -> f32 {
        let along = |d: IVec2| self.height(p + d) - self.height(p - d);
        let s = Vec2::new(along(IVec2::X), along(IVec2::Y)) / (2.0 * self.space.step);
        1.0 / (1.0 + s.length_squared()).sqrt()
    }
    fn slant_at(&self, p: Vec2) -> f32 {
        self.slant(((p - self.space.origin.xz()) / self.space.step).round().as_ivec2())
    }
}
impl Land {
    pub fn shells(&self) -> Vec<Shell> {
        let mut out = vec![Shell::default(); self.volumes.len()];
        for (i, v) in self.volumes.iter().enumerate() {
            match v.with.first() {
                Some(first) if *first == i => {
                    let all = self.together(&Room::new(&self.volumes, v));
                    v.with.iter().zip(all).for_each(|(i, s)| out[*i] = s);
                }
                Some(_) => {}
                None => out[i] = self.together(&Room(vec![v])).remove(0),
            }
        }
        out
    }
    fn together(&self, room: &Room) -> Vec<Shell> {
        let space = self.space(room);
        let bricks = space.bricks();
        let ground = Ground::new(self, &space, &bricks);
        let fill = |lo: IVec3, step: i32| {
            let mut v = vec![0.0; SIDE.pow(3)];
            for k in 0..SIDE * SIDE {
                let (i, j) = (k % SIDE, k / SIDE);
                let p = lo.xz() + IVec2::new(i as i32, j as i32) * step;
                let (h, slant) = (ground.height(p), ground.slant(p));
                for y in 0..SIDE {
                    let p = space.at(IVec3::new(p.x, lo.y + y as i32 * step, p.y));
                    v[(j * SIDE + y) * SIDE + i] = room.solid(p, (h - p.y) * slant);
                }
            }
            v
        };
        let (mut all, sizes) = nets::shell(&space, &bricks, fill);
        let one = room.0[0];
        let keep: Vec<bool> = all
            .points
            .par_iter()
            .zip(&sizes)
            .map(|(p, cell)| {
                let far = room.nearest(*p).1;
                let h = self.height(p.xz(), space.step, Use::Walk);
                if one.hollow() {
                    let ground = far > 0.05 && (h - p.y).abs() * ground.slant_at(p.xz()) < cell * 0.6;
                    return if ground { room.away(p.xz()) < OUTER } else { far < RIM };
                }
                p.y - h > -0.35 && far < one.desc.soft + 0.3
            })
            .collect();
        all = all.part(|t| t.iter().any(|i| keep[*i as usize]));
        if one.hollow() {
            for (p, n) in all.points.iter_mut().zip(&all.normals) {
                let edge = smooth(INNER - 0.5, OUTER - 0.4, room.away(p.xz()));
                if room.nearest(*p).1 > 0.05 {
                    *p -= *n * 0.12 * edge;
                }
            }
        } else {
            self.melt(one, &mut all.points);
        }
        if room.0.len() == 1 {
            return vec![all];
        }
        let middle = |t: &[u32; 3]| t.iter().map(|i| all.points[*i as usize]).sum::<Vec3>() / 3.0;
        let owner: HashMap<[u32; 3], usize> = all.tris.iter().map(|t| (*t, room.nearest(middle(t)).0)).collect();
        (0..room.0.len()).map(|k| all.part(|t| owner[t] == k)).collect()
    }
    fn space(&self, room: &Room) -> Space {
        let least = room.0.iter().map(|v| v.cell()).fold(f32::MAX, f32::min);
        let level = |v: &Volume| (v.cell() / least * 1.001).log2() as usize;
        let levels = room.0.iter().map(|v| level(v)).max().unwrap_or(0) + 1;
        let mut space = Space::new(room.0[0].lo, least, levels);
        for v in &room.0 {
            let (l, d) = (level(v), &v.desc);
            let cell = 2.0 * least * (1i32 << l) as f32;
            let more = d.rough * v.points[0][3] * 0.7 + d.soft + RIM + cell;
            let step = more.max(1.0) * 0.5;
            for (p, r) in v.spine(step) {
                let reach = r + more + step * 0.5;
                let reach = Vec3::new(reach, reach * d.tall.max(1.0), reach);
                space.want(l, p - reach, p + reach);
            }
            let side = cell + v.mouth.step();
            let around: Vec<Vec2> = v.mouth.around().collect();
            let boxes: Vec<(Vec3, Vec3)> = around
                .into_par_iter()
                .map(|p| {
                    let spots = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
                    let h = spots.map(|d| self.height(p + d * side, least, Use::Walk));
                    let (lo, hi) = h.iter().fold((f32::MAX, f32::MIN), |(a, b), h| (a.min(*h), b.max(*h)));
                    (
                        Vec3::new(p.x - side, lo - cell - d.soft, p.y - side),
                        Vec3::new(p.x + side, hi + cell, p.y + side),
                    )
                })
                .collect();
            boxes.into_iter().for_each(|(lo, hi)| space.want(l, lo, hi));
        }
        space
    }
    fn melt(&self, v: &Volume, points: &mut [Vec3]) {
        for p in points {
            let h = self.height(p.xz(), self.desc.cell, Use::Draw);
            let far = v.tube(*p);
            if (p.y - h).abs() < 0.3 && far > 0.0 {
                let edge = smooth(0.0, v.desc.soft.max(0.2), far);
                p.y = p.y + (h - 0.03 - p.y) * edge - 0.04 * edge;
            }
        }
    }
}
