use super::super::{
    casters::{Caster, stamp},
    lamps::LampShadows,
    look::{FACES, Look},
};
use crate::{
    Instance,
    lamps::{Lamp, LightGpu, Shape},
};
use glam::{Mat3, Mat4, Vec3, Vec4Swizzles};
use std::collections::HashSet;

fn light(shape: Shape, cone: Option<f32>, x: f32) -> LightGpu {
    let (pos, dir) = (Vec3::new(x, 2.0, -3.0), Vec3::new(0.0, -0.6, 0.8));
    let cone = cone.map(|c| [c * 0.5, c]);
    LightGpu::new(&Lamp { shape, cone, pos, dir, range: 10.0, ..Default::default() }, None)
}
#[test]
fn a_lamp_sees_every_way_it_shines() {
    let kinds = [
        (Shape::Point, None, 6),
        (Shape::Tube, None, 6),
        (Shape::Spot, Some(30.0), 1),
        (Shape::Spot, Some(80.0), 5),
        (Shape::Spot, Some(150.0), 6),
        (Shape::Rect, None, 5),
        (Shape::Rect, Some(30.0), 5),
    ];
    for (shape, cone, count) in kinds {
        let l = Look::new(&light(shape, cone, 4.0), 256);
        assert_eq!((l.count(), l.all().count()), (count, count), "{shape:?} {cone:?}");
        let dir = Vec3::new(0.0, -0.6, 0.8);
        let edge = cone.map_or(if shape == Shape::Rect { 89.0 } else { 180.0 }, |c| c - 1.0f32);
        for way in (0..400).map(|k| Mat3::from_rotation_y(k as f32 * 0.7) * Vec3::new(1.0, k as f32 * 0.02 - 4.0, 0.3))
        {
            let way = way.normalize();
            if way.dot(dir) < edge.to_radians().cos() {
                continue;
            }
            let p = l.pos + way * 6.0;
            assert!(l.meets(p, 0.01));
            let holds = |face: usize| {
                let s = l.sight(face, 1.0);
                let c = Mat4::from_cols_array(&s.vp) * p.extend(1.0);
                let there = c.w > 0.0 && c.xy().abs().max_element() <= c.w;
                let inside = s.sides.iter().all(|s| glam::Vec4::from_array(*s).dot(p.extend(1.0)) >= 0.0);
                assert_eq!(there, inside, "{shape:?} {face} {way}");
                assert!(!there || (c.z / c.w - l.near / c.w).abs() < 1e-5);
                there
            };
            assert!(l.all().any(holds), "{shape:?} {cone:?} {way}");
        }
        assert!(!l.meets(l.pos + Vec3::Y * 12.0, 1.0));
    }
    let turned = |face| Look::new(&light(Shape::Point, None, 0.0), 256).turned(face).z_axis;
    let ways: Vec<Vec3> = (0..FACES).map(turned).collect();
    assert_eq!(ways, [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z]);
}
#[test]
fn what_is_narrower_than_the_lamp_beside_it_casts_no_shadow() {
    let mut l = light(Shape::Point, None, 0.0);
    l.radius = 0.1;
    let look = Look::new(&l, 256);
    let wider = |half: Vec3, off: Vec3, scale: f32| {
        let at = Mat4::from_translation(look.pos + off) * Mat4::from_rotation_y(0.7);
        look.wider_than(&(at * Mat4::from_scale(Vec3::splat(scale))), [-half, half])
    };
    let strip = Vec3::new(1.0, 0.05, 0.09);
    assert!(wider(strip, Vec3::Y * 0.12, 1.0));
    assert!(wider(strip * 10.0, Vec3::Y * 0.12, 0.1), "what counts is the size in the world");
    assert!(!wider(strip, Vec3::Y * 1.5, 1.0), "a pipe far away does");
    assert!(!wider(strip, Vec3::Y * 0.12, 2.0));
    assert!(!wider(Vec3::new(1.0, 0.05, 1.0), Vec3::Y * 0.12, 1.0), "a board does");
}
#[test]
fn a_wide_lamp_leaves_half_a_shadow() {
    let mut l = light(Shape::Point, None, 0.0);
    l.radius = 0.16;
    let (look, stone, ground) = (Look::new(&l, 256), 0.8, 1.3);
    let texels = look.half_shadow() * (look.near / stone - look.near / ground);
    let metres = texels * 2.0 * look.open * ground / look.size as f32;
    assert!((metres - l.radius * (ground - stone) / stone).abs() < 1e-4, "{metres}");
}
#[test]
fn a_thing_is_drawn_on_every_face_that_it_reaches() {
    for (shape, cone) in [(Shape::Point, None), (Shape::Spot, Some(80.0)), (Shape::Rect, None)] {
        let l = Look::new(&light(shape, cone, 1.0), 256);
        for k in 0..500 {
            let way = Mat3::from_rotation_y(k as f32 * 0.7) * Vec3::new(1.0, k as f32 * 0.02 - 5.0, 0.3);
            let (mid, r) = (l.pos + way.normalize() * (0.5 + k as f32 * 0.01), 0.4);
            let on = l.falls_on(mid, r);
            for face in l.all() {
                let s = l.sight(face, 1.0);
                let misses = s.sides[..4].iter().any(|w| glam::Vec4::from_array(*w).dot(mid.extend(1.0)) < -r - 1e-4);
                assert_eq!(on >> face & 1 == 0, misses, "{shape:?} {face} {mid}");
            }
            assert_eq!(on & !l.faces, 0);
        }
    }
}

