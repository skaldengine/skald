use super::*;

const PAINTS: &str = "on_draw(function() ui:rect(0, 0, 1920, 1080, { 1, 0, 0, 1 }) end)\n";

fn painting(name: &str) -> Place {
    let p = Place::new(name);
    for scene in ["page", "room", "ring"] {
        std::fs::write(p.0.join(format!("games/t/scripts/{scene}.luau")), PAINTS).unwrap();
    }
    p
}
fn painted(e: &Engine) -> bool {
    !e.game.world.borrow().ui.items.is_empty()
}

#[test]
fn a_picture_waits_until_the_new_scene_has_painted() {
    let p = painting("first-film");
    let mut e = p.engine(Some("room"));
    frame(&mut e);
    assert!(!e.just_began() && painted(&e), "a start is no change");
    for scene in ["page", "ring", "room", "room"] {
        leave(&mut e, scene);
        assert!(e.just_began() && !painted(&e), "{scene}: the old picture stays");
        e.tick(idle()).unwrap();
        assert!(!e.just_began() && painted(&e), "{scene}: the first picture has everything");
        e.draw(None, &Eye::default()).unwrap();
    }
}
#[test]
fn a_window_keeps_the_old_picture_once_and_then_cuts() {
    let p = painting("first-window");
    let mut e = p.window();
    frame(&mut e);
    for scene in ["page", "room", "room"] {
        leave(&mut e, scene);
        assert!(e.keeps_old(true), "{scene}");
        assert!(!e.keeps_old(true), "{scene}: a scene that loads for long shows the bar");
        arrive(&mut e, |e| e.tick(idle()).unwrap());
        if !painted(&e) {
            e.tick(idle()).unwrap();
        }
        assert!(painted(&e) && !e.game.world.borrow().cut, "{scene}");
        e.draw(None, &Eye::default()).unwrap();
        assert!(e.game.world.borrow().cut, "{scene}: nothing of the old picture is mixed in");
        frame(&mut e);
        assert!(!e.game.world.borrow().cut, "{scene}");
    }
}
#[test]
fn a_change_without_a_cut_keeps_what_was_painted() {
    let p = painting("first-seam");
    let mut e = p.engine(Some("room"));
    frame(&mut e);
    e.game.eval("world:load('ring', { shift = v3(0, 0, 0) })").unwrap();
    e.tick(idle()).unwrap();
    assert_eq!(e.game.world.borrow().scene_name, "ring");
    assert!(!e.just_began() && painted(&e));
    frame(&mut e);
    assert!(painted(&e));
}
