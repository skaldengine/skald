mod beside;
mod check;
mod damp;
pub mod desc;
mod grid;
pub mod lap;
pub mod line;
pub mod mesh;
pub mod pit;
pub mod road;
mod shape;
pub mod speed;
mod spline;
pub mod walls;

pub use damp::Damp;
pub use desc::TrackDesc;
pub use lap::{Lap, Mark};
pub use line::Line;
pub use pit::{Pit, PitDesc};
pub use road::{Place, Road, Station};
pub use shape::Lane;
pub use speed::{Pace, Skill, pace};

use glam::{Quat, Vec2, Vec3};

impl Road {
    pub fn slot(&self, k: u32) -> (f32, f32) {
        let g = &self.desc.grid;
        let lanes = g.lanes.max(1);
        let (row, lane) = (k / lanes, k % lanes);
        let back = 4.0 + row as f32 * g.gap + lane as f32 * g.gap / lanes as f32;
        let s = self.start - back;
        let half = self.at(self.wrap(s)).half;
        let t = (lane as f32 + 0.5) / lanes as f32 * 2.0 - 1.0;
        (s, t * half * 0.55)
    }
    pub fn pose(&self, s: f32, t: f32) -> (Vec3, Quat) {
        let c = self.at(self.wrap(s));
        let g = c.t * c.slope - c.right() * c.bank;
        let up = Vec3::new(-g.x, 1.0, -g.y).normalize();
        let fwd = Vec3::new(c.t.x, c.slope, c.t.y).normalize();
        let right = fwd.cross(up).normalize();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(right, right.cross(fwd), -fwd)).normalize();
        (self.point(self.wrap(s), t), rot)
    }
    fn point_on(&self, c: &Station, s: f32, t: f32, k: &road::Kerb) -> Vec3 {
        let e = (t.abs() - c.half).max(0.0);
        let p = Vec2::new(c.p.x, c.p.z) + c.right() * t;
        let y = c.p.y - t * c.bank - 0.0105 * e + k.height((e / k.desc.width).min(1.0), s) * k.rise(self, s);
        Vec3::new(p.x, y, p.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CarDesc, Ground, Surfaces};
    pub(crate) const RING: &str = r#"
columns = "x z y width bank"
points = """
0 0 0
0 -200 2
30 -260 3 11 3
120 -280 6
200 -220 9
190 -100 6 12 -2
140 -40 2
160 60 0
90 110 -1
20 80 0
"""
[[kerb]]
from = "auto"
[[patch]]
from = 230
to = 330
side = "left"
width = 10
gap = 3
[[wall]]
from = 0
to = 200
side = "left"
gap = 6
"#;
    fn ring() -> (Road, Surfaces) {
        let all = Surfaces::default();
        (Road::new(&TrackDesc::parse(RING).unwrap(), &all, &|_, _| 0.0).unwrap(), all)
    }
    #[test]
    fn every_point_finds_its_place() {
        let (r, _) = ring();
        assert!(r.len > 800.0 && r.corners().len() >= 3, "{} m, {:?}", r.len, r.corners());
        for k in 0..400 {
            let (s, t) = (k as f32 * r.len / 400.0, ((k * 7) % 11) as f32 - 5.0);
            let p = r.point(s, t);
            let q = r.place(p).unwrap();
            assert!(r.gap(q.s, s).abs() < 0.02 && (q.t - t).abs() < 0.02, "{s} {t} -> {q:?}");
            let p = r.point(s, t * 3.6);
            let q = r.place(p).unwrap();
            let c = r.at(q.s);
            let skew = Vec2::new(p.x - c.p.x, p.z - c.p.z).dot(c.t);
            assert!(skew.abs() < 0.02 && q.t.abs() < t.abs() * 3.6 + 0.02, "{s} {} -> {q:?}, {skew}", t * 3.6);
        }
    }
    #[test]
    fn the_height_of_a_road_is_that_of_the_nearest_place() {
        let (r, _) = ring();
        for k in 0..1000 {
            let s = k as f32 * r.len / 1000.0;
            let p = r.point(s, ((k * 7) % 11) as f32 - 5.0);
            let y = r.height(p.x, p.z).unwrap();
            assert!((y - p.y).abs() < 0.01, "{s}: {y} instead of {}", p.y);
        }
        assert_eq!(r.height(100.0, -100.0), None);
    }
    #[test]
    fn the_land_beside_the_road_has_no_steps() {
        let (r, _) = ring();
        for k in 0..300 {
            for side in [-1.0, 1.0] {
                let s = k as f32 * r.len / 300.0;
                let (c, mut old) = (r.at(s), None::<f32>);
                for i in 0..200 {
                    let q = Vec2::new(c.p.x, c.p.z) + c.right() * side * (c.half + i as f32 * 0.25);
                    let y = r.carve(q.x, q.y, 0.0);
                    let step = old.map_or(0.0, |o| (y - o).abs());
                    assert!(step < 0.4, "{step} m at {s}, {} m beside the road", i as f32 * 0.25 * side);
                    old = Some(y);
                }
            }
        }
    }
    #[test]
    fn wheels_roll_smoothly() {
        let (r, _) = ring();
        let y = |s: f32| {
            let p = r.point(s, 1.0) + Vec3::Y;
            1.0 - r.cast(p, Vec3::NEG_Y, 3.0).unwrap().dist + p.y - 1.0
        };
        for k in 0..2000 {
            let s = k as f32 * r.len / 2000.0;
            let bend = (y(s + 1.0) - 2.0 * y(s) + y(s - 1.0)).abs();
            assert!(bend < 0.012, "a kink of {bend} m at {s}");
        }
    }
    #[test]
    fn the_line_is_faster_than_the_middle() {
        let (r, _) = ring();
        let (d, t) = CarDesc::preset("gt").unwrap();
        let skill = Skill::of(&d, &t, 0.0);
        let l = line::best(&r, 1.2);
        for (i, t) in l.t.iter().enumerate() {
            let c = r.at(i as f32 * l.step);
            assert!(t.abs() < c.half - 1.2 + 0.85, "{i}: {t}");
        }
        let fast = pace(&l, &skill, 1.0, &|_| 1.0);
        let mid = pace(&line::best(&r, 50.0), &skill, 1.0, &|_| 1.0);
        assert!(fast.lap < 0.98 * mid.lap, "line {} s, middle {} s", fast.lap, mid.lap);
        assert!(fast.lap > 20.0 && fast.lap < 50.0, "{}", fast.lap);
    }
    #[test]
    fn terrain_meets_the_verge() {
        let (r, _) = ring();
        for k in 0..100 {
            let s = k as f32 * r.len / 100.0;
            let c = r.at(s);
            let edge = r.point(s, c.half + c.out[1]);
            let past = r.point(s, c.half + c.out[1] + 0.05);
            let y = r.carve(past.x, past.z, -5.0);
            assert!((y - edge.y).abs() < 0.12, "{s}: {y} {}", edge.y);
            let mid = r.point(s, 0.0);
            assert!(r.carve(mid.x, mid.z, 5.0) < mid.y - 0.2);
        }
    }
    #[test]
    fn laps_and_sectors() {
        let (r, _) = ring();
        let (mut lap, mut marks) = (Lap::default(), vec![]);
        let v = 50.0;
        for k in 0..(2.5 * r.len / v * 60.0) as usize {
            let s = r.wrap(r.start - 10.0 + k as f32 * v / 60.0);
            lap.step(&r, Some(Place { s, t: 0.0 }), v, 1.0 / 60.0, &mut |m| marks.push(m));
        }
        let laps: Vec<_> =
            marks.iter().filter_map(|m| if let Mark::Lap(t, b) = m { Some((*t, *b)) } else { None }).collect();
        assert_eq!(laps.len(), 2, "{marks:?}");
        assert!((laps[0].0 - r.len / v).abs() < 0.004, "{laps:?} {}", r.len / v);
        assert_eq!(marks.len(), 2 * 3 + 2 + 1);
    }
    #[test]
    fn a_track_can_name_a_material_for_everything_it_builds() {
        let wall = |k: &str| format!("[[wall]]\nfrom = 0\nto = 90\nside = \"right\"\nkind = \"{k}\"\n");
        let walls: String = ["concrete", "tyres", "fence"].map(wall).concat();
        let own: String = desc::SLOTS.iter().map(|s| format!("{s} = \"mine\"\n")).collect();
        let d = TrackDesc::parse(&format!("{RING}{walls}[materials]\n{own}")).unwrap();
        let r = Road::new(&d, &Surfaces::default(), &|_, _| 0.0).unwrap();
        let built = mesh::build(&r, &line::best(&r, 1.2), &|_, _| 0.0);
        let mut built: Vec<&str> = built.iter().map(|p| p.slot.as_str()).filter(|s| !s.contains(':')).collect();
        let mut named = desc::SLOTS.to_vec();
        (built.sort(), named.sort());
        assert_eq!(built, named);
    }
    #[test]
    fn a_mesh_without_surprises() {
        let (r, all) = ring();
        let l = line::best(&r, 1.2);
        let m = mesh::build(&r, &l, &|_, _| 0.0);
        let slots: Vec<&str> = m.iter().map(|p| p.slot.as_str()).collect();
        let gravel = format!("surface:{}", all.find("gravel").unwrap());
        for s in ["road", "line", "kerb_a", "kerb_b", "verge", "rail", &gravel] {
            assert!(slots.contains(&s), "{s} is missing in {slots:?}");
        }
        for p in &m {
            assert!(p.pos.iter().all(|p| p.is_finite()) && p.index.iter().all(|i| (*i as usize) < p.pos.len()));
            if p.slot == "road" || p.slot == "verge" {
                let down = p.index.chunks(3).filter(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| p.pos[t[k] as usize]);
                    (b - a).cross(c - a).y < -1e-4
                });
                assert_eq!(down.count(), 0, "{}", p.slot);
            }
        }
    }
}
