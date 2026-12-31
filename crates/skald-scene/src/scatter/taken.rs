use super::{
    ScatterDesc, asked,
    cells::{Cells, padded},
    to_piece,
};
use glam::Vec2;

pub(super) struct Taken {
    circles: Vec<(Vec2, f32)>,
    pieces: Vec<(Vec2, Vec2)>,
    width: f32,
    pub near: [Cells; 2],
}
impl Taken {
    pub fn new(d: &ScatterDesc) -> Self {
        let circles = d.avoid.iter().map(|c| (Vec2::new(c[0], c[1]), c[2])).filter(|c| c.1 > 0.0);
        let circles: Vec<_> = circles.collect();
        let lines = d.paths.iter().chain([&d.path]).filter(|_| d.path_width > 0.0);
        let pieces: Vec<_> = lines.flat_map(|l| l.windows(2)).map(|w| (w[0], w[1])).collect();
        let round: Vec<_> = circles.iter().map(|(c, r)| padded(*c, *c, *r)).collect();
        let long: Vec<_> = pieces.iter().map(|(a, b)| padded(a.min(*b), a.max(*b), d.path_width)).collect();
        Self { circles, pieces, width: d.path_width, near: [Cells::new(&round), Cells::new(&long)] }
    }
    pub fn holds(&self, p: Vec2) -> bool {
        let circle = |k: usize| {
            asked();
            p.distance(self.circles[k].0) < self.circles[k].1
        };
        let piece = |k: usize| {
            asked();
            to_piece(self.pieces[k].0, self.pieces[k].1, p) < self.width
        };
        self.width > f32::MAX || self.near[0].at(p).any(circle) || self.near[1].at(p).any(piece)
    }
}
