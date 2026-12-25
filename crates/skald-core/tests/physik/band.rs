//! Zerbrochenes und Weiches in der Aufnahme und zwischen zwei Schritten.
use super::hilfe::Yard;
use glam::Vec3;

const SCENE: &str = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\n\
                     collider = { shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }\n\
                     [[cloth]]\nname = \"sack\"\nmodel = \"sack\"\npos = [6, 0.8, 0]\n";

fn sack(y: &Yard) -> Vec<Vec3> {
    y.g.world.borrow().cloths.list.values().next().unwrap().p.clone()
}
fn stones(y: &Yard) -> Vec<Vec3> {
    y.g.world.borrow().wrecks.list.values().flat_map(|w| w.places()).collect()
}
#[test]
fn the_tape_shows_a_wall_whole_before_it_breaks_and_in_pieces_after() {
    let mut y = Yard::new("tape", SCENE);
    y.eval("tape:keep(12)");
    y.run(0.4);
    let hung = sack(&y);
    y.run(0.6);
    y.eval("world:blast{ pos = v3(0, 1, 1), power = 9000, radius = 4 }");
    y.run(0.5);
    let (then, bytes) = (stones(&y), y.num("tape.bytes"));
    assert!(!then.is_empty() && bytes > 0.0);
    y.run(1.5);
    let (now, lies) = (stones(&y), sack(&y));
    // 2,6 s zurück: Die Mauer steht noch, der Sack fällt gerade
    y.g.world.borrow_mut().play_tape(2.6, 1.0, vec![], vec![]);
    y.g.world.borrow_mut().reel_in();
    assert!(stones(&y).is_empty(), "the wall is broken too early");
    let far = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    assert!(far(&sack(&y), &hung) < 0.12, "the sack is {} m off", far(&sack(&y), &hung));
    y.g.world.borrow_mut().reel_out();
    assert!(stones(&y) == now && sack(&y) == lies, "the present is not back");
    y.g.world.borrow_mut().play_tape(1.5, 1.0, vec![], vec![]);
    y.g.world.borrow_mut().reel_in();
    let shown = stones(&y);
    assert_eq!(shown.len(), then.len());
    assert!(far(&shown, &then) < 0.3, "a piece is {} m off", far(&shown, &then));
    y.g.world.borrow_mut().reel_out();
}
/// Scheitert das Zeichnen, kommt niemand mehr dazu, die Aufnahme wegzunehmen
#[test]
fn a_step_after_a_failed_picture_goes_on_from_the_present() {
    let mut y = Yard::new("tape_failed", SCENE);
    y.eval("tape:keep(12)");
    y.run(0.5);
    y.eval("world:blast{ pos = v3(0, 1, 1), power = 9000, radius = 4 }");
    y.run(1.5);
    assert!(!stones(&y).is_empty());
    y.g.world.borrow_mut().play_tape(1.8, 1.0, vec![], vec![]);
    y.g.world.borrow_mut().reel_in();
    assert!(stones(&y).is_empty(), "the wall is broken too early");
    y.run(0.1);
    assert!(!stones(&y).is_empty(), "the game went on in the past");
}
#[test]
fn pieces_and_soft_bodies_are_shown_between_two_steps() {
    let mut y = Yard::new("between", SCENE);
    y.run(0.1);
    y.eval("world:blast{ pos = v3(0, 1, 1), power = 9000, radius = 4 }");
    y.run(0.2);
    let before = y.g.world.borrow().moment();
    let (a, sack_a) = (stones(&y), sack(&y));
    y.run(1.0 / 60.0);
    let (b, sack_b) = (stones(&y), sack(&y));
    let mut shown = y.g.world.borrow_mut().glide(&before, 0.5, None);
    let mid = |x: &[Vec3], a: &[Vec3], b: &[Vec3]| {
        x.iter().zip(a.iter().zip(b)).map(|(x, (a, b))| x.distance((*a + *b) * 0.5)).fold(0.0, f32::max)
    };
    assert!(a != b && mid(&stones(&y), &a, &b) < 0.03 && mid(&sack(&y), &sack_a, &sack_b) < 1e-4);
    y.g.world.borrow_mut().settle_glide(&mut shown);
    assert!(stones(&y) == b && sack(&y) == sack_b, "the truth is not back");
}
#[test]
fn a_game_that_goes_back_forgets_what_it_recorded_since() {
    let mut y = Yard::new("undo", SCENE);
    y.eval("tape:keep(12)");
    y.run(0.4);
    y.g.world.borrow_mut().begin_round();
    let kept = y.g.world.borrow().keep();
    let bytes = y.num("tape.bytes");
    y.eval("world:blast{ pos = v3(0, 1, 1), power = 9000, radius = 4 }");
    y.run(0.5);
    assert!(y.num("tape.bytes") > bytes);
    y.g.world.borrow_mut().go_back(&kept);
    assert_eq!(y.num("tape.bytes"), bytes);
}

