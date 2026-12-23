use super::{table::MatchDesc, *};
use crate::anim::motion::{BoneClip, Drive, PoseSource};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, RawTake, Skeleton, Spot, Take};
use std::sync::Arc;

/// Künstlicher Gang mit diesem Tempo, eine Runde je Sekunde
fn gait(name: &str, speed: f32, side: f32) -> BoneClip {
    let s = Skeleton::human();
    let n = 31;
    let pose = |i: usize| {
        let a = i as f32 / (n - 1) as f32 * std::f32::consts::TAU;
        let mut p = BonePose::rest(&s);
        for k in 0..2 {
            let w = a + k as f32 * std::f32::consts::PI;
            p.rot[H::LEG[k]] = Quat::from_rotation_x(w.sin() * speed * 0.2);
        }
        p
    };
    let r = RawTake {
        name: name.into(),
        rate: 30.0,
        looped: true,
        poses: (0..n).map(pose).collect(),
        way: (0..n).map(|i| Spot { pos: Vec3::new(side, 0.0, -speed) * i as f32 / 30.0, yaw: 0.0 }).collect(),
        down: (0..n).map(|i| [i < 15, i >= 15]).collect(),
        ..Default::default()
    };
    BoneClip::new(Arc::new(Take::pack(&r, &s, 0.0003).unwrap()), Arc::new(s))
}
fn table() -> Arc<Table> {
    let d: MatchDesc = toml::from_str("motions = []").unwrap();
    let c = vec![gait("stand", 0.0, 0.0), gait("walk", 1.5, 0.0), gait("run", 4.0, 0.0), gait("right", 0.0, 1.5)];
    Arc::new(Table::from_clips(c, d))
}

#[test]
fn boxes_find_what_a_full_search_finds() {
    let t = table();
    for i in (0..t.rows.len()).step_by(7) {
        let mut q = t.rows[i];
        q.iter_mut()
            .enumerate()
            .for_each(|(k, x)| *x += ((i * 31 + k * 17) as f32).sin() * 0.4 * (k < USED) as u8 as f32);
        let all = (0..t.rows.len())
            .filter(|i| t.at[*i].frame < 30)
            .map(|i| (i, search::distance(&q, &t.rows[i])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        assert_eq!(t.search(&q, f32::MAX, None, 1).unwrap().1, all.1);
    }
}
#[test]
fn follows_the_stick() {
    let mut f = Follow::new(table());
    assert_eq!(f.report().take, "stand");
    let mut go = |want: Vec3, secs: f32| {
        let mut vel = Vec3::ZERO;
        let mut far = Vec3::ZERO;
        for _ in 0..(secs * 60.0) as i32 {
            vel += (want - vel).clamp_length_max(10.0 / 60.0);
            far += f.step(&Drive { dt: 1.0 / 60.0, vel, want, accel: 10.0, grounded: true, ..Default::default() }).pos;
        }
        (f.report().take, far)
    };
    let (n, far) = go(Vec3::NEG_Z * 1.5, 2.0);
    assert_eq!(n, "walk");
    assert!((far.z + 2.9).abs() < 0.3, "{far}");
    assert_eq!(go(Vec3::NEG_Z * 4.2, 1.0).0, "run");
    assert_eq!(go(Vec3::X * 1.5, 1.0).0, "right");
    assert_eq!(go(Vec3::ZERO, 1.0).0, "stand");
}
