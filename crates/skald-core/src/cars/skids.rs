use glam::{Vec2, Vec3};
use skald_drive::track::Road;
use skald_render::{Rubber, Skid};
use std::{
    collections::BTreeMap,
    mem::take,
    sync::{Arc, RwLock},
};

const LEAST: f32 = 0.02;
const REST: f32 = 0.5;

type Wheel = (u32, u8);

#[derive(Default)]
pub(super) struct Skids {
    last: BTreeMap<Wheel, Print>,
    now: BTreeMap<Wheel, Print>,
}
#[derive(Clone, Copy)]
struct Print {
    at: Vec3,
    speed: f32,
    skid: Option<Skid>,
}
pub(super) struct Touch {
    pub at: Vec3,
    pub dark: f32,
    pub width: f32,
    pub speed: f32,
    pub dt: f32,
}

impl Skids {
    pub fn touch(&mut self, wheel: Wheel, t: Touch, road: &Road, map: &mut Option<Arc<RwLock<Rubber>>>) {
        let dark = if t.dark > LEAST { t.dark } else { 0.0 };
        let reach = |p: &Print| (p.speed.max(t.speed) + 10.0) * t.dt * 1.25 + 0.1;
        let last = self.last.get(&wheel).filter(|p| p.at.distance(t.at) < reach(p));
        let old = last.and_then(|p| p.skid).filter(|_| dark > 0.0 || t.speed > REST);
        let on = |p: Vec3| road.place(p).map(|q| Vec2::new(q.s, q.t));
        let skid = Some(t.at).filter(|_| dark > 0.0 || old.is_some()).and_then(on).map(|to| {
            let near = |s: &Skid| last.is_some_and(|p| road.gap(s.at.x, to.x).abs() < reach(p) * 4.0);
            let from = old.or_else(|| Some(Skid::new(on(last?.at)?, 0.0))).filter(near);
            let Some(from) = from else { return Skid::new(to, dark) };
            let new = || Arc::new(RwLock::new(Rubber::new(road.len, widest(road) + 1.2)));
            map.get_or_insert_with(new).write().unwrap().lay(from, to, t.width, dark)
        });
        let skid = skid.filter(|s| dark > 0.0 || s.dark > LEAST);
        self.now.insert(wheel, Print { at: t.at, speed: t.speed, skid });
    }
    pub fn turn(&mut self) {
        self.last = take(&mut self.now);
    }
    pub fn forget(&mut self, car: u32) {
        self.last.retain(|k, _| k.0 != car);
        self.now.retain(|k, _| k.0 != car);
    }
}
fn widest(road: &Road) -> f32 {
    road.list.iter().map(|s| s.half).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_drive::{Surfaces, track::TrackDesc};

    const SPEED: f32 = 30.0;

    struct Run {
        road: Road,
        skids: Skids,
        map: Option<Arc<RwLock<Rubber>>>,
        rate: f32,
    }
    impl Run {
        fn new(rate: f32) -> Self {
            let text = "points = \"\"\"\n0 0\n0 -300\n200 -300\n200 0\n\"\"\"";
            let road = Road::new(&TrackDesc::parse(text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap();
            Self { road, skids: Skids::default(), map: None, rate }
        }
        fn step(&mut self, s: f32, dark: f32) {
            let at = self.road.pose(self.road.wrap(s), 0.5).0;
            let touch = Touch { at, dark, width: 0.26, speed: SPEED, dt: 1.0 / self.rate };
            self.skids.touch((7, 2), touch, &self.road, &mut self.map);
            self.skids.turn();
        }
        fn slide(&mut self, from: f32, to: f32, dark: f32) {
            let n = ((to - from) * self.rate / SPEED).round() as u32;
            (0..=n).for_each(|k| self.step(from + (to - from) * k as f32 / n as f32, dark));
        }
        fn read(&self, from: f32, to: f32) -> Vec<u8> {
            let Some(m) = &self.map else { return vec![0] };
            let m = m.read().unwrap();
            let n = ((to - from) / 0.05) as u32;
            (0..n).map(|k| m.read(self.road.wrap(from + k as f32 * 0.05), 0.5)).collect()
        }
    }

    #[test]
    fn a_wheel_draws_one_strip_also_over_the_start_and_equal_at_every_frame_rate() {
        let maps = [30.0, 60.0, 144.0].map(|rate| {
            let mut r = Run::new(rate);
            let len = r.road.len;
            r.slide(len - 12.0, len + 12.0, 0.9);
            r.read(len - 11.0, len + 11.0)
        });
        for m in &maps {
            assert!(m.iter().all(|v| *v > 60), "{m:?}");
            let off = m.iter().zip(&maps[1]).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>();
            assert!(off < 6 * m.len() as u32, "{off} over {}", m.len());
        }
    }
    #[test]
    fn a_strip_ends_where_the_wheel_leaves_the_road_or_the_car_is_moved() {
        let mut r = Run::new(60.0);
        r.slide(100.0, 110.0, 0.9);
        r.skids.turn();
        r.slide(110.5, 120.0, 0.9);
        r.slide(150.0, 160.0, 0.9);
        r.skids.forget(7);
        r.slide(160.5, 170.0, 0.9);
        for (from, to) in [(110.15, 110.35), (120.2, 149.8), (160.15, 160.35)] {
            assert!(r.read(from, to).iter().all(|v| *v == 0), "between {from} and {to}");
        }
        for (from, to) in [(100.5, 109.8), (110.7, 119.8), (150.2, 159.8), (160.7, 169.8)] {
            assert!(r.read(from, to).iter().all(|v| *v > 60), "between {from} and {to}");
        }
    }
    #[test]
    fn a_wheel_that_only_rolls_makes_no_map_and_a_skid_fades_out() {
        let mut r = Run::new(60.0);
        r.slide(100.0, 140.0, 0.01);
        assert!(r.map.is_none());
        r.slide(140.5, 150.0, 0.9);
        r.slide(150.5, 170.0, 0.0);
        let end = r.read(150.3, 170.0);
        assert!(end[0] > 30 && end.windows(9).all(|w| w[0] as u32 + 40 > w[8] as u32), "{end:?}");
        assert!(end[80..].iter().all(|v| *v == 0), "{end:?}");
    }
}
