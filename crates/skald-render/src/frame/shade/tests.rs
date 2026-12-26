use super::{
    cascades::{BASIC, Fit, MODEST, heart},
    casters::{Caster, stamp},
    lamps::{FACES, LampShadows, Look},
    lists, memory,
    memory::Memory,
    plan, roof,
};
use crate::{
    Instance,
    frame::raster::tests::{fits, number, text, whole},
    gpu_layout::read::Code,
    lamps::{Lamp, LightGpu, Shape},
};
use glam::{Mat3, Mat4, Vec2, Vec3, Vec4Swizzles};
use skald_draw::Go;
use std::collections::HashSet;

#[test]
fn both_sides_agree() {
    let pass = plan::pass().unwrap();
    let (rust, slang) = (Code::read("src", "rs"), Code::read("../../shaders", "slang"));
    fits(&pass, slang.cells("raster_shadow_lists.slang", "Push"), &rust.cells("frame/shade/plan.rs", "ShadowValues"));
    pass.agrees_with(|file| whole(file, &mut HashSet::new())).unwrap();
    let (mine, asked) = (text("raster_shadow_lists.slang").unwrap(), text("raster_lists.slang").unwrap());
    let all = [
        ("S_NODES", plan::S_NODES),
        ("S_CLUSTERS", plan::S_CLUSTERS),
        ("S_SOLID", plan::S_SOLID),
        ("S_CUT", plan::S_CUT),
        ("S_TRIS", plan::S_TRIS),
        ("COUNTERS", lists::COUNTERS),
        ("NODES", lists::NODES),
        ("CLUSTERS", lists::CLUSTERS),
        ("ROOM", lists::ROOM),
    ];
    for (name, n) in all {
        assert_eq!(number(&mine, name), n, "{name}");
    }
    for name in ["PAGES", "AT_FEED", "AT_ASKED", "COUNTERS"] {
        assert_eq!(
            number(&mine, name),
            number(&asked, name),
            "{name} is where the drawing of the picture looks for it"
        );
    }
}
#[test]
fn every_counted_step_has_an_order_of_its_own() {
    let (pass, jobs) = (plan::pass().unwrap(), plan::jobs(9, 7, lists::SIGHTS, false));
    let (mut ready, mut at) = (HashSet::new(), 0);
    for step in &pass.steps {
        for c in step.counted() {
            assert!(ready.contains(&(c.offset / plan::ORDER)), "{}: nobody made its order", step.name());
        }
        if step.name() == "order_shadows" {
            let Go::Over(points) = jobs[at].0 else { panic!("order_shadows is told how many") };
            ready.extend((0..points[0]).map(|k| (jobs[at].1.level + k) as u64));
        }
        at += step.jobs();
    }
    assert_eq!(at, jobs.len());
    assert!(ready.iter().all(|q| *q < lists::ORDERS));
}

#[test]
fn only_the_first_maps_of_a_frame_empty_the_list_of_what_is_asked_for() {
    assert!(text("raster_shadow_choose.slang").unwrap().contains("if (pc.level == 0) set_ask(id.x, 0);"));
    let first = |asked| plan::jobs(9, 7, 1, asked)[0].1.level;
    assert_eq!([first(false), first(true)], [0, 1]);
}

