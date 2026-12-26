use super::{add, calm, play, section};
use crate::{Cause, Frame, Garbage, Line, Search, Tape, steady};

fn why(mut t: Tape, bad: Frame) -> Vec<Cause> {
    add(&mut t, bad);
    t.judge(0).expect("a stutter").causes.clone()
}
fn line(at: &'static str, ms: f32) -> Line {
    Line { at, function: "tick", ms }
}

#[test]
fn a_slow_script_is_named_with_its_line() {
    let lines = vec![line("scripts/yard.luau:12", 29.0), line("scripts/yard.luau:40", 1.0)];
    let c = why(play(60), Frame { lines, ..calm(30.0, 1.0, 1.0, 0.0) });
    assert_eq!((c[0].id, c[0].at), ("script", Some("scripts/yard.luau:12")));
    assert!(c[0].text.contains("30.0 ms, usually 1.0 ms") && c.len() == 1, "{c:?}");
}
#[test]
fn a_script_that_searches_the_whole_world_is_told_how_to_stop() {
    let searches = vec![Search { at: "scripts/foe.luau:7", call: "all", calls: 90, things: 90_000, ms: 27.0 }];
    let c = why(play(60), Frame { searches, ..calm(30.0, 1.0, 1.0, 0.0) });
    assert_eq!((c[0].id, c[0].at), ("script-search", Some("scripts/foe.luau:7")));
    assert!(c[0].text.contains("90000 things with world:all") && c[0].help.contains("wait(0.5)"), "{c:?}");
}
#[test]
fn a_quick_search_is_not_blamed_for_a_slow_script() {
    let searches = vec![Search { at: "scripts/foe.luau:7", call: "all", calls: 1, things: 90_000, ms: 0.2 }];
    let lines = vec![line("scripts/yard.luau:12", 29.0)];
    let c = why(play(60), Frame { searches, lines, ..calm(30.0, 1.0, 1.0, 0.0) });
    assert_eq!((c[0].id, c[0].at), ("script", Some("scripts/yard.luau:12")));
}
#[test]
fn garbage_is_blamed_only_when_no_line_is() {
    let garbage = Garbage { made: 0, freed: 30 << 20 };
    let spread = (0..10).map(|_| line("scripts/yard.luau:12", 3.0)).collect();
    let c = why(play(60), Frame { garbage, lines: spread, ..calm(30.0, 1.0, 1.0, 0.0) });
    assert_eq!(c[0].id, "garbage");
    let c = why(play(60), Frame { garbage, lines: vec![line("a:1", 28.0)], ..calm(30.0, 1.0, 1.0, 0.0) });
    assert_eq!(c[0].id, "script");
}
#[test]
fn compiling_shaders_is_not_blamed_on_the_picture() {
    let mut t = play(60);
    add(&mut t, calm(1.0, 1.0, 91.0, 0.0));
    let at = t.back(0).unwrap().at;
    t.event("building pipelines", "water, glass", at + 0.090, 88.0, 0);
    let c = t.judge(0).unwrap().causes.clone();
    assert_eq!(c[0].id, "shaders");
    assert!(c[0].text.ends_with("water, glass") && c[0].ms > 75.0, "{c:?}");
    assert!(c.iter().skip(1).all(|c| c.ms < 20.0), "{c:?}");
}
#[test]
fn a_model_that_arrives_in_the_middle_of_the_game_is_named() {
    let mut bad = calm(1.0, 1.0, 41.0, 0.0);
    bad.sections[4].own_ms = 1.0;
    bad.sections.push(section("arrivals", 2, 40.0, 40.0));
    let mut t = play(60);
    add(&mut t, bad);
    let at = t.back(0).unwrap().at;
    t.event("loading", "oak", at + 0.03, 90.0, 3 << 20);
    let c = t.judge(0).unwrap().causes.clone();
    assert_eq!(c[0].id, "loading");
    assert!(c[0].text.contains("oak (3.0 MB)") && c[0].help.contains("preload"), "{c:?}");
}
#[test]
fn a_change_of_scene_explains_everything() {
    let mut t = play(60);
    add(&mut t, calm(80.0, 40.0, 41.0, 0.0));
    let at = t.back(0).unwrap().at;
    t.event("changing the scene to", "cave", at + 0.03, 0.0, 0);
    let c = t.judge(0).unwrap().causes.clone();
    assert_eq!((c.len(), c[0].id), (1, "scene-change"));
}
#[test]
fn the_slow_pass_of_the_card_and_too_many_lamps_are_told_apart() {
    let mut bad = calm(1.0, 1.0, 1.0, 40.0);
    (bad.passes[1].ms, bad.card_ms) = (30.0, 34.0);
    let c = why(play(60), bad.clone());
    assert!(c[0].id == "card" && c[0].text.contains("light (rt): 30.0 ms, usually 3.0 ms"), "{c:?}");
    bad.drawn.lamps = 60;
    assert_eq!(why(play(60), bad)[0].id, "lamps");
}
#[test]
fn nobody_is_blamed_without_a_reason() {
    let mut bad = calm(1.0, 1.0, 1.0, 13.6);
    bad.ms = 60.0;
    assert_eq!(why(play(60), bad)[0].id, "outside");
    assert_eq!(why(play(60), calm(1.0, 1.0, 1.0, 50.0))[0].id, "waiting");
}
#[test]
fn what_is_always_slow_is_found_without_a_stutter() {
    let mut f = calm(12.0, 1.0, 5.0, 0.0);
    f.searches = vec![Search { at: "scripts/foe.luau:7", call: "near", calls: 30, things: 30_000, ms: 8.0 }];
    f.lines = vec![line("scripts/foe.luau:7", 9.0), line("scripts/yard.luau:3", 3.0)];
    f.garbage.made = 900 << 10;
    f.card_ms = 21.0;
    let all = vec![f; 30];
    let c = steady(all.iter(), 16.7);
    let ids: Vec<_> = c.iter().map(|c| c.id).collect();
    assert_eq!(ids, ["search-every-frame", "garbage-every-frame", "processor-always", "card-always"]);
    assert_eq!((c[2].at, c[0].at), (Some("scripts/foe.luau:7"), Some("scripts/foe.luau:7")));
    assert!(steady([].iter(), 16.7).is_empty());
    let good = vec![calm(1.0, 1.0, 1.0, 13.6); 30];
    assert!(steady(good.iter(), 16.7).is_empty());
}