/// Todeskamera: Wen das Opfer nicht sehen darf, der fehlt samt seiner Waffe, und wohin der Schütze sah, ist bekannt
#[test]
fn some_can_be_left_out_of_the_tape() {
    let two = "[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\n\
               [[entity]]\nname = \"other\"\ncharacter = \"mensch\"\npos = [3, 0, 0]\n";
    let mut y = Yard::new("tape_hide", two);
    y.eval(
        "tape:keep(12)\n\
         other = world:find('other')\n\
         gun = world:spawn({ model = 'jar', pos = { 0, 0, 0 } })\n\
         gun:attach(other, 'hand_r')\n\
         aims, shooter = require('skald/match/aims'), require('skald/shooter')\n\
         shooter.quiet = true\n\
         p = { e = held, alive = true, s = shooter.new(held, {}) }\n\
         go(function() while true do p.s.s.yaw = time.now * 90; aims.note({ p }); wait(0.001) end end)",
    );
    y.run(1.5);
    y.eval("tape:play({ ago = 1, secs = 0.8, hide = { other } })");
    y.run(0.1);
    y.g.world.borrow_mut().reel_in();
    assert_eq!(y.eval("return held.visible, other.visible, gun.visible"), "true false false");
    y.g.world.borrow_mut().reel_out();
    assert_eq!(y.eval("return other.visible, gun.visible"), "true true");
    // Vor einer halben Sekunde: 45 Grad weiter hinten als jetzt
    let off = y.num("(function() local _, d = aims.read(p, 0.5) return wrap(yaw_to(v3(), d) - time.now * 90) end)()");
    assert!((-52.0..-38.0).contains(&off), "{off}");
}
/// So viele Krüge sind zu sehen
fn jars(y: &Yard) -> usize {
    y.g.world.borrow().entities.iter().filter(|e| e.model == "jar" && e.visible).count()
}
#[test]
fn what_only_stood_there_is_on_the_tape_after_it_was_taken() {
    let two = "[[entity]]\nname = \"pot\"\nmodel = \"jar\"\n\
               [[entity]]\nname = \"cup\"\nmodel = \"jar\"\npos = [2, 0, 0]\n";
    let mut y = Yard::new("tape_gone", two);
    y.eval("tape:keep(12)");
    y.run(1.0);
    y.eval("world:find('pot'):remove() world:find('cup').visible = false");
    y.run(0.5);
    assert_eq!(jars(&y), 0);
    for (ago, count) in [(1.0, 2), (0.2, 0)] {
        y.g.world.borrow_mut().play_tape(ago, 1.0, vec![], vec![]);
        y.g.world.borrow_mut().reel_in();
        assert_eq!(jars(&y), count, "{ago} s ago");
        y.g.world.borrow_mut().reel_out();
    }
    assert_eq!(jars(&y), 0);
}
fn shown(y: &Yard, ago: f32, hide: Vec<u32>) -> usize {
    y.g.world.borrow_mut().play_tape(ago, 1.0, vec![], hide);
    y.g.world.borrow_mut().reel_in();
    let count = jars(y);
    y.g.world.borrow_mut().reel_out();
    count
}
#[test]
fn what_hung_below_somebody_hidden_is_hidden_also_after_it_is_gone() {
    let one = "[[entity]]\nname = \"other\"\ncharacter = \"mensch\"\n";
    let mut y = Yard::new("tape_below", one);
    y.eval(
        "tape:keep(12) other = world:find('other')\n\
         gun = world:spawn({ model = 'jar', pos = { 0, 0, 0 } }) gun:attach(other, 'hand_r')\n\
         scope = world:spawn({ model = 'jar', pos = { 0, 0, 0 } }) scope:attach(gun)",
    );
    y.run(1.0);
    y.eval("gun:remove() if scope.alive then scope:remove() end");
    y.run(0.5);
    let other = y.g.world.borrow().find("other").unwrap();
    assert_eq!((jars(&y), shown(&y, 1.0, vec![]), shown(&y, 1.0, vec![other])), (0, 2, 0));
}
#[test]
fn the_tape_shows_everything_as_it_hung_then() {
    let two = "[[entity]]\nname = \"pot\"\nmodel = \"jar\"\n\
               [[entity]]\nname = \"cup\"\nmodel = \"jar\"\npos = [2, 0, 0]\nvisible = false\n\
               [[entity]]\nname = \"off\"\nmodel = \"jar\"\npos = [4, 0, 0]\n";
    let mut y = Yard::new("tape_tree", two);
    let id = |y: &Yard, name: &str| y.g.world.borrow().find(name).unwrap();
    let (pot, cup, off) = (id(&y, "pot"), id(&y, "cup"), id(&y, "off"));
    y.g.world.borrow_mut().activate(off, false).unwrap();
    y.run(0.1);
    y.eval("tape:keep(12)");
    y.run(1.0);
    y.eval("world:find('cup').visible = true");
    y.g.world.borrow_mut().hang_in_place(pot, Some(cup)).unwrap();
    y.run(0.5);
    assert_eq!((shown(&y, 1.0, vec![]), shown(&y, 0.2, vec![])), (1, 2));
    let w = y.g.world.borrow();
    assert!(w.get(off).unwrap().is_off() && w.get(pot).unwrap().is_child(), "the present is not back");
}
#[test]
fn the_tape_shows_cracks_only_while_they_were_there() {
    let mut y = Yard::new("tape_crack", SCENE);
    y.eval("tape:keep(12)");
    y.run(0.3);
    y.eval(
        "go(function() for k = 1, 60 do world:find('wall'):smash(v3(0, 1, 0.15), v3(0, 0, -4 * k), 0.3)\n\
         wait(0.02)\nif log.crack > 0 then return end end end)",
    );
    y.run(2.2);
    y.eval("world:find('wall'):mend()");
    y.run(0.5);
    let cracked = |y: &Yard| {
        let w = y.g.world.borrow();
        w.entities.iter().any(|e| w.wrecks.cracked(e).is_some())
    };
    assert!(!cracked(&y) && y.num("log.crack") > 0.0);
    for (ago, seen) in [(2.8, false), (0.7, true), (0.2, false)] {
        y.g.world.borrow_mut().play_tape(ago, 1.0, vec![], vec![]);
        y.g.world.borrow_mut().reel_in();
        assert_eq!(cracked(&y), seen, "{ago} s ago");
        y.g.world.borrow_mut().reel_out();
    }
    assert!(!cracked(&y), "the present is not back");
}
#[test]
fn a_hand_means_its_grip_and_the_bone_has_a_word_of_its_own() {
    let one = "[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\n";
    let mut y = Yard::new("grip", one);
    y.eval(
        "for _, n in { 'hand_r', 'hand', 'hand_l', 'hand_links', 'bone:hand_r', 'bone:chest', 'chest' } do\n\
         world:spawn({ name = n, model = 'jar', pos = { 0, 0, 0 } }):attach(held, n, v3(0, 0, -0.1)) end",
    );
    y.run(0.2);
    let mut away =
        |a: &str, b: &str| y.num(&format!("vector.magnitude(world:find('{a}').pos - world:find('{b}').pos)"));
    assert_eq!([away("hand_r", "hand"), away("hand_l", "hand_links")], [0.0, 0.0]);
    assert!(away("hand_r", "hand_l") > 0.1);
    assert!(away("hand_r", "bone:hand_r") > 0.01 && away("bone:chest", "chest") == 0.0);
}