fn suns() -> [Vec3; 4] {
    [Vec3::Y, Vec3::new(0.3, 0.6, -0.5), Vec3::new(-0.9, 0.1, 0.2), Vec3::new(0.1, 0.4, 0.9)].map(Vec3::normalize)
}
#[test]
fn a_map_holds_everything_around_the_eye_until_it_is_placed_anew() {
    for (sun, grade) in suns().into_iter().flat_map(|s| [(s, BASIC), (s, MODEST)]) {
        for reach in grade.reach {
            let eye = Vec3::new(130.0, 12.0, -77.0);
            let f = Fit::new(sun, eye, Vec3::X, *reach, grade.size);
            assert!(f.holds(eye), "{sun} {reach}");
            let far = (0..99).map(|k| eye + Vec3::X * (k as f32 * *reach * 0.01)).take_while(|e| f.holds(*e)).last();
            for eye in [eye, far.unwrap()] {
                for d in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::ONE.normalize()].into_iter().flat_map(|d| [d, -d]) {
                    let p = (eye + d * *reach).extend(1.0);
                    let c = f.matrix() * p;
                    assert!(c.xy().abs().max_element() <= 1.001 && (0.0..=1.0).contains(&c.z), "{sun} {reach}: {c}");
                    let [x, y, z] = f.on_map().map(|r| r.dot(p));
                    assert!(
                        (x - c.x * 0.5 - 0.5).abs() < 1e-4
                            && (y - c.y * 0.5 - 0.5).abs() < 1e-4
                            && (z - c.z).abs() < 1e-4
                    );
                    assert!(f.sides().iter().all(|s| s.dot(p) >= -0.01 * reach));
                    assert!(f.meets(p.xyz(), *reach));
                }
            }
            let aside = sun.any_orthonormal_vector() * *reach;
            assert!(!f.holds(eye + aside) && !f.meets(eye + aside * 3.0, 1.0));
        }
    }
}
#[test]
fn the_finest_map_lies_where_a_camera_from_above_looks() {
    let (eye, down) = (Vec3::new(3.0, 11.2, 9.0), Vec3::new(0.0, -0.83, -0.56).normalize());
    let level = Vec3::new(0.0, -0.4, -0.9).normalize();
    assert_eq!(heart(eye, level, 12.0), eye, "turning a camera at eye level draws nothing anew");
    assert!((eye + down * 13.5).distance(heart(eye, down, 12.0)) < 2.0);
    let (head, feet) = (Vec3::Y * 1.7, Vec3::ZERO);
    assert!(feet.distance(heart(head, Vec3::NEG_Y, 12.0)) < 11.0, "whoever looks at his feet still sees them well");
}
#[test]
fn a_map_moves_by_whole_texels() {
    let sun = suns()[1];
    let at = |x: f32| Fit::new(sun, Vec3::new(x, 1.0, x * 0.3), Vec3::ZERO, 12.0, 1024);
    let p = Vec3::new(3.0, 0.5, 2.0).extend(1.0);
    let texel = |f: Fit| (f.on_map()[0].dot(p) * 1024.0, f.on_map()[1].dot(p) * 1024.0);
    let (a, b) = (texel(at(0.0)), texel(at(2.345)));
    let off = |a: f32, b: f32| ((a - b) - (a - b).round()).abs();
    assert!((a.0 - b.0).abs() > 5.0 && off(a.0, b.0) < 0.01 && off(a.1, b.1) < 0.01, "{a:?} {b:?}");
    let corner = |f: Fit| f.corner(1024).map(|c| c as i32);
    assert_eq!(
        (corner(at(2.345))[0] - corner(at(0.0))[0]).rem_euclid(1024),
        ((a.0 - b.0).round() as i32).rem_euclid(1024)
    );
}

#[test]
fn a_map_of_the_roofs_holds_what_the_rain_reaches() {
    let (slope, eye) = (Vec2::new(-0.3, 0.2), Vec3::new(130.0, 72.0, -77.0));
    for (nr, reach) in [27.0, 230.0].into_iter().enumerate() {
        let f = roof::Fit::new(slope, eye, nr);
        assert!(f.holds(slope, eye) && !f.holds(slope, eye + Vec3::X * reach) && !f.holds(-slope, eye));
        for d in [Vec3::ZERO, Vec3::X * reach, Vec3::Z * -reach, Vec3::new(3.0, 40.0, 5.0)] {
            let p = eye + d + Vec3::new(slope.x, 1.0, slope.y) * if d.y == 0.0 { 8.0 } else { 0.0 };
            let c = f.matrix() * p.extend(1.0);
            let flat = (roof::flat(slope, p) - Vec2::new(f.at()[0], f.at()[1])) * f.at()[3] * 2.0;
            assert!(c.xy().distance(flat) < 1e-3, "{c} {flat}");
            assert!((c.z * roof::RANGE as f32 + f.at()[2] - p.y).abs() < 0.01, "the depth is the height");
            assert!(c.xy().abs().max_element() < 1.0 && (0.0..1.0).contains(&c.z), "{c}");
            assert!(f.meets(p, 1.0) && f.sides().iter().all(|s| s.dot(p.extend(1.0)) > 0.0));
        }
    }
    let shader = text("roof.slang").unwrap();
    assert_eq!([number(&shader, "ROOF_RANGE"), number(&shader, "ROOF_SIZE")], [roof::RANGE, roof::SIZE]);
}

