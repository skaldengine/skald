use super::*;
use crate::anim::{Clip, Rig, animator::Input};
use skald_asset::{Bone, motion::Skeleton};

const DT: f32 = 1.0 / 60.0;

fn figure() -> Animator {
    let s = Skeleton::human();
    let bone = |i: usize| Bone { name: s.names[i].clone(), parent: s.parent[i], pos: s.offset[i], rot: Quat::IDENTITY };
    let bones: Vec<_> = (0..s.len()).map(bone).collect();
    let mut a = Animator::new(Arc::new(Rig::new(&bones).unwrap()), Arc::new(Clip::empty()));
    let rest = s.rest();
    a.global.iter_mut().zip(rest).for_each(|(g, p)| *g = (Quat::IDENTITY, p));
    (a.fresh, a.life.room) = (false, 1.0);
    a
}
/// Ein Bild mit diesem Weg. Gibt die Haltung zurück, die aus der Ruhelage wird
fn go(a: &mut Animator, vel: Vec3, face: Option<f32>, stands: [bool; 2]) -> (BonePose, Posture) {
    let rig = a.rig.clone();
    let mut i = Input { scale: 1.0, vel, ..Input::default() };
    i.go.face = face;
    let f = Frame { rig: &rig, i: &i, dt: DT, ground: &|_, _| (0.0, Vec3::Y), probe: None, u: 1.0, ry: Quat::IDENTITY };
    let mut p = BonePose::rest(&Skeleton::human());
    let now = a.live(&f, &Beat { stands, own: 0.0, looks: false });
    now.lay(&mut p);
    (p, now)
}
/// Wohin der Scheitel und wohin der Blick zeigt
fn head(p: &BonePose) -> (Vec3, Vec3) {
    let q = [H::HIPS, H::SPINE, H::CHEST, H::NECK, H::HEAD].iter().fold(Quat::IDENTITY, |q, b| q * p.rot[*b]);
    (q * Vec3::Y, q * Vec3::NEG_Z)
}
fn chest(p: &BonePose) -> Vec3 {
    p.rot[H::HIPS] * p.rot[H::SPINE] * p.rot[H::CHEST] * Vec3::Y
}

