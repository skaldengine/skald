use super::{super::motion::BoneClip, *};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, RawTake, Skeleton, Spot, Take};

const LEN: f32 = 0.8;

/// Eine Aufnahme aus einer Regel: Haltung und Weg zur Zeit `t`
fn clip(name: &str, f: impl Fn(f32, &mut BonePose) -> Vec3) -> (String, Arc<Clip>) {
    let s = Skeleton::human();
    let n = (LEN * 30.0) as usize + 1;
    let (mut poses, mut way) = (vec![], vec![]);
    for k in 0..n {
        let mut p = BonePose::rest(&s);
        way.push(Spot { pos: f(k as f32 / 30.0, &mut p), yaw: 0.0 });
        poses.push(p);
    }
    let down = vec![[true; 2]; n];
    let r = RawTake { name: name.into(), rate: 30.0, poses, way, down, ..Default::default() };
    let b = BoneClip::new(Arc::new(Take::pack(&r, &s, 0.0005).unwrap()), Arc::new(s));
    let c = Clip { name: name.into(), looped: false, len: LEN, keys: vec![], bones: Some(b), ..Clip::empty() };
    (name.into(), Arc::new(c))
}
/// Zieht sich in `len` Sekunden gleichmäßig um `high` Meter hinauf
pub(crate) fn climber(name: &str, high: f32, len: f32) -> (String, Arc<Clip>) {
    let (name, c) = clip(name, |t, p| {
        p.root.y += high * t / LEN;
        Vec3::ZERO
    });
    // Dieselben Bilder, langsamer
    let mut b = c.bones.clone().unwrap();
    let mut t = (*b.take).clone();
    t.rate *= LEN / len;
    (b.take, b.to) = (Arc::new(t), len);
    (name, Arc::new(Clip { bones: Some(b), len, ..(*c).clone() }))
}
/// Weicht in diese Richtung aus
fn dodge(name: &str, to: Vec3) -> (String, Arc<Clip>) {
    clip(name, move |t, _| to * (t / LEN))
}
/// Der Rücken biegt sich um `bend`, die Hüfte geht um `hips`
fn blow(name: &str, bend: Vec3, hips: Vec3) -> (String, Arc<Clip>) {
    clip(name, move |t, p| {
        let w = (t / 0.3).min(1.0);
        p.rot[H::SPINE] = Quat::from_scaled_axis(bend * w);
        p.root += hips * w;
        Vec3::ZERO
    })
}
fn best(c: &ClipSet, a: &Acts, name: &str, w: &Want) -> String {
    choose(a.pool(c, name).1, w, true)[0].clip.name.clone()
}

