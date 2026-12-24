//! Was der Server von einem Bruch erzählt, sieht beim Gast genauso aus.
use super::hilfe::Yard;
use skald_core::world::{Broken, Event, Stir};

const WALL: &str = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\n\
                    collider = { shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }\n";

fn wall(y: &Yard) -> u32 {
    y.g.world.borrow().entities.iter().find(|e| e.name == "wall").unwrap().id
}
fn state(y: &Yard) -> Broken {
    y.g.world.borrow().broken(wall(y)).unwrap()
}
fn hear(y: &Yard, how: &Broken, late: bool) {
    let id = wall(y);
    y.g.world.borrow_mut().break_like(id, how, None, late);
}
#[test]
fn a_guest_sees_the_same_cracks_and_the_same_mending() {
    let (mut host, mut guest) = (Yard::new("host_crack", WALL), Yard::new("guest_crack", WALL));
    host.run(0.1);
    guest.run(0.1);
    // Immer etwas fester, bis der erste Riss aufgeht
    host.eval(
        "go(function() for k = 1, 60 do world:find('wall'):smash(v3(0, 1, 0.15), v3(0, 0, -4 * k), 0.3)\n\
         wait(0.02)\nif log.crack > 0 then return end end end)",
    );
    host.run(2.2);
    let how = state(&host);
    assert!(how.torn.is_empty() && !how.open.is_empty(), "{how:?}");
    hear(&guest, &how, false);
    assert_eq!(state(&guest), how);
    // Im Spiel hört der Gast davon innerhalb eines Bildes. Was zwischen zwei Bildern geschieht, erfährt kein Skript
    let crack = |e: &&Event| matches!(e, Event::Stir(Stir::Crack { .. }));
    assert_eq!(guest.g.world.borrow().events.iter().filter(crack).count(), 1);
    guest.run(0.1);
    assert_eq!(guest.eval("return world:find('wall').broken"), "false");
    host.eval("world:find('wall'):mend()");
    hear(&guest, &state(&host), false);
    assert!(state(&guest).is_whole());
}
#[test]
fn a_guest_sees_the_same_hole_and_what_lost_its_footing() {
    let (mut host, mut guest) = (Yard::new("host_hole", WALL), Yard::new("guest_hole", WALL));
    host.run(0.1);
    guest.run(0.1);
    host.eval("world:find('wall'):smash(v3(0, 1, 0.15), v3(0, 0, -900), 0.35)");
    host.run(0.5);
    let how = state(&host);
    assert!(how.torn.iter().any(|b| *b > 0) && !how.fallen, "{how:?}");
    hear(&guest, &how, true);
    assert_eq!(state(&guest), how);
    // Geflickt und an anderer Stelle neu zerbrochen, bevor der Gast davon hörte
    host.eval("world:find('wall'):mend() world:find('wall'):smash(v3(1.2, 1.4, 0.15), v3(0, 0, -900), 0.35)");
    let mut how = state(&host);
    hear(&guest, &how, false);
    assert_eq!(state(&guest), how);
    // Unter keinem Stück ist mehr Boden
    how.bare = (0..500).collect();
    hear(&guest, &how, false);
    assert!(state(&guest).fallen);
    guest.run(0.1);
    assert_eq!(guest.num("world:find('wall').standing"), 0.0);
}
#[test]
fn a_broken_wall_is_still_broken_after_loading() {
    let mut y = Yard::new("saved_hole", WALL);
    y.run(0.1);
    y.eval("world:find('wall'):smash(v3(0, 1, 0.15), v3(0, 0, -900), 0.35)");
    y.run(0.5);
    let how = state(&y);
    assert!(how.torn.iter().any(|b| *b > 0) && !how.fallen, "{how:?}");
    y.reload();
    assert_eq!(state(&y), how);
    y.run(0.1);
    assert_eq!(y.eval("return world:find('wall').broken"), "true");
    // Was noch steht, hält auch wieder etwas auf
    assert_eq!(y.eval("return world:ray(v3(1.9, 0.2, 3), v3(0, 0, -1), 6) ~= nil"), "true");
    y.eval("world:find('wall'):mend()");
    y.reload();
    assert!(state(&y).is_whole());
    assert_eq!(y.eval("return world:ray(v3(0, 1, 3), v3(0, 0, -1), 6) ~= nil"), "true");
}
#[test]
fn what_still_stands_goes_along_when_a_script_moves_its_thing() {
    let mut y = Yard::new("moved_hole", WALL);
    y.run(0.1);
    y.eval("world:find('wall'):smash(v3(0, 1, 0.15), v3(0, 0, -900), 0.35)");
    y.run(0.5);
    assert_eq!(y.eval("return world:find('wall').broken"), "true");
    let at = |x: f32| format!("return world:ray(v3({x}, 0.2, 3), v3(0, 0, -1), 6) ~= nil");
    assert_eq!((y.eval(&at(1.9)), y.eval(&at(11.9))), ("true".into(), "false".into()));
    y.eval("world:find('wall').pos = v3(10, 0, 0)");
    y.run(0.1);
    assert_eq!((y.eval(&at(1.9)), y.eval(&at(11.9))), ("false".into(), "true".into()));
}
#[test]
fn a_look_without_an_end_gives_numbers() {
    let mut y = Yard::new("endless_look", WALL);
    y.run(0.1);
    // Einer nach oben ins Leere, einer auf die Wand
    let look = "local r = world:rays(v3(0, 1, 3), { v3(0, 1, 0), v3(0, 0, -1) }, math.huge); local p = r.pos[1]";
    assert_eq!(y.eval(&format!("{look}; return p.x == 0 and p.y > 1e4 and r.free == 1 and r.dist[2] < 4")), "true");
}