#[test]
fn nothing_happens_while_standing() {
    let mut a = figure();
    for _ in 0..30 {
        let (p, now) = go(&mut a, Vec3::ZERO, None, [true; 2]);
        assert!(now.root == Vec3::ZERO && p.rot.iter().all(|q| q.angle_between(Quat::IDENTITY) < 1e-3));
    }
    assert!(a.life.calm() && a.life.brisk() == 0.0 && a.life.lift() == 1.0);
}
#[test]
fn a_stop_goes_into_the_knees_and_swings_out() {
    let mut a = figure();
    let mut low = [0.0f32; 2];
    let mut bow = 0.0f32;
    for k in 0..240 {
        // Aus dem Lauf in einer Viertelsekunde zum Stehen
        let v = if k < 60 { 5.0 } else { (5.0 - (k - 60) as f32 * 0.33).max(0.0) };
        a.fresh = k == 0;
        let (p, now) = go(&mut a, Vec3::NEG_Z * v, None, [true; 2]);
        low[(k >= 60) as usize] = low[(k >= 60) as usize].min(now.root.y);
        bow = bow.min(chest(&p).z);
        if k == 239 {
            assert!(now.root.length() < 1e-3 && chest(&p).z.abs() < 2e-3, "{} {}", now.root, chest(&p));
        }
    }
    assert!(low[0] > -0.005 && low[1] < -0.03 && low[1] > -0.12, "{low:?}");
    assert!(bow < -0.04, "the trunk wants to go on: {bow}");
}
#[test]
fn from_far_away_nobody_sees_it_and_coming_closer_does_not_jump() {
    let mut a = figure();
    let rig = a.rig.clone();
    let mut last = Posture::default();
    for k in 0..240 {
        // Läuft im Zickzack und will immer woandershin schauen, während die Kamera näher kommt
        let s = (k as f32 * 0.05).sin();
        let coarse = (1.5 - k as f32 / 120.0).clamp(0.0, 1.0);
        let mut i = Input { scale: 1.0, vel: Vec3::new(3.0 * s, 0.0, -3.0), coarse, ..Input::default() };
        i.go.face = Some(80.0 * s);
        let ry = Quat::IDENTITY;
        let f = Frame { rig: &rig, i: &i, dt: DT, ground: &|_, _| (0.0, Vec3::Y), probe: None, u: 1.0, ry };
        let now = a.live(&f, &Beat { stands: [true; 2], own: 0.0, looks: false });
        if coarse >= 1.0 {
            assert!(now.root == Vec3::ZERO && now.turn == [Vec3::ZERO; 8]);
        }
        for (x, y) in now.turn.iter().zip(&last.turn) {
            assert!(x.distance(*y) < 0.08, "{k}: {x} {y}");
        }
        assert!(now.root.distance(last.root) < 0.006, "{k}: {} {}", now.root, last.root);
        last = now;
    }
    assert!(last.turn[HEAD].y.abs() > 0.02);
}
#[test]
fn the_head_turns_first() {
    let mut a = figure();
    let mut p = BonePose::default();
    for _ in 0..12 {
        // Links ist +90 Grad, also −x
        p = go(&mut a, Vec3::ZERO, Some(90.0), [true; 2]).0;
    }
    let (gaze, front) = (head(&p).1, p.rot[H::SPINE] * p.rot[H::CHEST] * Vec3::NEG_Z);
    assert!(gaze.x < -0.4 && front.x < -0.02 && front.x > gaze.x, "{gaze} {front}");
    a.life.desc.lead = 0.0;
    p = go(&mut a, Vec3::ZERO, Some(90.0), [true; 2]).0;
    assert!(head(&p).1.x.abs() < 1e-3);
}
#[test]
fn strain_shows_and_heals() {
    let pose = |set: &dyn Fn(&mut Strain), stands| {
        let mut a = figure();
        set(&mut a.life.strain);
        let mut out = Default::default();
        for _ in 0..90 {
            out = go(&mut a, Vec3::NEG_Z * 1.4, None, stands);
        }
        (out, a)
    };
    let ((p, now), a) = pose(&|s| s.load = 0.4, [true; 2]);
    assert!(chest(&p).z < -0.12 && now.root.y < -0.01 && a.life.brisk() > 0.05, "{} {}", chest(&p), now.root);
    let ((p, _), _) = pose(&|s| (s.load, s.side) = (0.3, 1.0), [true; 2]);
    assert!(chest(&p).x < -0.03, "away from the bucket: {}", chest(&p));
    // Hinken: auf dem wunden Bein kurz und mit dem Rumpf darüber, auf dem gesunden nicht
    let lame = |s: &mut Strain| s.set_sore(Area::Leg(1), 0.8);
    let ((p, _), a) = pose(&lame, [false, true]);
    assert!(chest(&p).x > 0.05 && a.life.brisk() > 0.3 && a.life.even() == 0.0, "{}", chest(&p));
    let (_, mut a) = pose(&lame, [true, false]);
    assert_eq!(a.life.brisk(), 0.0);
    assert!(!a.life.calm());
    a.life.strain.clear();
    for _ in 0..120 {
        go(&mut a, Vec3::ZERO, None, [true; 2]);
    }
    assert!(a.life.calm() && a.life.now.root.length() < 1e-3);
}
#[test]
fn a_blow_moves_what_it_hits() {
    let hit = |bone: &str, by: Vec3, dir: Vec3| {
        let mut a = figure();
        let at = a.bone_pos(bone).unwrap() + by;
        a.flinch_at(dir * 5.0, at);
        let mut far = (BonePose::default(), Posture::default());
        for _ in 0..5 {
            far = go(&mut a, Vec3::ZERO, None, [true; 2]);
        }
        for _ in 0..180 {
            go(&mut a, Vec3::ZERO, None, [true; 2]);
        }
        assert!(a.life.jolt.rests(), "it never ends");
        far
    };
    let back = Vec3::Z;
    let (p, _) = hit("head", Vec3::new(0.0, 0.08, -0.1), back);
    assert!(head(&p).0.z > 0.12 && head(&p).0.z > 2.0 * chest(&p).z, "{} {}", head(&p).0, chest(&p));
    let (p, now) = hit("spine", Vec3::new(0.0, 0.05, -0.14), back);
    assert!(chest(&p).z < -0.05 && now.root.z > 0.01, "folds over the fist: {} {}", chest(&p), now.root);
    // An der rechten Schulter dreht es sie nach rechts herum
    let (p, _) = hit("chest", Vec3::new(0.15, 0.12, -0.05), back);
    assert!((p.rot[H::SPINE] * p.rot[H::CHEST] * Vec3::NEG_Z).x > 0.03);
    let (p, now) = hit("shin_l", Vec3::ZERO, back);
    assert!(now.root.y < -0.03 && chest(&p).x < -0.02, "{} {}", now.root, chest(&p));
}
#[test]
fn every_place_has_its_part() {
    let a = figure();
    let of = |n: &str| a.rig.area(a.rig.bone(n).unwrap()).unwrap();
    assert_eq!(
        [of("fingers_l"), of("toe_r"), of("neck"), of("hips")],
        [Area::Arm(0), Area::Leg(1), Area::Head, Area::Belly]
    );
    let at = |n: &str, by: Vec3| a.struck(a.bone_pos(n).unwrap() + by);
    assert_eq!(at("shin_r", Vec3::Z * 0.06), Area::Leg(1));
    assert_eq!(at("fore_l", Vec3::NEG_X * 0.05), Area::Arm(0));
    assert_eq!(at("chest", Vec3::new(0.0, 0.1, -0.15)), Area::Chest);
    assert_eq!(at("head", Vec3::Y * 0.1), Area::Head);
    assert!(Area::ALL.iter().enumerate().all(|(i, a)| a.index() == i));
}
#[test]
fn kneeling_puts_one_knee_down_and_stands_up_again() {
    for k in 0..2 {
        let c = kneel(k);
        let (low, end) = (c.sample(0.42).0, c.sample(c.len).0);
        assert!(low.hips.y < -0.4 && low.foot[k].z > 0.3 && low.foot[1 - k].z < -0.2, "{:?}", low.foot);
        assert!(end.hips.y > -0.05 && end.exact == 0.0);
        let mut a = figure();
        assert!(!a.kneels());
        a.play(c, 0.1, 1.0, 0.0, false);
        assert!(a.kneels());
    }
}
#[test]
fn uneven_ground_makes_careful() {
    let mut a = figure();
    let rig = a.rig.clone();
    let i = Input { scale: 1.0, vel: Vec3::NEG_Z * 1.4, ..Input::default() };
    let f = Frame { rig: &rig, i: &i, dt: DT, ground: &|_, _| (0.0, Vec3::Y), probe: None, u: 1.0, ry: Quat::IDENTITY };
    let foot = |y: f32| Foot::placed(Vec3::new(0.1, y, -0.2), y, Quat::IDENTITY);
    let walk = |a: &mut Animator, y: f32| {
        for k in 0..8 {
            let up = if k % 2 == 0 { y } else { -y };
            a.feel_ground(&f, &[foot(up); 2], [k % 2 == 0, k % 2 == 1]);
        }
    };
    walk(&mut a, 0.01);
    assert!(a.life.lift() == 1.0 && a.life.calm());
    walk(&mut a, 0.10);
    assert!(a.life.lift() > 1.3 && a.life.brisk() > 0.05 && !a.life.calm());
    a.life.desc.uneven = 0.0;
    assert_eq!((a.life.lift(), a.life.brisk()), (1.0, 0.0));
}