#[test]
fn a_name_is_found_word_by_word() {
    for (clip, name, yes) in [
        ("dodge_left", "dodge", true),
        ("Heavy-Hit2_L", "hit", true),
        ("hit_from_behind", "hit_from", true),
        ("white", "hit", false),
        ("dodge", "", false),
        ("roll", "dodge_roll", false),
    ] {
        assert_eq!(says(clip, name), yes, "{clip} {name}");
    }
}
#[test]
fn the_way_decides_and_a_mirror_fills_the_gap() {
    let all = [dodge("dodge_f", Vec3::NEG_Z * 3.0), dodge("dodge_l", Vec3::NEG_X * 3.0)];
    let mut c = ClipSet(all.into());
    let want = |v: Vec3| Want { way: Some(v), ..Want::default() };
    let none = Acts::default();
    assert_eq!(best(&c, &none, "dodge", &want(Vec3::NEG_X * 2.0)), "dodge_l");
    assert_eq!(best(&c, &none, "dodge", &want(Vec3::new(-0.5, 0.0, -2.0))), "dodge_f");
    assert_eq!(best(&c, &none, "dodge", &want(Vec3::X * 2.0)), "dodge_f", "nothing goes to the right");
    let d = ActDesc { mirror: true, ..ActDesc::default() };
    let a = Acts::load(&[("dodge".to_string(), d)].into(), &mut c, true).unwrap();
    assert!(a.has("dodge") && a.holds("dodge", "dodge_l_mirrored") && c.0.len() == 4);
    assert_eq!(best(&c, &a, "dodge", &want(Vec3::X * 2.0)), "dodge_l_mirrored");
    assert_eq!(best(&c, &a, "dodge", &want(Vec3::NEG_Z * 2.0)), "dodge_f", "the original wins a tie");
    let again = Want { last: Some("dodge_f"), ..want(Vec3::NEG_Z * 2.0) };
    assert_eq!(best(&c, &a, "dodge", &again), "dodge_f_mirrored", "not the same one twice");
}
#[test]
fn a_blow_goes_where_it_pushes_and_as_high_as_it_strikes() {
    let all = [
        blow("hit_high", Vec3::X * 0.5, Vec3::ZERO),
        blow("hit_low", Vec3::X * -0.5, Vec3::Z * 0.4),
        blow("hit_side", Vec3::Z * -0.5, Vec3::ZERO),
        blow("hit_back", Vec3::X * -0.5, Vec3::ZERO),
    ];
    let c = ClipSet(all.into());
    let hit = |dir: Vec3, y: f32| {
        let push = Push { dir, at: Some(-dir * 0.12 + Vec3::Y * y), speed: 1.0 };
        best(&c, &Acts::default(), "hit", &Want { push: Some(push), ..Want::default() })
    };
    assert_eq!(hit(Vec3::Z, 1.55), "hit_high");
    assert_eq!(hit(Vec3::Z, 0.9), "hit_low");
    assert_eq!(hit(Vec3::X, 1.4), "hit_side");
    assert_eq!(hit(Vec3::NEG_Z, 1.4), "hit_back");
}
#[test]
fn it_starts_where_the_legs_already_are() {
    let swing = |t: f32, p: &mut BonePose| {
        p.rot[H::LEG[0]] = Quat::from_rotation_x(4.0 * t);
        Vec3::ZERO
    };
    let c = clip("kick", swing).1;
    let doors = c.shape(true).doors.clone();
    assert!(doors.len() == 5 && doors[0].0 == 0.0, "{}", doors.len());
    let now = |r| choose(vec![c.clone()], &Want { now: r, ..Want::default() }, true)[0].start;
    assert_eq!((now(None), now(Some(doors[0].1)), now(Some(doors[2].1))), (0.0, 0.0, doors[2].0));
}
#[test]
fn a_strike_goes_on_where_the_last_one_ended() {
    let arm = |a: f32, b: f32| {
        move |t: f32, p: &mut BonePose| {
            p.rot[H::ARM[1]] = Quat::from_rotation_y(a + (b - a) * t / LEN) * Quat::from_rotation_x(1.4);
            Vec3::ZERO
        }
    };
    let c = ClipSet([clip("slash_in", arm(-1.0, 1.0)), clip("slash_out", arm(1.0, -1.0))].into());
    let from = |n: &str| {
        let now = c.0[n].shape(true).doors[0].1;
        best(&c, &Acts::default(), "slash", &Want { now: Some(now), ..Want::default() })
    };
    assert_eq!((from("slash_in"), from("slash_out")), ("slash_in".into(), "slash_out".into()));
}
#[test]
fn an_event_that_is_missing_rules_a_clip_out() {
    let c = clip("vault", |_, _| Vec3::ZERO).1;
    let w = Want { until: Some("down"), ..Want::default() };
    assert!(choose(vec![c.clone()], &w, true).is_empty());
    let events = vec![super::super::EventDesc { t: 0.5, name: "down".into(), value: 0.0 }];
    assert_eq!(choose(vec![Arc::new(Clip { events, ..(*c).clone() })], &w, true).len(), 1);
}
#[test]
fn mistakes_are_named() {
    let mut c = ClipSet([dodge("dodge_l", Vec3::NEG_X)].into());
    let mut e =
        |n: &str, d: ActDesc, human| format!("{:#}", Acts::load(&[(n.into(), d)].into(), &mut c, human).unwrap_err());
    assert!(e("dodge", ActDesc { clips: vec!["roll*".into()], ..Default::default() }, true).contains("roll*"));
    assert!(e("hit", ActDesc::default(), true).contains("[act.hit]"));
    assert!(e("dodge", ActDesc { mirror: true, ..Default::default() }, false).contains("human"));
}