struct Room(LampShadows);
impl Room {
    fn due(
        &mut self,
        lamps: &[LightGpu],
        things: &[(Vec3, bool)],
        turn: u64,
        room: (usize, usize),
    ) -> Vec<(usize, usize)> {
        self.0.choose(lamps, Vec3::X * 10.0, (2, 256));
        let who: Vec<Caster> = (0..)
            .zip(things)
            .map(|(k, (at, moves))| {
                let i = Instance::new(k, Mat4::from_translation(*at));
                let stamp = if *moves { 0 } else { stamp(&i) };
                Caster { thing: k, stamp, near: 0, lamps: self.0.near(*at, 0.5), mid: *at, r: 0.5 }
            })
            .collect();
        self.0.due(&who, (turn, 0), room)
    }
}
#[test]
fn a_lamp_is_drawn_again_only_where_something_moves() {
    let lamps = [light(Shape::Point, None, 0.0), light(Shape::Spot, Some(30.0), 40.0), light(Shape::Point, None, 80.0)];
    let beside = |x: f32| Vec3::from(lamps[0].pos) + Vec3::X * x;
    let below = Vec3::from(lamps[1].pos) + Vec3::from(lamps[1].dir) * 3.0;
    let mut all = Room(LampShadows::default());
    let quiet = [(beside(3.0), false), (below, false)];
    let gone = [(Vec3::Y * 500.0, false), quiet[1]];
    let whole: Vec<(usize, usize)> = (0..FACES).map(|f| (0, f)).collect();
    assert_eq!(all.due(&lamps, &quiet, 1, (6, 3)), whole, "one lamp per frame");
    assert_eq!(all.due(&lamps, &quiet, 2, (6, 3)), [(1, FACES)]);
    let of: Vec<bool> = all.0.table(3, |_, _| 7).of.iter().map(|n| *n > 0).collect();
    assert_eq!(of, [true, true, false], "the third has no map");
    assert!(all.due(&lamps, &quiet, 3, (6, 3)).is_empty());
    assert_eq!(all.due(&lamps, &[(beside(3.0), true), quiet[1]], 4, (6, 3)), [(0, 0)], "only the side towards it");
    assert_eq!(all.due(&lamps, &quiet, 5, (6, 3)), [(0, 0)], "it has come to rest");
    assert!(all.due(&lamps, &quiet, 6, (6, 3)).is_empty());
    assert_eq!(all.due(&lamps, &gone, 7, (6, 3)), [(0, 0)], "it is gone");
    let mut moved = lamps;
    moved[1].pos[1] += 0.5;
    assert_eq!(all.due(&moved, &gone, 8, (6, 3)), [(1, FACES)]);
}
#[test]
fn a_flame_that_trembles_does_not_draw_its_shadows_anew() {
    let mut lamp = [light(Shape::Point, None, 0.0)];
    lamp[0].radius = 0.16;
    let mut all = Room(LampShadows::default());
    let hero = [(Vec3::from(lamp[0].pos) + Vec3::X * 3.0, true)];
    all.due(&lamp, &hero, 1, (6, 3));
    lamp[0].pos[1] += 0.02;
    assert_eq!(all.due(&lamp, &hero, 2, (6, 3)), [(0, 0)]);
    lamp[0].pos[1] += 0.02;
    let mut seen = HashSet::new();
    for turn in 3..6 {
        let due = all.due(&lamp, &hero, turn, (6, 3));
        assert!(due[0] == (0, 0) && due.len() <= 4, "the shadow of the hero never waits: {due:?}");
        seen.extend(due);
    }
    assert_eq!(seen.len(), FACES, "nobody else waits for long");
    let close = [(Vec3::from(lamp[0].pos) + Vec3::X * 0.2, true)];
    for turn in 6..9 {
        assert_eq!(all.due(&lamp, &close, turn, (8, 3)).len(), FACES, "whoever stands at the lamp is on every side");
    }
}
