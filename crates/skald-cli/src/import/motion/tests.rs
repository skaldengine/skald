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

/// Ein Mensch nach Art von Mixamo, der geht: andere Achsen, andere Größe, nach +z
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
        // Fremde Achsen je Knochen, doppelte Größe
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
    let fit = Fit::new(&s, b, &st).unwrap();
    assert!((fit.size - 0.5).abs() < 1e-3, "{}", fit.size);
    let t = build(&s, &fit, &TakeDesc::named("walk"), "").unwrap();
    assert!((speed(&t) - 1.4).abs() < 0.05, "{}", speed(&t));
    // Mitten im Schritt: Oberschenkel wie im Vorbild, Kopf gerade
    let i = 38;
    let w = (i as f32 / 30.0 * PI * 2.0).sin();
    let leg = t.poses[i].rot[H::LEG[0]].to_scaled_axis();
    assert!(leg.distance(Vec3::X * 0.5 * w) < 0.03, "{leg} {w}");
    let head = (0..5).fold(Quat::IDENTITY, |q, k| q * t.poses[i].rot[k]);
    assert!(head.angle_between(Quat::IDENTITY) < 0.02);
    assert!(t.way.last().unwrap().pos.z < -5.0);
}
#[test]
fn a_loop_closes() {
    let s = walker();
    let b = bones::find(&s, &BTreeMap::new()).unwrap();
    let fit = Fit::new(&s, b, &s.rest).unwrap();
    let d: TakeDesc = toml::from_str("name = \"w\"\nloop = true\nlap = [0.7, 1.4]\nheading = 0\nspeed = 2.0").unwrap();
    let t = build(&s, &fit, &d, "").unwrap();
    assert!((speed(&t) - 2.0).abs() < 1e-3);
    let (a, b) = (&t.poses[0], t.poses.last().unwrap());
    assert!(a.root.distance(b.root) < 1e-4);
    let end = t.way.last().unwrap();
    assert!(end.pos.x.abs() < 1e-3 && end.yaw.abs() < 1e-3, "{end:?}");
    assert!((t.poses.len() as i32 - 31).abs() <= 1, "{}", t.poses.len());
}
