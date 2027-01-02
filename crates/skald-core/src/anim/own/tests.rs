use super::Own;
use crate::anim::{
    Animator, BeastDesc, Clip, ClipSet, Input, Rig,
    beast::tests::{bones, four},
    motion::BoneClip,
};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, RawTake, Skeleton, Spot, Take};
use std::{
    f32::consts::{PI, TAU},
    sync::Arc,
};

const DT: f32 = 1.0 / 60.0;

fn back() -> Quat {
    Quat::from_rotation_y(PI)
}
fn rig() -> Arc<Rig> {
    Arc::new(Rig::beast(&bones(&four(1.0)), &BeastDesc::default(), &[]).unwrap())
}
fn skeleton(r: &Rig) -> Arc<Skeleton> {
    let up = |b: usize| if r.parent[b] >= 0 { r.bind[r.parent[b] as usize] } else { Vec3::ZERO };
    let offset = (0..r.bind.len()).map(|b| back() * (r.bind[b] - up(b)) * 100.0).collect();
    Arc::new(Skeleton { names: r.names.clone(), parent: r.parent.clone(), offset })
}
fn clip(s: &Arc<Skeleton>, name: &str, secs: f32, looped: bool, way: f32, turn: &dyn Fn(f32, &str) -> Quat) -> Clip {
    let at = |i: usize| i as f32 / 30.0;
    let pose = |i: usize| BonePose {
        root: s.offset[0],
        rot: s.names.iter().map(|n| back() * turn(at(i), n) * back().inverse()).collect(),
        ..Default::default()
    };
    let raw = RawTake {
        name: name.into(),
        rate: 30.0 / secs,
        looped,
        poses: (0..31).map(pose).collect(),
        way: (0..31).map(|i| Spot { pos: Vec3::Z * (way * 100.0 * at(i)), yaw: 0.0 }).collect(),
        down: vec![[true; 2]; 31],
        ..Default::default()
    };
    let b = BoneClip::new(Arc::new(Take::pack(&raw, s, 0.01).unwrap()), s.clone());
    Clip { name: name.into(), looped, len: b.len(), keys: vec![], bones: Some(b), ..Clip::empty() }
}
fn trot(t: f32, bone: &str) -> Quat {
    let first = ["humerus_l", "radius_l", "femur_r", "tibia_r"].contains(&bone);
    let p = (t + if first { 0.0 } else { 0.5 }).fract();
    match bone.split('_').next().unwrap() {
        "humerus" | "femur" => Quat::from_rotation_x(0.35 * (p * TAU).cos()),
        "radius" | "tibia" => Quat::from_rotation_x(-0.9 * ((p - 0.5) * TAU).sin().max(0.0)),
        _ => Quat::IDENTITY,
    }
}
fn only(bone: &'static str, q: Quat) -> impl Fn(f32, &str) -> Quat {
    move |_, n| if n == bone { q } else { Quat::IDENTITY }
}
fn clips(r: &Rig) -> ClipSet {
    let s = skeleton(r);
    let all = [
        clip(&s, "idle", 2.0, true, 0.0, &only("neck1", Quat::from_rotation_y(0.3))),
        clip(&s, "walk", 1.0, true, 0.0, &trot),
        clip(&s, "run", 0.4, true, 0.0, &trot),
        clip(&s, "bite", 1.0, false, 0.5, &only("head", Quat::from_rotation_x(-0.6))),
    ];
    ClipSet(all.into_iter().map(|c| (c.name.clone(), Arc::new(c))).collect())
}
fn figure(r: &Arc<Rig>, c: &ClipSet) -> Animator {
    let mut a = Animator::new(r.clone(), c.0["idle"].clone());
    a.wear_own(Own::new(r, c, "idle", None).unwrap());
    a
}
fn go(a: &mut Animator, i: &mut Input, speed: f32, secs: f32) -> (Vec3, usize) {
    let (mut way, mut steps) = (Vec3::ZERO, 0);
    i.scale = 1.0;
    i.vel = Vec3::NEG_Z * speed;
    for _ in 0..(secs / DT).round() as usize {
        way += a.advance(DT) * a.rig.unit();
        i.pos += i.vel * DT;
        a.solve(i, DT, &|_, _| (0.0, Vec3::Y), None);
        assert!(a.global.iter().all(|g| g.0.is_finite() && g.1.is_finite()));
        steps += a.falls.len();
    }
    (way, steps)
}
fn off(a: &Animator, bone: &str, q: Quat) -> f32 {
    a.global[a.rig.bone(bone).unwrap()].0.angle_between(q)
}

