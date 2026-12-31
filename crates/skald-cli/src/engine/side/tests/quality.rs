use super::*;
use crate::session::Session;

const PRESET: &str = "graphics.preset";

fn started(p: &Place) -> Session {
    let mut s = Session::new(p.window());
    s.choose_by_itself();
    s.follow_quality(false).unwrap();
    frame(&mut s.e);
    s
}
fn quality(s: &Session) -> (String, bool) {
    let w = s.e.game.world.borrow();
    (w.desk.settings.get(PRESET).text().into(), w.desk.settings.chosen(PRESET))
}
fn is(s: &Session, preset: &str, settled: bool) {
    assert_eq!(quality(s), (preset.into(), settled));
}
fn go(s: &mut Session, scene: &str) {
    leave(&mut s.e, scene);
    let before = quality(s);
    s.e.draw(None, &Eye::default()).unwrap();
    let waits = s.e.is_waiting();
    assert!(waits || scene != "ring");
    if waits {
        s.follow_quality(false).unwrap();
        assert_eq!(quality(s), before, "the waiting picture says nothing about the card");
    }
    arrive(&mut s.e, frame);
    s.follow_quality(false).unwrap();
}

#[test]
fn a_flat_menu_does_not_decide_the_quality() {
    let p = Place::new("menu-quality");
    let mut s = started(&p);
    is(&s, "high", false);
    go(&mut s, "page");
    is(&s, "high", false);
    go(&mut s, "ring");
    is(&s, "high", true);
    s.e.game.eval("settings:detect()").unwrap();
    s.follow_quality(true).unwrap();
    is(&s, "high", true);
    s.follow_quality(false).unwrap();
    is(&s, "ultra", true);
}
#[test]
fn what_the_player_chose_in_the_menu_stays() {
    let p = Place::new("own-quality");
    let mut s = started(&p);
    s.e.choose(&["graphics.preset=low".into()]).unwrap();
    go(&mut s, "room");
    is(&s, "low", true);

    let mut s = started(&p);
    s.e.choose(&["graphics.shadows=low".into()]).unwrap();
    go(&mut s, "room");
    is(&s, "custom", true);
    let w = s.e.game.world.borrow();
    assert_eq!((w.desk.settings.base(), w.desk.settings.get("graphics.shadows").text()), ("high", "low"));
}
#[test]
fn a_value_named_for_a_film_counts_also_if_it_is_the_default_of_the_game() {
    let p = Place::new("named-value");
    std::fs::write(p.0.join("games/t/settings.toml"), "[defaults]\n\"picture.motion_blur\" = 50\n").unwrap();
    let mut e = p.engine(None);
    e.wear("high", &[]).unwrap();
    assert_eq!(e.r.look.motion_blur, 0.0);
    for (told, seen) in [("50", 0.5), ("51", 0.5), ("55", 0.55), ("0", 0.0)] {
        e.wear("high", &[format!("picture.motion_blur={told}")]).unwrap();
        assert_eq!(e.r.look.motion_blur, seen, "{told}");
    }
}
#[test]
fn a_value_named_at_the_start_stays_when_the_card_is_measured() {
    let p = Place::new("named-start");
    let mut s = started(&p);
    s.e.choose(&["graphics.shadows=high".into()]).unwrap();
    go(&mut s, "room");
    assert!(s.e.game.world.borrow().desk.settings.chosen("graphics.shadows"));
}
#[test]
fn what_the_game_chose_stays() {
    let p = Place::new("game-quality");
    std::fs::write(p.0.join("games/t/settings.toml"), "[defaults]\n\"graphics.preset\" = \"medium\"\n").unwrap();
    let mut s = started(&p);
    go(&mut s, "room");
    is(&s, "medium", false);
}
#[test]
fn measuring_in_a_flat_menu_waits_for_the_next_scene_in_3d() {
    let p = Place::new("asked-quality");
    let mut s = started(&p);
    s.e.choose(&["graphics.preset=low".into()]).unwrap();
    s.e.game.eval("settings:detect()").unwrap();
    s.follow_quality(false).unwrap();
    s.e.game.eval("assert(not settings:stats().measuring)").unwrap();
    is(&s, "high", false);
    go(&mut s, "room");
    is(&s, "high", true);
}
