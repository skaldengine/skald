use super::sheet::{Piece, bounds, trimmed};
use glam::{Mat3, Vec2, Vec3};

const LOOSE: f32 = 0.2;
const NEAR: f32 = 0.1;
const EDGES: [Vec2; 4] = [Vec2::NEG_ONE, Vec2::new(-1.0, 1.0), Vec2::ONE, Vec2::new(1.0, -1.0)];

pub(super) struct Print {
    pub uv: [Vec2; 4],
    pub off: f32,
}

pub(super) fn print(pieces: &[Piece], size: Vec2) -> Option<Print> {
    let used = |p: &[Piece]| p.iter().map(|p| p.print().abs()).sum::<f32>();
    if used(pieces) < 1e-7 * 0.5 {
        return None;
    }
    if let Some(p) = fitted(pieces, size) {
        return Some(p);
    }
    let (right, left): (Vec<Piece>, Vec<Piece>) = pieces.iter().partition(|p| p.print() >= 0.0);
    let main = if used(&right) >= used(&left) { right } else { left };
    let largest = main.iter().max_by(|a, b| a.print().abs().total_cmp(&b.print().abs()))?;
    let part = || spread(&main, 0.5).or_else(|| fitted(&[*largest], size)).or_else(|| spread(&main, 0.0));
    fitted(&main, size).or_else(part)
}

fn own_box(pieces: &[Piece]) -> Option<(Vec<Piece>, Vec2)> {
    let (lo, hi) = bounds(pieces.iter().flat_map(|p| p.at));
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let put = |p: &Piece| Piece { at: p.at.map(|a| (a - mid) / half), uv: p.uv };
    (half.min_element() > 1e-5).then(|| (pieces.iter().map(put).collect(), half))
}
fn pairs(pieces: &[Piece]) -> impl Iterator<Item = (Vec2, Vec2)> {
    pieces.iter().flat_map(|p| p.at.into_iter().zip(p.uv))
}

struct Map {
    u: Vec3,
    v: Vec3,
}
impl Map {
    fn of(pieces: &[Piece]) -> Option<Self> {
        let (mut m, mut u, mut v) = (Mat3::ZERO, Vec3::ZERO, Vec3::ZERO);
        let part = 1.0 / (pieces.len() * 3) as f32;
        for (at, uv) in pairs(pieces) {
            let k = Vec3::new(1.0, at.x, at.y);
            m += Mat3::from_cols(k * k.x, k * k.y, k * k.z) * part;
            (u, v) = (u + k * uv.x * part, v + k * uv.y * part);
        }
        let back = (m.determinant().abs() > 1e-5).then(|| m.inverse())?;
        Some(Self { u: back * u, v: back * v })
    }
    fn at(&self, p: Vec2) -> Vec2 {
        let k = Vec3::new(1.0, p.x, p.y);
        Vec2::new(self.u.dot(k), self.v.dot(k))
    }
}

fn fitted(pieces: &[Piece], size: Vec2) -> Option<Print> {
    let (pieces, part) = own_box(pieces)?;
    let map = Map::of(&pieces)?;
    let (lo, hi) = bounds(pieces.iter().flat_map(|p| p.uv));
    let across = lo.distance(hi).max(1e-6);
    let off = pairs(&pieces).map(|(at, uv)| map.at(at).distance(uv) / across).fold(0.0, f32::max);
    let nearest = |edge: &Vec2| {
        let all = pairs(&pieces).map(|(at, uv)| ((at - *edge).length() * 0.5, uv));
        all.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 <= NEAR).map(|n| n.1)
    };
    let found: Vec<Vec2> = EDGES.iter().filter_map(nearest).collect();
    let uv = <[Vec2; 4]>::try_from(found).unwrap_or_else(|_| {
        let (mid, half) = trimmed(&pieces, size * part);
        EDGES.map(|e| map.at(mid + e * half).clamp(lo, hi))
    });
    let shown = (uv[2] - uv[0]).perp_dot(uv[3] - uv[1]).abs() * 0.5;
    let used: f32 = pieces.iter().map(|p| p.print().abs()).sum();
    (off <= LOOSE && shown > used * 0.3).then_some(Print { uv, off })
}

fn spread(pieces: &[Piece], fill: f32) -> Option<Print> {
    let (pieces, _) = own_box(pieces)?;
    let (lo, hi) = bounds(pieces.iter().flat_map(|p| p.uv));
    let used: f32 = pieces.iter().map(|p| p.print().abs()).sum();
    if used < (hi - lo).element_product() * fill {
        return None;
    }
    let c = [lo, Vec2::new(lo.x, hi.y), hi, Vec2::new(hi.x, lo.y)];
    let ways = (0..8).map(|w| [0, 1, 2, 3].map(|k| c[(w + if w < 4 { k } else { 4 - k }) % 4]));
    let far = |uv: &[Vec2; 4]| {
        let one = |(at, seen): (Vec2, Vec2)| {
            let shown: Vec2 = uv.iter().zip(EDGES).map(|(c, e)| *c * ((e * at + 1.0) * 0.5).element_product()).sum();
            shown.distance_squared(seen)
        };
        pairs(&pieces).map(one).sum::<f32>()
    };
    let (sum, uv) = ways.map(|uv| (far(&uv), uv)).min_by(|a, b| a.0.total_cmp(&b.0))?;
    let off = (sum / (pieces.len() * 3) as f32).sqrt() / lo.distance(hi).max(1e-6);
    Some(Print { uv, off })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_slim_leaf_shows_the_part_of_its_picture_that_its_card_covers() {
        let ends = [Vec2::NEG_X, Vec2::NEG_Y, Vec2::X, Vec2::Y];
        let piece = |t: [usize; 3]| Piece { at: t.map(|k| ends[k]), uv: t.map(|k| ends[k] * 0.5 + 0.5) };
        let leaf = [piece([0, 1, 2]), piece([0, 2, 3])];
        let size = Vec2::new(0.5, 0.05);
        let half = trimmed(&leaf, size).1;
        assert!(half.x > 0.95 && half.y < 0.55, "{half}");
        let uv = print(&leaf, size).unwrap().uv;
        assert!((uv[2] - uv[0]).distance(half) < 1e-4, "{uv:?} {half}");
    }
}
