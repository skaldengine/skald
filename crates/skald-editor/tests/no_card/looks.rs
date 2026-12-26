use super::{
    Hand,
    objects::{panel, street},
    together::{LAMP, SCENE, asks, find, press, shows, state, warmer},
};
use skald_edit::{actions::Args, json};
use skald_editor::review::{Errand, Proposal};

fn set(key: &str, value: skald_edit::Value) -> skald_edit::Value {
    json!({"what": "lamp", "scene": SCENE, "key": key, "value": value})
}

#[test]
fn a_task_that_waits_is_looked_at_as_a_whole() {
    let (_place, mut h) = street("looked", &[(SCENE, LAMP)]);
    h.shell.ed.run("review.ask");
    h.frames(4);
    asks(&mut h, &warmer(), "object.set", set("light.power", json!(9)));
    asks(&mut h, &warmer(), "object.set", set("pos", json!([3, 0, 0])));
    shows(&mut h, "review");
    press(&mut h, "Review", "Preview Warmer lamps");
    assert!(h.shell.find_text("Before").is_some() && h.shell.find_text("After").is_some());
    let wanted = h.shell.ed.to_look_at().unwrap();
    assert_eq!((wanted.len(), h.shell.ed.to_look_at().is_none()), (2, true));

    h.click("Before");
    assert!(h.shell.ed.to_look_at().is_none());
    h.shell.ed.run("review.compare");
    h.frames(4);
    assert_eq!(h.shell.ed.to_look_at().unwrap().len(), 2);
    press(&mut h, "Review", "Reject p1");
    assert_eq!(h.shell.ed.to_look_at().unwrap().len(), 1);
    press(&mut h, "Review", "Reject p2");
    assert!(h.shell.ed.to_look_at().is_none());
    h.frames(4);
    assert!(h.shell.find_text("Before").is_none());
}
#[test]
fn what_lies_elsewhere_or_in_no_scene_is_not_looked_at() {
    let (_place, mut h) = street("elsewhere", &[(SCENE, LAMP), ("scenes/other.toml", LAMP)]);
    let other = json!({"what": "lamp", "scene": "scenes/other.toml", "key": "light.power", "value": 9});
    h.shell.ed.docs.p.open("scenes/other.toml").unwrap();
    asks(&mut h, &warmer(), "object.set", other);
    shows(&mut h, "review");
    press(&mut h, "Review", "Preview p1");
    assert!(h.shell.find_text("This is about the scene other").is_some());
    assert!(h.shell.find_text("After").is_none() && h.shell.ed.to_look_at().is_none());
}
#[test]
fn what_leaves_the_game_asks_alone_and_above_the_scene() {
    let (_place, mut h) = street("outside", &[(SCENE, LAMP)]);
    asks(&mut h, &warmer(), "object.set", set("light.power", json!(9)));
    let errand = Errand { words: vec!["build".into()], at: "nowhere".into() };
    let build = Proposal::new(warmer(), "errand", Args::default(), "Build the finished game".into(), vec![], false);
    h.shell.ed.review.proposals.add(build.about(vec!["writes it to dist".into()]).sent(errand));
    shows(&mut h, "review");
    let all = panel(&h, "Review");
    assert!(find(&h, "Review", "text", "writes it to dist").is_some(), "{all}");
    assert!(find(&h, "Review", "button", "Preview p2").is_none(), "{all}");
    assert!(h.shell.find_text("Claude wants to: Build the finished game").is_some());
    h.shell.ed.run("review.keep");
    h.frames(4);
    assert_eq!((state(&h, "p1"), h.shell.ed.review.proposals.due().len()), (json!("waiting"), 1));
    h.click("Refuse");
    assert_eq!(state(&h, "p2"), json!("rejected"));
    assert!(h.shell.find_text("Claude wants to").is_none());
}