#[test]
fn an_animal_stands_and_runs_as_it_was_recorded() {
    let r = rig();
    let c = clips(&r);
    let own = Own::new(&r, &c, "idle", None).unwrap().unwrap();
    let (walk, run) = (own.paces[0].speed, own.paces[1].speed);
    assert!((0.9..2.2).contains(&walk) && (run / walk - 2.5).abs() < 0.3, "{walk} {run}");
    let (mut a, mut i) = (figure(&r, &c), Input::default());
    go(&mut a, &mut i, 0.0, 0.5);
    assert!(off(&a, "neck1", Quat::from_rotation_y(0.3)) < 0.02 && a.own.now == 1);
    let hip = a.bone_pos("femur_l").unwrap() - i.pos;
    assert!(hip.distance(r.bind[r.bone("femur_l").unwrap()]) < 0.01, "{hip}");
    go(&mut a, &mut i, walk, 1.0);
    let (_, steps) = go(&mut a, &mut i, walk, 2.0);
    assert!(a.own.now == 2 && (7..=9).contains(&steps), "{steps}");
    assert!(off(&a, "neck1", Quat::IDENTITY) < 0.02);
    go(&mut a, &mut i, run, 0.6);
    assert_eq!(a.own.now, 3);
    go(&mut a, &mut i, 0.0, 0.6);
    assert_eq!(a.own.now, 1);
}
#[test]
fn a_recording_plays_once_takes_the_animal_along_and_fades() {
    let r = rig();
    let c = clips(&r);
    let (mut a, mut i) = (figure(&r, &c), Input::default());
    go(&mut a, &mut i, 0.0, 0.2);
    a.play(c.0["bite"].clone(), 0.1, 1.0, 0.0, false);
    let mut way = go(&mut a, &mut i, 0.0, 0.5).0;
    assert!(off(&a, "head", Quat::from_rotation_x(-0.6)) < 0.02);
    way += go(&mut a, &mut i, 0.0, 0.55).0;
    assert!(way.distance(Vec3::NEG_Z * 0.5) < 0.02, "{way}");
    assert_eq!(a.finished.as_deref(), Some("bite"));
    go(&mut a, &mut i, 0.0, 0.4);
    assert!(a.current().is_none() && off(&a, "neck1", Quat::from_rotation_y(0.3)) < 0.02);
}
#[test]
fn a_body_without_legs_plays_recordings_too() {
    let r = Arc::new(Rig::creature(&bones(&four(1.0)), "tail", &[]).unwrap());
    let c = clips(&r);
    let mut a = figure(&r, &c);
    let i = Input { scale: 2.0, pos: Vec3::X, ..Input::default() };
    a.solve_free(&i, DT);
    assert!(off(&a, "neck1", Quat::from_rotation_y(0.3)) < 0.02);
    let neck = r.bind[r.bone("neck1").unwrap()] * 2.0 + Vec3::X;
    assert!(a.bone_pos("neck1").unwrap().distance(neck) < 0.02);
}
#[test]
fn what_does_not_fit_is_said_at_once() {
    let r = rig();
    let c = clips(&r);
    let e = |c: &ClipSet, g: &[&str]| {
        let g: Vec<String> = g.iter().map(|g| g.to_string()).collect();
        format!("{:#}", Own::new(&r, c, "idle", Some(&g)).err().unwrap())
    };
    assert!(e(&c, &["canter"]).contains("no animation 'canter'"));
    assert!(e(&c, &["idle"]).contains("speed is unknown"));
    let s = skeleton(&r);
    let other = Skeleton { names: s.names.iter().map(|n| format!("x_{n}")).collect(), ..(*s).clone() };
    let one = clip(&Arc::new(other), "idle", 1.0, true, 0.0, &|_, _| Quat::IDENTITY);
    let one = ClipSet([("idle".to_string(), Arc::new(one))].into());
    assert!(e(&one, &[]).contains("another skeleton"));
    let none = ClipSet([("idle".to_string(), Arc::new(Clip::empty()))].into());
    assert!(Own::new(&r, &none, "idle", None).unwrap().is_none());
    assert!(e(&none, &["run"]).contains("'run' has no motion"));
}
#[test]
fn a_jaw_slides_as_it_was_recorded_and_comes_back() {
    let r = rig();
    let mut c = clips(&r);
    let (jaw, head, up) = (r.bone("jaw").unwrap(), r.bone("head").unwrap(), Vec3::new(0.01, 0.05, 0.0));
    let b = c.0["bite"].bones.clone().unwrap();
    let mut raw = b.take.unpack(0..b.take.frames);
    for p in &mut raw.poses {
        p.slide = vec![Vec3::ZERO; r.bind.len()];
        p.slide[jaw] = back() * up * 100.0;
    }
    let bones = Some(BoneClip::new(Arc::new(Take::pack(&raw, &b.skel, 0.01).unwrap()), b.skel.clone()));
    let snarl = Arc::new(Clip { name: "snarl".into(), len: b.len(), bones, ..Clip::empty() });
    c.0.insert("snarl".into(), snarl.clone());
    let (mut a, mut i) = (figure(&r, &c), Input::default());
    let off =
        |a: &Animator| a.global[head].0.inverse() * (a.global[jaw].1 - a.global[head].1) - (r.bind[jaw] - r.bind[head]);
    go(&mut a, &mut i, 0.0, 0.2);
    assert!(off(&a).length() < 1e-4, "{}", off(&a));
    a.play(snarl, 0.1, 1.0, 0.0, false);
    go(&mut a, &mut i, 0.0, 0.5);
    assert!(off(&a).distance(up) < 1e-3, "{}", off(&a));
    a.play(c.0["bite"].clone(), 0.2, 1.0, 0.0, false);
    go(&mut a, &mut i, 0.0, 0.1);
    assert!((0.005..0.045).contains(&off(&a).y), "{}", off(&a));
    go(&mut a, &mut i, 0.0, 1.5);
    assert!(a.current().is_none() && off(&a).length() < 1e-4, "{}", off(&a));
}
