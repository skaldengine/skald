use crate::{
    desc::{SplineDesc, SplineKind},
    land::SPREAD,
    noise::smooth,
    way::Way,
};
use glam::Vec2;

#[derive(Clone, Debug)]
pub struct Line {
    pub name: String,
    pub kind: SplineKind,
    pub way: Way,
    pub widest: f32,
    pub desc: SplineDesc,
    pub river: Option<River>,
    pub flow: Vec<Vec2>,
    pub bridges: Vec<[f32; 2]>,
    pub folds: bool,
    pub yields: Vec<usize>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct River {
    pub depth: f32,
    pub valley: f32,
    pub layer: usize,
}
const EVERY: f32 = 2.0;

impl Line {
    pub fn new(name: &str, kind: SplineKind, way: Way, desc: SplineDesc) -> Self {
        let widest = way.widest();
        let (name, flow, bridges, yields) = (name.into(), vec![], vec![], vec![]);
        Self { name, kind, way, widest, desc, river: None, flow, bridges, folds: false, yields }
    }
    pub fn river(name: &str, way: Way, river: River) -> Self {
        let flow = flow(&way);
        Self { river: Some(river), flow, ..Self::new(name, SplineKind::River, way, SplineDesc::default()) }
    }
    fn flow_at(&self, s: f32) -> Vec2 {
        let Some(last) = self.flow.len().checked_sub(1) else { return Vec2::ZERO };
        let t = (s / EVERY).clamp(0.0, last as f32);
        let i = t as usize;
        self.flow[i].lerp(self.flow[(i + 1).min(last)], t - i as f32)
    }
    pub fn outer(&self, s: f32, side: f32, half: f32) -> f32 {
        -(side / half.max(0.1)).clamp(-1.0, 1.0) * self.flow_at(s).x
    }
    pub fn wild(&self, s: f32) -> f32 {
        self.flow_at(s).y
    }
    pub fn is(&self, name: &str) -> bool {
        self.name == name || self.kind.word() == name
    }
    pub fn bare(&self) -> bool {
        let d = &self.desc;
        self.river.is_none()
            && self.kind == SplineKind::Line
            && d.shape() <= 0.0
            && d.paint.is_empty()
            && d.surface.is_empty()
            && d.profile.is_empty()
            && d.place.is_empty()
    }
    pub fn reach(&self) -> f32 {
        match self.river {
            Some(_) => self.widest * 0.5 + 6.0,
            None if self.desc.shape() > 0.0 => self.widest * 0.5 + self.desc.shoulder() + self.desc.blend * SPREAD,
            None => 0.0,
        }
    }
}
fn flow(way: &Way) -> Vec<Vec2> {
    let count = (way.length() / EVERY).ceil() as usize;
    let one = |i: usize| {
        let s = i as f32 * EVERY;
        let width = way.at(s).width.max(0.5);
        let bend = (0..6).map(|k| way.at(s - width * k as f32 * 0.35).curve).sum::<f32>() / 6.0;
        let (a, b) = (way.wrap(s - 4.0), way.wrap(s + 4.0));
        let fall = (way.at(a).pos.y - way.at(b).pos.y) / (b - a).max(0.5);
        Vec2::new((bend * width * 2.5).clamp(-1.0, 1.0), smooth(0.045, 0.14, fall))
    };
    (0..=count).map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_river_knows_its_banks() {
        let arc = (0..=30).map(|k| {
            let a = k as f32 * 0.05;
            [20.0 - 20.0 * a.cos(), 10.0, -20.0 * a.sin(), 8.0]
        });
        let down = (1..=20).map(|k| [18.6 + k as f32 * 2.0, 10.0 - k as f32 * 0.5, -20.0, 8.0]);
        let way = Way::from_line(&arc.chain(down).collect::<Vec<_>>());
        let l = Line::river("brook", way, River { depth: 1.0, valley: 10.0, layer: 0 });
        assert!(l.outer(20.0, -4.0, 4.0) > 0.6, "left is outside: {}", l.outer(20.0, -4.0, 4.0));
        assert!(l.outer(20.0, 4.0, 4.0) < -0.6 && l.outer(20.0, 0.0, 4.0).abs() < 0.01);
        assert!(l.wild(15.0) < 0.05 && l.wild(50.0) > 0.95, "{} {}", l.wild(15.0), l.wild(50.0));
    }
}
