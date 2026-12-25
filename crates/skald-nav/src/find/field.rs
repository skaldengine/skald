use super::{Filter, Leg, Path, Scratch, Via, search::Order};
use crate::mesh::{Mesh, NONE, Ref, Spot};
use glam::Vec3;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Field {
    pub from: Spot,
    steps: BTreeMap<Ref, (f32, Vec3, Ref, Via)>,
    pub version: u32,
    pub grown: u32,
}
impl Mesh {
    pub fn field(&self, s: &mut Scratch, from: Spot, f: &Filter, far: f32) -> Field {
        let mut steps = BTreeMap::new();
        if self.get(from.poly).is_some() {
            self.search(s, from, f, &Order { goal: None, far, most: 20_000, narrow: false });
            steps.extend(s.reached().map(|n| (n.poly, (n.cost, n.at, n.from, n.via))));
        }
        Field { from, steps, version: self.version, grown: self.grown }
    }
}
impl Field {
    pub fn distance(&self, s: Spot) -> Option<f32> {
        let (c, at, ..) = self.steps.get(&s.poly)?;
        Some(c + at.distance(s.at))
    }
    pub fn polys(&self) -> impl Iterator<Item = Ref> {
        self.steps.keys().copied()
    }
    pub fn door(&self, s: Spot, m: &Mesh) -> Vec3 {
        let p = self.path(s);
        m.corners(&p, 0, s.at, 1, false).first().map_or(self.from.at, |c| c.at)
    }
    pub fn path(&self, s: Spot) -> Path {
        let mut legs = vec![Leg { poly: s.poly, via: Via::Start }];
        let mut r = s.poly;
        while let Some((_, _, back, via)) = self.steps.get(&r).filter(|e| e.2 != NONE) {
            let via = match *via {
                Via::Walk(a, b) => Via::Walk(b, a),
                Via::Jump(j) => Via::Jump(crate::Jump { from: j.to, to: j.from, ..j }),
                v => v,
            };
            legs.push(Leg { poly: *back, via });
            r = *back;
        }
        let whole = r == self.from.poly;
        Path { legs, end: self.from.at, whole, cost: self.distance(s).unwrap_or(f32::MAX) }
    }
}