fn caster(thing: u32, x: f32) -> Caster {
    let i = Instance::new(thing, Mat4::from_translation(Vec3::X * x));
    Caster { thing, stamp: stamp(&i), near: 0b11, lamps: 0, mid: Vec3::X * x, r: 1.0 }
}
#[test]
fn what_stands_still_is_drawn_once() {
    let (tree, stone, mut door) = (caster(1, 0.0), caster(2, 5.0), caster(3, 2.0));
    let mut m = Memory::default();
    m.forget();
    let start = 1000;
    assert_eq!(m.look(start, &[tree, stone, door]).gone, [false; 4]);
    m.draw(0, &[tree, stone, door]);
    assert_eq!([tree, stone, door].map(|c| m.drawn(&c)), [1; 3], "at the start nobody waits");
    let seen = m.look(start + 1, &[tree, stone, door]);
    assert!(!seen.gone[0] && !seen.gone[1] && seen.waits[1] > 0, "the second map lacks them");
    door.stamp = 0;
    let seen = m.look(start + 2, &[tree, stone, door]);
    assert!(seen.gone[0] && !seen.gone[1], "the door has left its place");
    m.draw(0, &[tree, stone, door]);
    assert_eq!([tree, stone, door].map(|c| m.drawn(&c)), [1, 1, 0]);
    assert!(!m.look(start + 3, &[tree, stone, door]).gone[0]);
    door = caster(3, 2.5);
    m.look(start + 4, &[tree, stone, door]);
    m.draw(0, &[tree, stone, door]);
    assert_eq!(m.drawn(&door), 0, "it may move on at once");
    let last = (5..5 + memory::CALM).map(|k| m.look(start + k, &[tree, stone, door])).last().unwrap();
    assert!(last.waits[0] >= memory::CALM - 1 && !last.gone[0]);
    m.draw(0, &[tree, stone, door]);
    assert_eq!(m.drawn(&door), 1);
}
#[test]
fn only_what_changes_the_shadow_gives_a_thing_another_stamp() {
    let i = Instance::new(4, Mat4::from_translation(Vec3::ONE));
    let same = Instance { glow: 3.0, tint: [0.5; 4], ..i.clone() };
    let turned = Instance::new(4, Mat4::from_rotation_y(0.001) * i.xform);
    assert!(stamp(&i) != 0 && stamp(&i) == stamp(&same) && stamp(&i) != stamp(&turned));
    assert_eq!(stamp(&Instance { prev: Mat4::IDENTITY, ..i.clone() }), 0);
    assert_eq!(stamp(&Instance { dissolve: 0.2, ..i }), 0);
}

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
fn a_lamp_is_drawn_again_only_when_something_near_it_moves() {
    let lamps = [light(Shape::Point, None, 0.0), light(Shape::Spot, Some(30.0), 40.0), light(Shape::Point, None, 80.0)];
    let mut all = LampShadows::default();
    let mut due = |lamps: &[LightGpu], things: &[(f32, bool)], turn: u64, room: usize| {
        all.choose(lamps, Vec3::X * 10.0, (2, 256));
        let who: Vec<Caster> = (0..)
            .zip(things)
            .map(|(k, (x, moves))| {
                let mut c = caster(k, *x);
                c.lamps = all.near(c.mid, c.r);
                c.stamp *= !*moves as u64;
                c
            })
            .collect();
        let due = all.due(&who, (turn, 0), (room, 1));
        let of: Vec<bool> = all.table(3, |_, _| 7).1.iter().map(|n| *n > 0).collect();
        (due, of)
    };
    let quiet = [(1.0, false), (40.0, false)];
    assert_eq!(due(&lamps, &quiet, 1, 6), (vec![0], vec![true, false, false]), "one lamp per frame");
    assert_eq!(due(&lamps, &quiet, 2, 6), (vec![1], vec![true, true, false]), "the third has no map");
    assert!(due(&lamps, &quiet, 3, 6).0.is_empty());
    assert_eq!(due(&lamps, &[(1.0, true), (40.0, false)], 4, 6).0, [0]);
    assert_eq!(due(&lamps, &quiet, 5, 6).0, [0], "it has come to rest");
    assert!(due(&lamps, &quiet, 6, 6).0.is_empty());
    let mut moved = lamps;
    moved[1].pos[1] += 0.5;
    assert_eq!(due(&moved, &quiet, 7, 6).0, [1]);
}
