use super::*;
use crate::{phys::Phys, scene::ColliderDesc};
use glam::Quat;

fn world(phys: Phys) -> World {
    let scene = crate::scene::SceneDesc::default();
    let mut w = World::new(&crate::assets::Assets::bare(), "bare", scene, 1).unwrap();
    w.phys = phys;
    w.input.dt = 1.0 / 60.0;
    w
}
fn wall(p: &mut Phys, id: u32, at: Vec3, half: Vec3) {
    let d =
        ColliderDesc { shape: "box".into(), size: half.to_array().to_vec(), offset: Vec3::ZERO, ..Default::default() };
    p.fixed(id, &d, "", at, Quat::IDENTITY, Vec3::ONE).unwrap();
}
fn room(s: Vec3, door: bool) -> Phys {
    let mut p = Phys::default();
    let h = s * 0.5;
    wall(&mut p, 1, Vec3::new(-h.x - 0.1, 0.0, 0.0), Vec3::new(0.1, h.y, h.z));
    wall(&mut p, 2, Vec3::new(0.0, -h.y - 0.1, 0.0), Vec3::new(h.x, 0.1, h.z));
    wall(&mut p, 3, Vec3::new(0.0, h.y + 0.1, 0.0), Vec3::new(h.x, 0.1, h.z));
    wall(&mut p, 4, Vec3::new(0.0, 0.0, -h.z - 0.1), Vec3::new(h.x, h.y, 0.1));
    wall(&mut p, 5, Vec3::new(0.0, 0.0, h.z + 0.1), Vec3::new(h.x, h.y, 0.1));
    let gap = if door { 0.5 } else { 0.0 };
    let part = (h.z - gap) * 0.5;
    for (id, side) in [(6, -1.0), (7, 1.0)] {
        wall(&mut p, id, Vec3::new(h.x + 0.1, 0.0, side * (gap + part)), Vec3::new(0.1, h.y, part));
    }
    p.step(0.016, |_, _, _| {});
    p
}
fn acoustics(d: SceneSound) -> Acoustics {
    Acoustics::new(&d, crate::audio::book::Book::default().surfaces)
}
#[test]
fn a_camera_without_a_place_leaves_the_room_as_it_is() {
    let mut w = world(room(Vec3::new(8.0, 5.0, 10.0), false));
    let mut a = acoustics(SceneSound::default());
    a.step(&w);
    let (at, old) = (w.cam.pos, a.here.room);
    w.cam.pos = Vec3::NAN;
    a.step(&w);
    assert_eq!(a.here.room.path, old.path);
    w.cam.pos = at;
    a.step(&w);
    assert!(a.here.room.path.is_finite() && a.here.room.sides.iter().all(|s| s.is_finite()));
}
#[test]
fn the_same_model_of_another_material_is_another_wall() {
    let mut w = world(Phys::default());
    let ids = ["wood_a", "stone_a", "wood_a"].map(|t| {
        let id = w.add("", "x");
        w.get_mut(id).unwrap().tags.push(t.into());
        id
    });
    let mut a = acoustics(SceneSound { walls: "metal".into(), ..Default::default() });
    let name = |a: &Acoustics, s: u16| a.surfaces.get(s as usize).name.clone();
    assert_eq!(name(&a, a.surface_known(&w, ids[0])), "metal");
    let all = ids.map(|id| a.surface(&w, id)).map(|s| name(&a, s));
    assert_eq!(all, ["wood", "stone", "wood"]);
    assert_eq!(name(&a, a.surface_known(&w, ids[1])), "stone");
}
#[test]
fn a_box_rings_as_long_as_eyring_says() {
    let s = Vec3::new(8.0, 5.0, 10.0);
    let mut w = world(room(s, false));
    w.cam.pos = Vec3::new(0.7, 0.2, -1.0);
    let mut a = acoustics(SceneSound { walls: "brick".into(), ground: "brick".into(), ..Default::default() });
    for _ in 0..60 {
        a.step(&w);
    }
    let (v, f) = (s.x * s.y * s.z, 2.0 * (s.x * s.y + s.y * s.z + s.x * s.z));
    let want = 0.161 * v / (-f * (1.0f32 - 0.05).ln() + AIR[1] * v);
    println!("{:?}, expected {want} s, path {}", a.here.room, 4.0 * v / f);
    assert!((a.here.room.decay[1] / want - 1.0).abs() < 0.12);
    assert!((a.here.room.path / (4.0 * v / f) - 1.0).abs() < 0.12);
    assert!(a.here.room.open < 0.01 && a.here.room.level > 0.3);
}
#[test]
fn a_second_player_has_a_room_of_their_own() {
    let mut w = world(room(Vec3::new(8.0, 5.0, 10.0), false));
    w.split(2, crate::world::Layout::Auto, 0.0);
    w.cam.pos = Vec3::new(0.7, 0.2, -1.0);
    w.cam_of(1).unwrap().pos = Vec3::new(60.0, 0.0, 0.0);
    let mut a = acoustics(SceneSound::default());
    (0..30).for_each(|_| a.step(&w));
    assert!(a.near(0).room.open < 0.01 && a.near(1).room.open > 0.6, "{:?} {:?}", a.near(0).room, a.near(1).room);
    assert!(a.freest() == 1 && a.share(0) == 1.0 && a.share(1) < 0.2, "{}", a.share(1));
    w.split(1, crate::world::Layout::Auto, 0.0);
    a.step(&w);
    assert!(a.more.is_empty() && a.freest() == 0 && a.share(0) == 1.0);
}
#[test]
fn open_air_has_no_reverb() {
    let mut p = Phys::default();
    wall(&mut p, 1, Vec3::new(0.0, -1.7, 0.0), Vec3::new(300.0, 0.1, 300.0));
    p.step(0.016, |_, _, _| {});
    let w = world(p);
    let mut a = acoustics(SceneSound { walls: "grass".into(), ..Default::default() });
    a.step(&w);
    assert!(a.here.room.open > 0.8 && a.here.room.level < 0.06, "{:?}", a.here.room);
}
#[test]
fn sound_comes_through_the_door() {
    let mut w = world(room(Vec3::new(8.0, 4.0, 8.0), true));
    w.cam.pos = Vec3::new(7.0, 0.0, 4.0);
    let mut a = acoustics(SceneSound::default());
    let src = Vec3::new(0.0, 0.0, -2.5);
    let mut r = Route::default();
    let mut h = Heard::default();
    for _ in 0..120 {
        a.step(&w);
        h = a.hear(&w, None, src, 0, 0.5, &mut r);
    }
    let (g, way, dir) = h.around.expect("no way around the corner");
    println!("{h:?}");
    assert!(h.hidden > 0.9 && h.direct[1] < 0.02);
    let door = (Vec3::new(4.1, 0.0, 0.4) - w.cam.pos).normalize();
    assert!(dir.dot(door) > 0.94, "comes from {dir}, the door is at {door}");
    assert!(way > w.cam.pos.distance(src) && way < 11.0);
    assert!(g[0] > g[1] && g[1] > g[2] && g[0] > 0.2);
    w.cam.pos = Vec3::new(9.0, 0.0, 2.7);
    let src = Vec3::new(0.0, 0.0, -2.0);
    let mut r = Route::default();
    a.step(&w);
    let h = a.hear(&w, None, src, 0, 0.5, &mut r);
    assert!(h.hidden < 0.5 && h.direct[1] > 0.9, "{h:?}");
}
#[test]
fn a_shut_door_with_a_leaf_lets_through_what_its_loss_says() {
    let src = Vec3::new(0.0, 0.0, -2.5);
    let desc = |open: f32| crate::scene::PortalDesc {
        pos: Vec3::new(4.1, 0.0, 0.0),
        size: [1.0, 4.0],
        yaw: 90.0,
        open,
        ..Default::default()
    };
    let heard = |leaf: bool, open: f32| {
        let mut p = room(Vec3::new(8.0, 4.0, 8.0), true);
        if leaf {
            wall(&mut p, 8, Vec3::new(4.1, 0.0, 0.0), Vec3::new(0.03, 2.0, 0.5));
            p.step(0.016, |_, _, _| {});
        }
        let mut w = world(p);
        w.cam.pos = Vec3::new(7.0, 0.0, 4.0);
        let mut a = acoustics(SceneSound::default());
        a.step(&w);
        a.portals = vec![Portal::new(&desc(open))];
        let (mut r, mut h) = (Route::default(), Heard::default());
        for _ in 0..240 {
            a.step(&w);
            h = a.hear(&w, None, src, 0, 0.5, &mut r);
        }
        h
    };
    let (wide, shut) = (heard(false, 1.0), heard(true, 0.0));
    println!("{wide:?} {shut:?}");
    let (a, b) = (wide.around.expect("no way through the open door"), shut.around.expect("no way through the leaf"));
    assert!((a.1 - b.1).abs() < 0.3, "{} m and {} m", a.1, b.1);
    for (i, loss) in [-14.0, -24.0, -36.0].into_iter().enumerate() {
        let lost = 20.0 * (b.0[i] / a.0[i]).log10();
        assert!((lost - loss).abs() < 2.0, "band {i} lost {lost} dB instead of {loss}");
    }
}
#[test]
fn a_cliff_answers_after_the_right_time() {
    let mut p = Phys::default();
    wall(&mut p, 1, Vec3::new(0.0, 0.0, -60.5), Vec3::new(60.0, 40.0, 0.5));
    p.step(0.016, |_, _, _| {});
    let w = world(p);
    let mut a = acoustics(SceneSound::default());
    (0..40).for_each(|_| a.step(&w));
    let t = a.echoes(&w, None, Vec3::new(1.0, 0.0, 0.0), &|d| 1.0 / d.max(1.0));
    let secs = t[0].delay / skald_sound::RATE as f32;
    println!("{t:?}");
    assert!((secs - 119.0 / 343.0).abs() < 0.004, "{secs}");
    assert!(t[0].dir.dot(Vec3::NEG_Z) > 0.99 && t[0].gain > 0.003);
}
#[test]
fn a_shut_door_dampens_the_echo_behind_it_as_well() {
    let mut p = Phys::default();
    wall(&mut p, 1, Vec3::new(0.0, 0.0, -60.5), Vec3::new(60.0, 40.0, 0.5));
    p.step(0.016, |_, _, _| {});
    let w = world(p);
    let mut a = acoustics(SceneSound::default());
    (0..40).for_each(|_| a.step(&w));
    let src = Vec3::new(10.0, 0.0, 0.0);
    let echo = |a: &Acoustics| a.echoes(&w, None, src, &|d| 1.0 / d.max(1.0))[0];
    let free = echo(&a);
    let door = |open: f32| crate::scene::PortalDesc {
        pos: Vec3::new(3.0, 0.0, -30.0),
        size: [90.0, 30.0],
        yaw: 90.0,
        open,
        ..Default::default()
    };
    a.portals = vec![Portal::new(&door(1.0))];
    assert_eq!(echo(&a).gain, free.gain);
    a.portals = vec![Portal::new(&door(0.0))];
    let shut = echo(&a);
    assert_eq!(shut.delay, free.delay);
    let lost = 20.0 * (shut.gain / free.gain).log10();
    assert!((lost + 24.0).abs() < 0.1, "the echo lost {lost} dB");
    let want = (free.clear * skald_sound::gain(-12.0)).max(0.06);
    assert!((shut.clear - want).abs() < 1e-3, "{} instead of {want}, free {}", shut.clear, free.clear);
}
