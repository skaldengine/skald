use glam::{IVec2, Vec2, Vec3, Vec3Swizzles};
use skald_land::Yard;

const UNDER: f32 = 12.0;
const OVER: f32 = 0.5;

struct Sheet {
    lo: Vec2,
    size: IVec2,
    span: Vec<[f32; 2]>,
}
impl Sheet {
    fn put(&mut self, t: &[Vec3; 3]) {
        let p = t.map(|c| c.xz() - self.lo);
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        let (low, high) = (t[0].y.min(t[1].y).min(t[2].y), t[0].y.max(t[1].y).max(t[2].y));
        let n = (t[1] - t[0]).cross(t[2] - t[0]);
        let flat = n.y.abs() > 1e-3 * n.length();
        let a = lo.floor().as_ivec2().max(IVec2::ZERO);
        let b = hi.floor().as_ivec2().min(self.size - 1);
        for z in a.y..=b.y {
            for x in a.x..=b.x {
                let c = IVec2::new(x, z).as_vec2() + 0.5;
                if !meets(&p, c) {
                    continue;
                }
                let d = c - p[0];
                let y = t[0].y - (n.x * d.x + n.z * d.y) / n.y;
                let [from, to] = if flat { [y.clamp(low, high); 2] } else { [low, high] };
                let s = &mut self.span[(z * self.size.x + x) as usize];
                *s = [s[0].min(from), s[1].max(to)];
            }
        }
    }
}
fn meets(p: &[Vec2; 3], c: Vec2) -> bool {
    (0..3).all(|k| {
        let n = (p[(k + 1) % 3] - p[k]).perp();
        let r = 0.5 * (n.x.abs() + n.y.abs());
        let d = p.map(|q| (q - c).dot(n));
        d[0].min(d[1]).min(d[2]) <= r && d[0].max(d[1]).max(d[2]) >= -r
    })
}

pub(super) fn footprint(tris: &[[Vec3; 3]], ground: impl Fn(Vec2) -> f32) -> Vec<Yard> {
    let (lo, hi) = tris.iter().flatten().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(p.xz()), h.max(p.xz())));
    if tris.is_empty() {
        return vec![];
    }
    let size = (hi - lo).ceil().as_ivec2().max(IVec2::ONE);
    let mut s = Sheet { lo, size, span: vec![[f32::MAX, f32::MIN]; (size.x * size.y) as usize] };
    tris.iter().for_each(|t| s.put(t));
    let stands = |x: i32, z: i32| {
        let [low, high] = s.span[(z * size.x + x) as usize];
        low <= high && {
            let y = ground(lo + IVec2::new(x, z).as_vec2() + 0.5);
            low < y + UNDER && high > y + OVER
        }
    };
    let mut all: Vec<[i32; 4]> = vec![];
    for z in 0..size.y {
        let mut from = None;
        for x in 0..=size.x {
            match (from, x < size.x && stands(x, z)) {
                (None, true) => from = Some(x),
                (Some(a), false) => {
                    match all.iter_mut().rev().take_while(|r| r[3] >= z - 1).find(|r| r[3] == z && r[..2] == [a, x]) {
                        Some(r) => r[3] = z + 1,
                        None => all.push([a, x, z, z + 1]),
                    }
                    from = None;
                }
                _ => {}
            }
        }
    }
    let yard = |[a, b, c, d]: [i32; 4]| {
        let (from, to) = (IVec2::new(a, c).as_vec2(), IVec2::new(b, d).as_vec2());
        Yard { mid: lo + (from + to) * 0.5, right: Vec2::X, half: (to - from) * 0.5 }
    };
    all.into_iter().map(yard).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn slab(lo: Vec3, hi: Vec3) -> [[Vec3; 3]; 2] {
        let (b, c) = (Vec3::new(hi.x, lo.y, lo.z), Vec3::new(lo.x, hi.y, hi.z));
        [[lo, b, hi], [lo, hi, c]]
    }
    fn over(all: &[Yard], x: f32, z: f32) -> bool {
        all.iter().any(|y| y.away(Vec2::new(x, z)) == 0.0)
    }
    #[test]
    fn a_long_hall_is_one_yard_and_a_ring_keeps_its_middle() {
        let hall = footprint(&slab(Vec3::new(0.0, 6.0, 0.0), Vec3::new(120.0, 6.0, 90.0)), |_| 0.0);
        let whole = Yard { mid: Vec2::new(60.0, 45.0), right: Vec2::X, half: Vec2::new(60.0, 45.0) };
        assert_eq!(hall, [whole]);
        let side = |a: [f32; 2], b: [f32; 2]| slab(Vec3::new(a[0], 2.0, a[1]), Vec3::new(b[0], 2.0, b[1]));
        let ring = [
            side([0.0, 0.0], [100.0, 5.0]),
            side([0.0, 95.0], [100.0, 100.0]),
            side([0.0, 0.0], [5.0, 100.0]),
            side([95.0, 0.0], [100.0, 100.0]),
        ];
        let ring = footprint(&ring.concat(), |_| 0.0);
        assert!(over(&ring, 50.0, 2.0) && over(&ring, 97.0, 50.0) && over(&ring, 2.0, 50.0));
        assert!(!over(&ring, 50.0, 50.0) && !over(&ring, 10.0, 90.0) && ring.len() < 8, "{ring:?}");
    }
    #[test]
    fn a_high_bridge_and_a_tunnel_leave_the_wood_alone() {
        let deck = slab(Vec3::ZERO, Vec3::new(200.0, 0.0, 8.0));
        let valley = |p: Vec2| -30.0 * (1.0 - ((p.x - 100.0).abs() / 100.0));
        let bridge = footprint(&deck, |p| valley(p) - 1.0);
        assert!(over(&bridge, 10.0, 4.0) && over(&bridge, 190.0, 4.0) && !over(&bridge, 100.0, 4.0));
        assert!(footprint(&deck, |_| 20.0).is_empty(), "below the ground");
        let wall = [[Vec3::ZERO, Vec3::new(90.0, 0.0, 90.0), Vec3::new(90.0, 4.0, 90.0)]];
        let wall = footprint(&wall, |_| 0.0);
        assert!(over(&wall, 45.0, 45.0) && !over(&wall, 60.0, 30.0), "a wall is as thin as it is");
    }
}
