//! Ein Mensch mit allem, was Skelette aus anderen Programmen mitbringen.
use super::{twist::angle, *};
use crate::anim::{Clip, Input};
use skald_asset::{Bone, motion::Skeleton};
use std::{collections::BTreeMap, sync::Arc};

/// Richtung des linken Unterarms in Ruhe
const DOWN: Vec3 = Vec3::new(-0.6, -0.8, 0.0);

fn bones() -> Vec<Bone> {
    let s = Skeleton::human();
    let mut v: Vec<Bone> = vec![];
    let find = |v: &[Bone], n: &str| v.iter().position(|b| b.name == n).unwrap() as i32;
    for (i, n) in s.names.iter().enumerate().filter(|(_, n)| !n.starts_with("fingers")) {
        let mut pos = s.offset[i];
        let up = if s.parent[i] < 0 { String::new() } else { s.names[s.parent[i] as usize].clone() };
        let mut parent = if up.is_empty() { -1 } else { find(&v, &up) };
        if n == "chest" {
            // Ein Wirbel mehr
            pos *= 0.5;
            v.push(Bone { name: "x_spine_02".into(), parent, pos, rot: Quat::IDENTITY });
            parent = v.len() as i32 - 1;
        }
        v.push(Bone { name: n.clone(), parent, pos, rot: Quat::IDENTITY });
    }
    let mut add = |n: &str, up: &str, pos: Vec3| {
        let parent = find(&v, up);
        v.push(Bone { name: n.into(), parent, pos, rot: Quat::IDENTITY });
    };
    add("x_upperarm_twist_01_l", "arm_l", Vec3::ZERO);
    add("x_lowerarm_twist_01_l", "fore_l", Vec3::new(-0.159, -0.212, 0.0) * 0.5);
    for (k, f) in ["index", "middle", "ring", "pinky"].iter().enumerate() {
        let z = -0.03 + 0.02 * k as f32;
        add(&format!("x_lefthand{f}1"), "hand_l", DOWN * 0.09 + Vec3::Z * z);
        add(&format!("x_lefthand{f}2"), &format!("x_lefthand{f}1"), DOWN * 0.04);
        add(&format!("x_lefthand{f}3"), &format!("x_lefthand{f}2"), DOWN * 0.03);
    }
    let thumb = Vec3::new(-0.3, -0.6, -0.7).normalize();
    add("x_lefthandthumb1", "hand_l", Vec3::new(0.0, -0.03, -0.03));
    add("x_lefthandthumb2", "x_lefthandthumb1", thumb * 0.04);
    add("x_lefthandthumb3", "x_lefthandthumb2", thumb * 0.03);
    add("x_hair_1", "head", Vec3::new(0.0, 0.1, 0.12));
    add("x_hair_2", "x_hair_1", Vec3::NEG_Y * 0.1);
    v
}
/// Lage aller Knochen, wenn `change` die der Haltung gesetzt hat
fn posed(rig: Rig, change: impl Fn(&Rig, &mut Animator)) -> (Arc<Rig>, Vec<(Quat, Vec3)>) {
    let rig = Arc::new(rig);
    let mut a = Animator::new(rig.clone(), Arc::new(Clip::empty()));
    a.global = rig.bind.iter().map(|b| (Quat::IDENTITY, *b)).collect();
    change(&rig, &mut a);
    let i = Input { scale: 1.0, ..Default::default() };
    let ground = |_: f32, _: f32| (0.0, Vec3::Y);
    let f = Frame { rig: &rig, i: &i, dt: 1.0, ground: &ground, probe: None, u: rig.unit(), ry: Quat::IDENTITY };
    a.hang_rest(&f);
    (rig, a.global)
}
fn turn(rig: &Rig, a: &mut Animator, n: &str, q: Quat) {
    a.global[rig.bone(n).unwrap()].0 = q;
}
#[test]
fn a_fist_closes_every_finger() {
    let (rig, g) = posed(Rig::new(&bones()).unwrap(), |_, a| a.side.fists.own[0] = Some(1.0));
    let at = |n: &str| g[rig.bone(n).unwrap()].1;
    // Die Handfläche zeigt zum Körper
    let palm = Vec3::new(0.8, -0.6, 0.0);
    for f in ["index", "middle", "ring", "pinky"] {
        let d = at(&format!("x_lefthand{f}3")) - at(&format!("x_lefthand{f}1"));
        assert!(d.dot(palm) > 0.03 && d.dot(DOWN) < 0.015, "{f}: {d}");
    }
    let rest = |n: &str| rig.bind[rig.bone(n).unwrap()];
    let d = at("x_lefthandthumb3") - rest("x_lefthandthumb3");
    assert!(d.dot(palm) > 0.003, "the thumb goes {d}");
    assert_eq!(at("hand_l"), rest("hand_l"));
}
#[test]
fn an_open_hand_is_nearly_flat() {
    let (rig, g) = posed(Rig::new(&bones()).unwrap(), |_, a| a.side.fists.own[0] = Some(0.0));
    let q = g[rig.bone("x_lefthandindex3").unwrap()].0;
    assert!(q.angle_between(Quat::IDENTITY) < 0.25);
}
#[test]
fn twist_is_spread_along_the_arm() {
    let (rig, g) = posed(Rig::new(&bones()).unwrap(), |r, a| {
        turn(r, a, "hand_l", Quat::from_axis_angle(DOWN, 1.0));
        turn(r, a, "chest", Quat::from_rotation_x(0.6));
    });
    let q = |n: &str| g[rig.bone(n).unwrap()].0;
    assert!((angle(q("x_lowerarm_twist_01_l"), DOWN) - 0.5).abs() < 0.01);
    assert!(q("x_spine_02").angle_between(Quat::from_rotation_x(0.3)) < 0.01);
    let own = Vec3::new(-0.174, -0.232, 0.0).normalize();
    let (rig, g) = posed(Rig::new(&bones()).unwrap(), |r, a| turn(r, a, "arm_l", Quat::from_axis_angle(own, 0.8)));
    // An der Schulter dreht sich nichts mit
    assert!(angle(g[rig.bone("x_upperarm_twist_01_l").unwrap()].0, own).abs() < 0.01);
}
#[test]
fn springs_say_what_is_wrong() {
    let desc =
        |bones: &[&str]| SpringDesc { bones: bones.iter().map(|b| b.to_string()).collect(), ..Default::default() };
    let mut rig = Rig::new(&bones()).unwrap();
    rig.spring(&BTreeMap::from([("hair".into(), desc(&["x_hair_1"]))])).unwrap();
    assert_eq!(rig.springs.len(), 1);
    for (d, want) in [
        (vec![("hair", desc(&["tail*"]))], "no bone is called 'tail*'"),
        (vec![("hair", desc(&["chest"]))], "already belongs to the body"),
        (vec![("a", desc(&["x_hair*"])), ("b", desc(&["x_hair_2"]))], "already in spring.a"),
        (vec![("a", desc(&[]))], "bones is missing"),
    ] {
        let d = d.into_iter().map(|(n, d)| (n.to_string(), d)).collect();
        let e = rig.spring(&d).unwrap_err().to_string();
        assert!(e.contains(want), "{e}");
    }
}
