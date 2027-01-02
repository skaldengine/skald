use super::{
    fit::Fit,
    source::Source,
    stand,
    take::{TakeDesc, build, speed},
    *,
};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, Skeleton};
use std::{collections::BTreeMap, f32::consts::PI};

fn walker() -> Source {
    let s = Skeleton::human();
    let names = [
        "Hips",
        "Spine",
        "Spine2",
        "Neck",
        "Head",
        "LeftShoulder",
        "LeftArm",
        "LeftForeArm",
        "LeftHand",
        "LeftFingers",
        "LeftUpLeg",
        "LeftLeg",
        "LeftFoot",
        "LeftToe",
        "RightShoulder",
        "RightArm",
        "RightForeArm",
        "RightHand",
        "RightFingers",
        "RightUpLeg",
        "RightLeg",
        "RightFoot",
        "RightToe",
    ];
    let axis = |i: usize| Quat::from_euler(glam::EulerRot::XYZ, i as f32, 0.3 * i as f32, 1.0);
    let world = Quat::from_rotation_y(PI);
    let pose = |t: f32| {
        let mut p = BonePose::rest(&s);
        let w = (t * PI * 2.0).sin();
        p.rot[H::LEG[0]] = Quat::from_rotation_x(0.5 * w);
        p.rot[H::LEG[1]] = Quat::from_rotation_x(-0.5 * w);
        for (k, s) in [(0, 1.0), (1, -1.0)] {
            p.rot[H::SHIN[k]] = Quat::from_rotation_x(-0.5 - 0.5 * s * (t * PI * 2.0).cos());
        }
        p.root.z = -1.4 * t;
        let mut v = vec![];
        s.places(&p, &mut v);
        v.iter().enumerate().map(|(i, g)| (world * g.0 * axis(i), world * g.1 * 2.0)).collect::<Vec<_>>()
    };
    let mut rest = vec![];
    s.places(&BonePose::rest(&s), &mut rest);
    Source {
        names: names.map(|n| format!("mixamorig:{n}")).to_vec(),
        parent: s.parent.clone(),
        rate: 60.0,
        rest: rest.iter().enumerate().map(|(i, g)| (world * g.0 * axis(i), world * g.1 * 2.0)).collect(),
        frames: (0..240).map(|i| pose(i as f32 / 60.0)).collect(),
    }
}
#[test]
fn a_foreign_skeleton_moves_the_same() {
    let s = walker();
    let b = bones::find(&s, &BTreeMap::new()).unwrap();
    let (st, how) = stand::find(&s, &b).unwrap();
    assert_eq!(how, "rest pose");
    let fit = Fit::new(&s, b, &st, false).unwrap();
    assert!((fit.size - 0.5).abs() < 1e-3, "{}", fit.size);
    let t = build(&s, &fit, &TakeDesc::named("walk"), "").unwrap();
    assert!((speed(&t) - 1.4).abs() < 0.05, "{}", speed(&t));
    let i = 38;
    let w = (i as f32 / 30.0 * PI * 2.0).sin();
    let leg = t.poses[i].rot[H::LEG[0]].to_scaled_axis();
    assert!(leg.distance(Vec3::X * 0.5 * w) < 0.03, "{leg} {w}");
    let head = (0..5).fold(Quat::IDENTITY, |q, k| q * t.poses[i].rot[k]);
    assert!(head.angle_between(Quat::IDENTITY) < 0.02);
    assert!(t.way.last().unwrap().pos.z < -5.0);
}
#[test]
fn a_library_of_another_skeleton_stays() {
    let dir = std::env::temp_dir().join(format!("skald-import-shelf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("motions")).unwrap();
    let human = Skeleton::human();
    let wolf = Skeleton { names: vec!["root".into()], parent: vec![-1], offset: vec![Vec3::ZERO] };
    let put = |n: &str, s: &Skeleton| Library::new(s.clone()).save(&dir.join(format!("motions/{n}.skmo"))).unwrap();
    let at = |name: &str, s: &Skeleton| {
        let (n, l) = shelf(&dir, "pack", name, s).unwrap();
        assert_eq!(l.skeleton.names, s.names);
        n
    };
    assert_eq!(at("walk", &human), "pack");
    put("pack", &human);
    assert_eq!(at("walk", &human), "pack");
    assert_eq!(at("wolf", &wolf), "pack_wolf");
    put("pack_wolf", &wolf);
    assert_eq!(at("wolf", &wolf), "pack_wolf");
    assert_eq!(at("pack", &wolf), "pack");
    let _ = std::fs::remove_dir_all(&dir);
}
#[test]
fn a_loop_closes() {
    let s = walker();
    let b = bones::find(&s, &BTreeMap::new()).unwrap();
    let fit = Fit::new(&s, b, &s.rest, false).unwrap();
    let d: TakeDesc = toml::from_str("name = \"w\"\nloop = true\nlap = [0.7, 1.4]\nheading = 0\nspeed = 2.0").unwrap();
    let t = build(&s, &fit, &d, "").unwrap();
    assert!((speed(&t) - 2.0).abs() < 1e-3);
    let (a, b) = (&t.poses[0], t.poses.last().unwrap());
    assert!(a.root.distance(b.root) < 1e-4);
    let end = t.way.last().unwrap();
    assert!(end.pos.x.abs() < 1e-3 && end.yaw.abs() < 1e-3, "{end:?}");
    assert!((t.poses.len() as i32 - 31).abs() <= 1, "{}", t.poses.len());
}
#[test]
fn an_exact_file_with_its_own_way() {
    let s = Skeleton::human();
    let mut rest = vec![];
    s.places(&BonePose::rest(&s), &mut rest);
    let hand = H::HAND[1];
    let frame = |t: f32| {
        let mut p = BonePose::rest(&s);
        p.rot[H::SHIN[0]] = Quat::from_rotation_x(-0.4 * t);
        let mut v = vec![];
        s.places(&p, &mut v);
        let (turn, at) = (Quat::from_rotation_y(4.0 * t), Vec3::new(t, 0.0, -2.0 * t));
        v.push((Quat::from_rotation_x(t) * v[hand].0, v[hand].1));
        let mut all: Vec<_> = v.iter().map(|g| (turn * g.0, at + turn * g.1)).collect();
        all.push((turn, at));
        all
    };
    let source = Source {
        names: s.names.iter().map(String::as_str).chain(["Index1_r", "way"]).map(String::from).collect(),
        parent: s.parent.iter().copied().chain([hand as i32, -1]).collect(),
        rate: 30.0,
        rest: frame(0.0),
        frames: (0..31).map(|i| frame(i as f32 / 30.0)).collect(),
    };
    let own = s.names.iter().map(|n| (n.clone(), n.clone())).collect();
    let b = bones::find(&source, &own).unwrap();
    let mut fit = Fit::new(&source, b, &source.rest, true).unwrap();
    fit.carry(&source, [Some("Index1_r"), Some("head")]).unwrap();
    let d: TakeDesc = toml::from_str("name = \"x\"\nroot = \"way\"").unwrap();
    let t = build(&source, &fit, &d, "").unwrap();
    let (last, way) = (t.poses.last().unwrap(), t.way.last().unwrap());
    assert!(way.pos.distance(Vec3::new(1.0, 0.0, -2.0)) < 0.01 && (way.yaw - 4.0).abs() < 1e-3, "{way:?}");
    assert!(last.root.distance(s.offset[0]) < 1e-3, "{}", last.root);
    assert!(last.rot[H::SHIN[0]].angle_between(Quat::from_rotation_x(-0.4)) < 1e-3);
    assert!(last.hands.rot[skald_asset::motion::slot(1, 1, 1)].angle_between(Quat::from_rotation_x(1.0)) < 1e-3);
    let ((p, q), (r, t)) = (last.things.at[0], last.things.at[1]);
    assert!(p.length() < 1e-4 && q.angle_between(Quat::from_rotation_x(1.0)) < 1e-3, "{p} {q}");
    assert!(r.distance(rest[H::HEAD].1 - rest[H::CHEST].1) < 1e-3 && t.angle_between(Quat::IDENTITY) < 1e-3);
}
#[test]
fn what_slides_in_a_human_is_named() {
    use crate::import::tests::rigs::{Slide, file, person};
    let lost = |bone, by| {
        let b = file(&person(false), Some(Slide { bone, by }));
        let d = Doc::parse(&b, Path::new(".")).unwrap();
        let s = gltf::read(&d, 0).unwrap();
        let b = bones::find(&s, &BTreeMap::new()).unwrap();
        slide::lost(&s, &d, &b)
    };
    assert_eq!(lost("lip_l", Vec3::Y * 0.02), ["lip_l"]);
    assert!(lost("lip_l", Vec3::Y * 0.001).is_empty());
    assert!(lost("pelvis", Vec3::Y * 0.1).is_empty());
}
