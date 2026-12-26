use super::Play;
use skald_core::script::Game;

const CAR: &str = "local C = component({ fuel = 10, friend = may(\"object\"), at = v3(), log = {} })\n\
C.saves = { \"fuel\", \"friend\", \"at\", \"log\" }\nreturn C\n";
const SCENE: &str = "[[entity]]\nname = \"a\"\ncomponents.tank = {}\n[[entity]]\nname = \"b\"\ncomponents.tank = {}\n";

#[test]
fn what_saves_names_comes_back_before_start() {
    let car = CAR.replace("return C\n", "function C:start() print(`{self.object.name} {self.fuel}`) end\nreturn C\n");
    let files = [("scenes/s.toml", SCENE), ("scripts/components/tank.luau", &car[..])];
    let mut p = Play::new("saves", &files);
    p.eval(
        "local a, b = world:find('a'):get('tank'), world:find('b'):get('tank')\n\
         a.fuel, a.friend, a.at, a.log = 3, b.object, v3(1, 2, 3), { 'x', { deep = true } }\n\
         b.active = false",
    );
    p.steps(2);
    let store = p.save();
    let mut g = Game::new(&p.a, "s", store).unwrap();
    assert_eq!(g.world.borrow().log, ["a 3"], "b was off and has not started yet");
    let look = "local a, b = world:find('a'):get('tank'), world:find('b'):get('tank')\n\
                return a.fuel, a.friend == b.object, a.at == v3(1, 2, 3), a.log[1], a.log[2].deep, b.active, b.fuel";
    assert_eq!(g.eval(look).unwrap(), "3 true true x true false 10");
}
#[test]
fn what_cannot_be_saved_is_named() {
    let mut p = Play::new("saves_not", &[("scenes/s.toml", SCENE), ("scripts/components/tank.luau", CAR)]);
    p.eval("world:find('a'):get('tank').log = { print } round = {} round[1] = round");
    p.eval("world:find('b'):get('tank').log = round");
    p.steps(1);
    p.save();
    let all = p.faults();
    assert!(all.iter().any(|f| f.contains("tank.log.1 cannot be saved: only numbers, texts")), "{all:?}");
    assert!(all.iter().any(|f| f.contains("tank.log.1 cannot be saved: it contains itself")), "{all:?}");
}
#[test]
fn objects_of_one_name_keep_their_own_values() {
    let script = "for i = 1, 3 do world:spawn({ name = 'wolf', pos = v3(i, 0, 0), tank = {} }) end";
    let mut p = Play::new("saves_same", &[("scripts/s.luau", script), ("scripts/components/tank.luau", CAR)]);
    p.eval("for _, t in world:components('tank') do t.fuel = t.object.pos.x end");
    p.eval("world:components('tank')[1].object:remove()");
    p.steps(2);
    let store = p.save();
    let mut g = Game::new(&p.a, "s", store).unwrap();
    let look = "local t = world:components('tank') return t[1].fuel, t[2].fuel, t[3].fuel";
    assert_eq!(g.eval(look).unwrap(), "10 2 3");
    p.fine();
}
#[test]
fn a_new_game_begins_with_untouched_components() {
    let files = [
        ("game.toml", "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n"),
        ("scenes/s.toml", SCENE),
        ("scripts/components/tank.luau", CAR),
    ];
    let mut p = Play::new("saves_fresh", &files);
    p.eval("world:find('a'):get('tank').fuel = 3 signal('power') world:load('s')");
    p.steps(3);
    let look = "return world:find('a'):get('tank').fuel, store._components ~= nil";
    assert_eq!(p.eval(look), "3 true");
    p.eval("require('skald/save').fresh('s')");
    p.steps(3);
    assert_eq!(p.eval(look), "10 false");
    p.fine();
}
