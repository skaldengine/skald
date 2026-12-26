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
