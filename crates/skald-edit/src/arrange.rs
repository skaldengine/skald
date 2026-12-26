use glam::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub lo: Vec3,
    pub hi: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Low,
    Mid,
    High,
}
impl Bounds {
    pub fn of(pts: impl IntoIterator<Item = Vec3>) -> Option<Self> {
        let mut b = Self { lo: Vec3::INFINITY, hi: Vec3::NEG_INFINITY };
        for p in pts {
            (b.lo, b.hi) = (b.lo.min(p), b.hi.max(p));
        }
        (b.lo.x <= b.hi.x).then_some(b)
    }
    pub fn mid(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
    pub fn size(&self) -> Vec3 {
        self.hi - self.lo
    }
    fn at(&self, axis: usize, edge: Edge) -> f32 {
        match edge {
            Edge::Low => self.lo[axis],
            Edge::Mid => self.mid()[axis],
            Edge::High => self.hi[axis],
        }
    }
}

pub fn line_up(all: &[Bounds], axis: usize, edge: Edge, stays: usize) -> Vec<Vec3> {
    let to = all.get(stays).map_or(0.0, |b| b.at(axis, edge));
    all.iter().map(|b| unit(axis) * (to - b.at(axis, edge))).collect()
}
pub fn spread(all: &[Bounds], axis: usize) -> Vec<Vec3> {
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|a, b| all[*a].mid()[axis].total_cmp(&all[*b].mid()[axis]));
    let mut out = vec![Vec3::ZERO; all.len()];
    let (Some(a), Some(z)) = (order.first(), order.last()) else { return out };
    let full: f32 = all.iter().map(|b| b.size()[axis]).sum();
    let gap = (all[*z].hi[axis] - all[*a].lo[axis] - full) / (all.len().max(2) - 1) as f32;
    let mut at = all[*a].lo[axis];
    for k in order {
        out[k] = unit(axis) * (at - all[k].lo[axis]);
        at += all[k].size()[axis] + gap;
    }
    out
}
pub fn follow(all: &[Bounds], axis: usize, gap: f32) -> Vec<Vec3> {
    let mut at = all.first().map_or(0.0, |b| b.lo[axis]);
    let next = all.iter().map(|b| {
        let by = at - b.lo[axis];
        at += b.size()[axis] + gap;
        unit(axis) * by
    });
    next.collect()
}
pub fn stack(all: &[Bounds]) -> Vec<Vec3> {
    let [x, z] = [0, 2].map(|axis| line_up(all, axis, Edge::Mid, 0));
    follow(all, 1, 0.0).into_iter().zip(x).zip(z).map(|((y, x), z)| x + y + z).collect()
}
fn unit(axis: usize) -> Vec3 {
    Vec3::AXES[axis]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(x: f32, w: f32) -> Bounds {
        Bounds { lo: Vec3::new(x, 0.0, 0.0), hi: Vec3::new(x + w, w, 1.0) }
    }
    #[test]
    fn the_chosen_one_stays() {
        let all = [b(0.0, 1.0), b(5.0, 3.0)];
        assert_eq!(line_up(&all, 0, Edge::High, 1), [Vec3::X * 7.0, Vec3::ZERO]);
        assert_eq!(line_up(&all, 0, Edge::Low, 0), [Vec3::ZERO, Vec3::X * -5.0]);
    }
    #[test]
    fn gaps_are_equal_and_the_ends_stay() {
        let all = [b(9.0, 1.0), b(0.0, 2.0), b(2.5, 3.0)];
        let m = spread(&all, 0);
        assert_eq!((m[0], m[1]), (Vec3::ZERO, Vec3::ZERO));
        assert!((all[2].lo.x + m[2].x - 4.0).abs() < 1e-5);
    }
    #[test]
    fn one_follows_the_other_in_the_order_they_are_named() {
        let all = [b(4.0, 1.0), b(0.0, 2.0), b(9.0, 3.0)];
        assert_eq!(follow(&all, 0, 0.5), [0.0, 5.5, -1.0].map(|x| Vec3::X * x));
    }
    #[test]
    fn a_stack_has_no_holes() {
        let all = [b(0.0, 2.0), b(8.0, 1.0), b(4.0, 1.0)];
        let m = stack(&all);
        assert_eq!((all[1].lo.y + m[1].y, all[2].lo.y + m[2].y), (2.0, 3.0));
        assert_eq!(all[1].mid().x + m[1].x, all[0].mid().x);
    }
}
