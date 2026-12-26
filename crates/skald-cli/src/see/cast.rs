use super::space::{Shelf, Space};
use crate::engine::{Engine, Eye};
use anyhow::Result;
use glam::Vec3;
use rayon::prelude::*;
use skald_core::{assets::Height, world::Entity};
use skald_render::{Camera, Seen};

const WIDE: u32 = 480;
const FAR: f32 = 2000.0;
const LAND: u32 = u32::MAX;
const OVER: f32 = 1.0;

struct Figure {
    id: u32,
    from: Vec3,
    to: Vec3,
    r: f32,
}
impl Figure {
    fn of(e: &Entity) -> Option<Self> {
        let c = e.char.as_ref().filter(|_| e.visible)?;
        let size = e.scale.y.abs();
        let r = (c.desc.radius * size).max(0.05);
        let top = (c.desc.height * size - r).max(r);
        Some(Self { id: e.id, from: e.pos + Vec3::Y * r, to: e.pos + Vec3::Y * top, r })
    }
    fn ray(&self, o: Vec3, d: Vec3) -> Option<f32> {
        let along = self.to - self.from;
        let steps = (along.length() / self.r).ceil().max(1.0) as u32;
        let ball = |k: u32| {
            let to = self.from + along * (k as f32 / steps as f32) - o;
            let mid = to.dot(d);
            let side = to.length_squared() - mid * mid;
            let half = self.r * self.r - side;
            (half >= 0.0).then(|| mid - half.sqrt()).filter(|t| *t > 0.0)
        };
        (0..=steps).filter_map(ball).min_by(f32::total_cmp)
    }
}

pub fn cast(e: &Engine, eye: &Eye, shelf: &mut Shelf) -> Result<(Seen, Vec<u32>)> {
    let cam = {
        let mut w = e.game.world.borrow_mut();
        w.reel_in();
        let mut cam: Camera = w.cam;
        w.reel_out();
        eye.turn(&mut cam);
        cam
    };
    let w = e.game.world.borrow();
    let [wide, high] = e.size.map(|v| v.max(1) as f32);
    let size = [WIDE, ((WIDE as f32 * high / wide).round() as u32).max(2)];
    let space = Space::new(&e.a, &w, shelf, cam.pos, FAR)?;
    let figures: Vec<Figure> = w.entities.iter().filter_map(Figure::of).collect();
    let mut seen = Seen::empty(size, &cam);
    let (ahead, land) = (seen.ahead(), w.height.as_deref());
    let one = |i: u32| {
        let d = seen.ray(i % size[0], i / size[0]);
        let solid = space.ray(cam.pos, d, FAR, |_| false);
        let mut best = solid.and_then(|h| Some((h.dist, space.bodies[h.body?].id)));
        let near = |t: f32, best: Option<(f32, u32)>| best.is_none_or(|b| t < b.0);
        for f in &figures {
            if let Some(t) = f.ray(cam.pos, d).filter(|t| near(*t, best)) {
                best = Some((t, f.id));
            }
        }
        let most = best.map_or(FAR, |b| b.0);
        if let Some(t) = land.and_then(|h| soil(h, cam.pos, d, most)) {
            let over = cam.pos + d * t + Vec3::Y * OVER;
            let own = space.ray(over, Vec3::NEG_Y, 2.0 * OVER, |b| !b.land());
            best = Some((t, own.and_then(|h| Some(space.bodies[h.body?].id)).unwrap_or(LAND)));
        }
        best.map_or((f32::INFINITY, 0), |(t, id)| (t * d.dot(ahead), id))
    };
    let all: Vec<(f32, u32)> = (0..size[0] * size[1]).into_par_iter().map(one).collect();
    let (depth, owner): (Vec<f32>, Vec<u32>) = all.into_iter().unzip();
    (seen.depth, seen.thing) = (depth, owner.clone());
    Ok((seen, owner))
}
fn soil(h: &Height, o: Vec3, d: Vec3, most: f32) -> Option<f32> {
    let under = |t: f32| {
        let p = o + d * t;
        p.y < h.at(p.x, p.z)
    };
    let mut before = 0.0;
    while before < most {
        let t = (before + (before * 0.03).max(0.2)).min(most);
        if under(t) {
            let (mut a, mut b) = (before, t);
            for _ in 0..8 {
                let mid = (a + b) * 0.5;
                if under(mid) { b = mid } else { a = mid }
            }
            return Some(b);
        }
        before = t;
    }
    None
}

#[test]
fn a_figure_is_met_where_it_stands() {
    let f = Figure { id: 1, from: Vec3::Y * 0.3, to: Vec3::Y * 1.5, r: 0.3 };
    let hit = |y: f32| f.ray(Vec3::new(0.0, y, 5.0), Vec3::NEG_Z);
    assert!((hit(0.9).unwrap() - 4.7).abs() < 0.05);
    assert!(hit(2.0).is_none() && f.ray(Vec3::new(0.0, 0.9, 5.0), Vec3::Z).is_none());
}
#[test]
fn the_middle_of_an_empty_view_looks_at_the_target() {
    let cam = Camera { pos: Vec3::new(0.0, 2.0, 8.0), target: Vec3::Y, ..Default::default() };
    let seen = Seen::empty([480, 270], &cam);
    assert!(seen.ahead().dot((cam.target - cam.pos).normalize()) > 0.9999);
    let (x, y, d) = seen.project(Vec3::Y).unwrap();
    assert!((239..=240).contains(&x) && (134..=135).contains(&y) && (d - 65f32.sqrt()).abs() < 0.01);
    assert!(seen.ray(240, 10).y > seen.ray(240, 260).y);
}
