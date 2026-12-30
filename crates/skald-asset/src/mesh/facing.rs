use super::{
    MAX_V, Vertex,
    hierarchy::{Meshlet, Surface},
    unpack_normal,
};
use glam::Vec3;
use std::{collections::HashMap, sync::OnceLock};

const TURNED: f32 = 0.5;
const BETTER: f32 = 0.3;

pub(super) struct Facing<'a> {
    idx: &'a [u32],
    s: &'a Surface<'a>,
    same: OnceLock<HashMap<u32, Vec<u32>>>,
}
impl<'a> Facing<'a> {
    pub fn new(idx: &'a [u32], s: &'a Surface<'a>) -> Self {
        Self { idx, s, same: OnceLock::new() }
    }
    fn all(&self) -> HashMap<u32, Vec<u32>> {
        let mut own = self.idx.to_vec();
        own.sort_unstable();
        own.dedup();
        let mut all: HashMap<u32, Vec<u32>> = HashMap::new();
        own.into_iter().for_each(|i| all.entry(self.s.pos_id[i as usize]).or_default().push(i));
        all
    }
    pub fn drawn(&self, m: &Meshlet, now: &[u32], verts: &mut Vec<Vertex>) -> Vec<Meshlet> {
        let from: Vec<u32> = m.idx().collect();
        let mut to = from.clone();
        self.turn_back(&mut to);
        if from == to {
            return vec![m.moved(now)];
        }
        let mut made: HashMap<(u32, u32), u32> = HashMap::new();
        let corner = |(i, j): (&u32, &u32)| {
            let (at, turned) = (now[*i as usize], self.s.verts[*j as usize]);
            let pos = verts[at as usize].pos;
            if i == j {
                return at;
            } else if pos == turned.pos {
                return *j;
            }
            *made.entry((at, *j)).or_insert_with(|| {
                let own = verts[at as usize].color;
                let color = if own == self.s.verts[*i as usize].color { turned.color } else { own };
                verts.push(Vertex { pos, color, ..turned });
                verts.len() as u32 - 1
            })
        };
        packed(&from.iter().zip(&to).map(corner).collect::<Vec<_>>())
    }
    fn turn_back(&self, idx: &mut [u32]) {
        let at = |i: u32| Vec3::from(self.s.verts[i as usize].pos);
        let along = |i: u32, n: Vec3| unpack_normal(self.s.verts[i as usize].normal).dot(n);
        for t in idx.chunks_exact_mut(3) {
            let n = (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).normalize_or_zero();
            for i in t.iter_mut().filter(|i| n != Vec3::ZERO && along(**i, n) < TURNED) {
                let same = self.same.get_or_init(|| self.all());
                let here = same.get(&self.s.pos_id[*i as usize]).into_iter().flatten().copied();
                let best = here.max_by(|a, b| along(*a, n).total_cmp(&along(*b, n)));
                *i = best.filter(|b| along(*b, n) > along(*i, n) + BETTER).unwrap_or(*i);
            }
        }
    }
}

pub(super) fn packed(idx: &[u32]) -> Vec<Meshlet> {
    let mut verts: Vec<u32> = vec![];
    let mut tris = vec![];
    for i in idx {
        let k = verts.iter().position(|v| v == i).unwrap_or(verts.len());
        if k == verts.len() {
            verts.push(*i);
        }
        tris.push(k as u8);
    }
    if verts.len() <= MAX_V {
        return vec![Meshlet { verts, tris }];
    }
    let (a, b) = idx.split_at(idx.len() / 6 * 3);
    packed(a).into_iter().chain(packed(b)).collect()
}
