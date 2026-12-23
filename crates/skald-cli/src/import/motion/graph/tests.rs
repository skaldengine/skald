use super::*;
use glam::Vec3;
use skald_asset::motion::{BonePose, RawTake, Skeleton, Spot, Take};

/// Eine Sekunde: `v` in Meter je Sekunde nach rechts und nach vorn, `turn` in Grad
fn take(name: &str, looped: bool, [side, ahead]: [f32; 2], turn: f32) -> Take {
    let s = Skeleton::human();
    let at = |i: usize| {
        let t = i as f32 / 30.0;
        Spot { pos: Vec3::new(side, 0.0, -ahead) * t, yaw: turn.to_radians() * t }
    };
    let raw = RawTake {
        name: name.into(),
        rate: 30.0,
        looped,
        poses: vec![BonePose::rest(&s); 31],
        way: (0..31).map(at).collect(),
        down: vec![[true; 2]; 31],
        ..Default::default()
    };
    Take::pack(&raw, &s, 0.001).unwrap()
}
fn library(all: Vec<Take>) -> Library {
    let mut l = Library::new(Skeleton::human());
    all.into_iter().for_each(|t| l.add(t));
    l
}
fn graph(all: Vec<Take>) -> (String, toml::Table) {
    let t = text("hero", &sort(&library(all))).unwrap();
    let table = t.parse().unwrap_or_else(|e| panic!("{e}\n{t}"));
    (t, table)
}
#[test]
fn walking_ahead_is_searched() {
    let all = vec![
        take("idle", true, [0.0; 2], 0.0),
        take("idle_look_around", true, [0.0; 2], 0.0),
        take("walk", true, [0.0, 1.4], 0.0),
        take("run", true, [0.0, 4.2], 0.0),
        take("slash", false, [0.0, 0.5], 0.0),
    ];
    let (text, t) = graph(all);
    let m = &t["match"]["free"];
    let names: Vec<&str> = m["motions"].as_array().unwrap().iter().filter_map(|n| n.as_str()).collect();
    assert_eq!(names, ["hero/idle", "hero/run", "hero/walk"]);
    assert_eq!(m["mirror"].as_bool(), Some(true));
    assert_eq!(t["state"]["stand"]["motion"].as_str(), Some("hero/idle"));
    assert_eq!(t["state"]["stand"]["to"][0]["state"].as_str(), Some("free"));
    assert!(text.contains("#   idle_look_around\n#   slash\n"), "{text}");
}
#[test]
fn all_directions_are_blended() {
    let all = vec![
        take("rifle_idle", true, [0.0; 2], 0.0),
        take("rifle_walk", true, [0.0, 1.4], 0.0),
        take("rifle_walk_back", true, [0.0, -1.2], 0.0),
        take("rifle_strafe_left", true, [-1.3, 0.0], 0.0),
    ];
    let (_, t) = graph(all);
    let state = t["state"].as_table().unwrap();
    assert_eq!(state.keys().collect::<Vec<_>>(), ["free"], "all are called rifle, so that is the ordinary way");
    let points = state["free"]["blend"]["motions"].as_array().unwrap();
    assert_eq!(points.len(), 5);
    let right = points.iter().find(|p| p["at"][0].as_float() == Some(1.3)).unwrap();
    assert_eq!((right["motion"].as_str(), right["mirror"].as_bool()), (Some("hero/rifle_strafe_left"), Some(true)));
}
#[test]
fn stances_get_a_number() {
    let all = vec![
        take("walk", true, [0.0, 1.4], 0.0),
        take("walk_turn_left", false, [0.0, 1.0], 80.0),
        take("crouch_idle", true, [0.0; 2], 0.0),
        take("crouch_walk", true, [0.0, 0.8], 0.0),
        take("guard_walk", true, [0.0, 1.0], 0.0),
    ];
    let (_, t) = graph(all);
    assert_eq!(t["param"].as_table().unwrap().keys().collect::<Vec<_>>(), ["crouch"], "guard has no way to stand");
    assert_eq!(t["state"]["crouch"]["to"][0]["when"].as_str(), Some("not crouch"));
    assert_eq!(t["state"]["free"]["to"][0]["state"].as_str(), Some("crouch"));
    assert_eq!(t["state"]["stand"]["rest"].as_bool(), Some(true), "nothing was recorded for standing");
}
#[test]
fn nothing_to_walk_with_is_no_graph() {
    let l = library(vec![take("idle", true, [0.0; 2], 0.0), take("soldier_attack", false, [0.0, 1.0], 0.0)]);
    let all = sort(&l);
    assert!(text("hero", &all).is_none());
    assert_eq!(all.iter().map(|o| o.kind).collect::<Vec<_>>(), [Kind::Stand, Kind::Other]);
}
#[test]
fn a_character_gets_its_moves_once() {
    let old =
        "# Me\nmodel = \"hero\"\nanims = \"hero\"   # anims/hero.toml\nidle = \"stand\"\n\n[weapon]\nmodel = \"axe\"\n";
    let new = with_moves(old, "hero").unwrap().unwrap();
    let t: toml::Table = new.parse().unwrap();
    assert_eq!((t["moves"].as_str(), t["idle"].as_str()), (Some("hero"), Some("stand")));
    assert_eq!(new.lines().position(|l| l.starts_with("moves")), Some(3));
    assert!(with_moves(&new, "hero").unwrap().is_none());
}
#[test]
fn everything_else_becomes_a_clip() {
    let dir = std::env::temp_dir().join(format!("skald-import-clips-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("anims")).unwrap();
    std::fs::write(dir.join("anims/hero.toml"), "[stand]\nkey = [{ t = 0 }]\n[slash]\nkey = [{ t = 0 }]").unwrap();
    let names = [("falling_idle", true), ("kick", false), ("slash", false), ("walk", true), ("wave", false)];
    let l = library(names.map(|(n, round)| take(n, round, [0.0, if n == "walk" { 1.4 } else { 0.0 }], 0.0)).into());
    write(&dir, "hero", &l, &["wave".to_string()].into()).unwrap();
    let t: toml::Table = std::fs::read_to_string(dir.join("anims/hero.toml")).unwrap().parse().unwrap();
    assert_eq!(t["air"]["motion"].as_str(), Some("hero/falling_idle"));
    assert_eq!(t["kick"]["motion"].as_str(), Some("hero/kick"));
    assert!(t["slash"].get("motion").is_none() && !t.contains_key("wave"), "own and deleted clips stay as they are");
    assert!(dir.join("moves/hero.toml").exists());
    std::fs::remove_dir_all(dir).ok();
}
