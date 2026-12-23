use super::*;
use glam::{Quat, Vec3};

fn walk(looped: bool) -> RawTake {
    let s = Skeleton::human();
    let n = 61;
    let pose = |i: usize| {
        let a = i as f32 / (n - 1) as f32 * std::f32::consts::TAU;
        let mut p = BonePose::rest(&s);
        p.root += Vec3::new(a.sin() * 0.03, (2.0 * a).cos() * 0.02, 0.0);
        for (k, q) in p.rot.iter_mut().enumerate() {
            let axis = Vec3::new((k as f32).sin(), (k as f32 * 1.7).cos(), 0.4).normalize();
            *q = Quat::from_axis_angle(axis, (a + k as f32).sin() * if k % 5 == 0 { 0.0 } else { 1.6 });
        }
        p
    };
    // Ein Bogen: jeder Schritt gleich lang und gleich gedreht
    let step = Spot { pos: Vec3::NEG_Z * 0.05, yaw: 0.01 };
    RawTake {
        name: "walk".into(),
        rate: 30.0,
        looped,
        poses: (0..n).map(pose).collect(),
        way: std::iter::successors(Some(Spot::default()), |s| Some(s.then(step))).take(n).collect(),
        down: (0..n).map(|i| [i < 30, i >= 30]).collect(),
        ..Default::default()
    }
}

#[test]
fn packing_keeps_the_error_bound() {
    let (s, r) = (Skeleton::human(), walk(false));
    let t = Take::pack(&r, &s, 0.0003).unwrap();
    let raw = r.poses.len() * (s.len() * 16 + 12);
    assert!(t.bytes() * 3 < raw, "{} of {raw}", t.bytes());
    let (mut p, mut a, mut b, mut most) = (BonePose::default(), vec![], vec![], 0.0f32);
    for (i, want) in r.poses.iter().enumerate() {
        t.frame(i, 0.0, &mut p);
        s.places(&p, &mut a);
        s.places(want, &mut b);
        a.iter().zip(&b).for_each(|(a, b)| most = most.max(a.1.distance(b.1)));
    }
    // Entlang einer Kette von sechs Knochen darf sich der Fehler summieren
    assert!(most < 0.0018, "{most}");
}
#[test]
fn library_survives_the_disk() {
    let s = Skeleton::human();
    let mut l = Library::new(s.clone());
    l.add(Take::pack(&walk(true), &s, 0.0003).unwrap());
    let f = std::env::temp_dir().join("skald_library_test.skmo");
    l.save(&f).unwrap();
    let r = Library::load(&f).unwrap();
    let (a, b) = (l.take("walk").unwrap(), r.take("walk").unwrap());
    let (mut p, mut q) = (BonePose::default(), BonePose::default());
    for k in 0..200 {
        a.sample(k as f32 * 0.037, &mut p);
        b.sample(k as f32 * 0.037, &mut q);
        assert_eq!(p, q);
    }
    assert!(r.take("rnu").unwrap_err().to_string().contains("walk"));
}
#[test]
fn loops_keep_moving_and_feet_know_their_time() {
    let s = Skeleton::human();
    let t = Take::pack(&walk(true), &s, 0.0003).unwrap();
    // Über die Naht hinweg derselbe Weg wie mitten in der Runde
    let (a, b) = (t.travel(1.95, 2.05), t.travel(0.95, 1.05));
    assert!((a.pos - b.pos).length() < 1e-3 && (a.yaw - b.yaw).abs() < 1e-3, "{a:?} {b:?}");
    let far = t.travel(20.95, 21.05);
    assert!((far.pos - b.pos).length() < 2e-3, "{far:?}");
    assert_eq!(t.swing(0.5, 0), None);
    let (past, left) = t.swing(1.5, 0).unwrap();
    assert!((past - 0.53).abs() < 0.05 && (left - 0.5).abs() < 0.05, "{past} {left}");
}
#[test]
fn mirror_swaps_sides() {
    let s = Skeleton::human();
    let m = s.mirror();
    let p = &walk(false).poses[7];
    let (mut a, mut b) = (vec![], vec![]);
    s.places(p, &mut a);
    s.places(&p.mirrored(&m), &mut b);
    for i in 0..s.len() {
        let want = a[m[i]].1 * Vec3::new(-1.0, 1.0, 1.0);
        assert!(b[i].1.distance(want) < 1e-4, "{} {} {want}", s.names[i], b[i].1);
    }
}
