use super::*;
use crate::{Paper, Player, Sheet, SheetDesc};

/// Ein Rumpf mit einem Bein aus zwei Teilen und einem Zopf
const TEXT: &str = r#"
[bone.body]
at = [0, 20]
to = [0, 30]
[bone.thigh]
on = "body"
at = [0, 20]
[bone.shin]
on = "thigh"
at = [0, 10]
to = [0, 0]
[bone.braid]
on = "body"
at = [0, 30]
to = [0, 22]
loose = 0.8
[bone.foot]
at = [0, 0]
[part.body]
rect = [0, 0, 8, 10]
pin = [4, 10]
order = 1
[part.shin]
rect = [8, 0, 4, 10]
[part.boot]
bone = "shin"
rect = [12, 0, 4, 4]
hidden = true
[reach.leg]
bones = ["thigh", "shin"]
[motion.idle]
secs = 1
[motion.lean]
secs = 1
blend = 0.2
turn.body = [[0, 90]]
show.shin = [[0, "boot"], [0.5, ""]]
[motion.wave]
over = true
once = true
secs = 0.5
blend = 0.1
turn.shin = [[0, 45]]
"#;
fn sheet(text: &str) -> Result<Sheet> {
    let d: SheetDesc = toml::from_str(text).unwrap();
    Sheet::build("a", &d, [Some(Paper::new(16, 10)), None, None], None)
}
const HERE: [Vec2; 3] = [Vec2::ZERO, Vec2::X, Vec2::Y];
fn near(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 0.02
}
#[test]
fn standing_still_everything_lies_as_written() {
    let s = sheet(TEXT).unwrap();
    let p = s.puppet.as_ref().unwrap();
    assert_eq!((s.size, s.foot), ([8.0, 30.0], [4.0, 30.0]));
    let (r, all) = (Rig::new(p), Player::new(s.start));
    let at = r.places(p, &all, &s.clips);
    assert!(p.bones.iter().zip(&at).all(|(b, a)| near(b.at, a.at)));
    // Hinten zuerst, und ein Knochen weiß ohne ein Wort, wo er endet
    assert_eq!(p.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["boot", "shin", "body"]);
    assert_eq!(p.bones[p.bone("thigh").unwrap()].to, Vec2::new(0.0, 10.0));
}
#[test]
fn what_hangs_on_a_bone_turns_with_it() {
    let s = sheet(TEXT).unwrap();
    let p = s.puppet.as_ref().unwrap();
    let (mut r, mut now) = (Rig::new(p), Player::new(s.start));
    let lean = s.clip("lean").unwrap();
    r.turn_over(p, &now, &s.clips, lean);
    now.play(lean, false);
    let end = |r: &Rig, now: &Player| r.places(p, now, &s.clips)[p.bone("braid").unwrap()].at;
    assert!(near(end(&r, &now), Vec2::new(0.0, 30.0)), "the change is soft");
    r.step(p, &now, &s.clips, HERE, 0.5, |_, _| {});
    assert!(near(end(&r, &now), Vec2::new(-10.0, 20.0)), "{}", end(&r, &now));
}
#[test]
fn a_leg_reaches_its_goal_and_bends_forward() {
    let s = sheet(TEXT).unwrap();
    let p = s.puppet.as_ref().unwrap();
    let (mut r, now) = (Rig::new(p), Player::new(s.start));
    let shin = p.bone("shin").unwrap();
    for (goal, end) in [(Vec2::new(4.0, 6.0), None), (Vec2::new(0.0, -50.0), Some(Vec2::ZERO))] {
        r.targets[0] = Some(goal);
        r.step(p, &now, &s.clips, HERE, 0.1, |_, _| {});
        let all = r.places(p, &now, &s.clips);
        let foot = p.end(shin, &all);
        assert!(near(foot, end.unwrap_or(goal)), "{foot} instead of {goal}");
        assert!(end.is_some() || all[shin].at.x > 2.0, "the knee points forward: {}", all[shin].at);
    }
    // Gespiegelt und halb so groß geht es an dieselbe Stelle der Welt
    r.targets[0] = Some(Vec2::new(-2.0, 3.0));
    r.step(p, &now, &s.clips, [Vec2::ZERO, Vec2::X * -0.5, Vec2::Y * 0.5], 0.1, |_, _| {});
    assert!(near(p.end(shin, &r.places(p, &now, &s.clips)), Vec2::new(4.0, 6.0)));
}
#[test]
fn a_motion_on_top_comes_and_goes_and_tells_its_end() {
    let s = sheet(TEXT).unwrap();
    let p = s.puppet.as_ref().unwrap();
    let (mut r, now, mut told) = (Rig::new(p), Player::new(s.start), vec![]);
    r.play_over(s.clip("wave"), false);
    let mut most = 0.0f32;
    for _ in 0..40 {
        r.step(p, &now, &s.clips, HERE, 0.02, |a, b| told.push(format!("{a}:{b}")));
        most = most.max(p.end(p.bone("shin").unwrap(), &r.places(p, &now, &s.clips)).x);
    }
    assert!((most - 10.0 * 0.5f32.sqrt()).abs() < 0.05, "{most}");
    assert_eq!(told, ["wave:end"]);
    assert!(r.over.is_none());
}
#[test]
fn hair_lags_behind_and_comes_to_rest() {
    let s = sheet(TEXT).unwrap();
    let p = s.puppet.as_ref().unwrap();
    let (mut r, now, dt) = (Rig::new(p), Player::new(s.start), 1.0 / 60.0);
    let tip = |r: &Rig| p.end(p.bone("braid").unwrap(), &r.places(p, &now, &s.clips)).x;
    let go = |r: &mut Rig, n: i32, from: f32, vel: f32| {
        for i in 1..=n {
            let at = Vec2::X * (from + vel * dt * i as f32);
            r.step(p, &now, &s.clips, [at, Vec2::X * 0.05, Vec2::Y * 0.05], dt, |_, _| {});
        }
    };
    go(&mut r, 10, 0.0, 0.0);
    assert!(tip(&r).abs() < 0.01);
    go(&mut r, 60, 0.0, 6.0);
    assert!(tip(&r) < -0.5, "running to the right it flies to the left: {}", tip(&r));
    go(&mut r, 400, 6.0, 0.0);
    assert!(tip(&r).abs() < 0.05, "{}", tip(&r));
}
#[test]
fn parts_change_with_the_motion_and_by_hand() {
    let s = sheet(TEXT).unwrap();
    let p = s.puppet.as_ref().unwrap();
    let (mut r, mut now) = (Rig::new(p), Player::new(s.start));
    let (shin, boot) = (p.part("shin").unwrap(), p.part("boot").unwrap());
    let see = |r: &Rig, now: &Player, i| r.shown(p, i, now, &s.clips);
    assert_eq!([see(&r, &now, shin), see(&r, &now, boot)], [Some(shin), None]);
    now.play(s.clip("lean").unwrap(), false);
    assert_eq!(see(&r, &now, shin), Some(boot));
    now.step(&s.clips, 0.6, |_, _| {});
    assert_eq!(see(&r, &now, shin), None);
    r.worn[shin] = Some(Some(shin));
    assert_eq!(see(&r, &now, shin), Some(shin));
}
#[test]
fn what_a_script_changed_has_names() {
    let s = sheet(TEXT).unwrap();
    let p = s.puppet.as_ref().unwrap();
    let mut r = Rig::new(p);
    assert!(r.marks(p, &s.clips).is_empty());
    r.add[p.bone("shin").unwrap()] = 0.5;
    r.targets[0] = Some(Vec2::new(1.0, 2.0));
    r.worn[p.part("shin").unwrap()] = Some(None);
    r.play_over(s.clip("wave"), false);
    let m = r.marks(p, &s.clips);
    assert!(m.over.is_empty(), "a motion that ends by itself is not worth keeping");
    let text = serde_json::to_string(&m).unwrap();
    let mut new = Rig::new(p);
    new.worn[0] = Some(None);
    new.set_marks(p, &s.clips, &serde_json::from_str(&text).unwrap());
    assert_eq!(new.marks(p, &s.clips), m, "{text}");
    // Was es nicht mehr gibt, fällt weg
    new.set_marks(p, &s.clips, &serde_json::from_str(r#"{"turn":{"tail":3},"part":{"shin":"hoof"}}"#).unwrap());
    assert!(new.marks(p, &s.clips).is_empty());
}
#[test]
fn mistakes_are_named() {
    let bad = |from: &str, to: &str| format!("{:#}", sheet(&TEXT.replace(from, to)).unwrap_err());
    assert!(bad("on = \"thigh\"", "on = \"knee\"").contains("no bone 'knee'"));
    assert!(bad("[bone.body]\n", "[bone.body]\non = \"shin\"\n").contains("in a circle"));
    assert!(bad("rect = [8, 0, 4, 10]", "rect = [8, 0, 40, 10]").contains("beyond the picture"));
    assert!(bad("rect = [8, 0, 4, 10]", "").contains("rect is missing"));
    assert!(bad("\"thigh\", \"shin\"", "\"body\", \"shin\"").contains("has to hang on the first"));
    assert!(bad("[motion.idle]", "[motion.idle]\nnext = \"wave\"").contains("over = true"));
}
