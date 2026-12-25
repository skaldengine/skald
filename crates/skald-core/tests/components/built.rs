use super::Play;

const FLOOR: &str = "[[entity]]\nname = \"floor\"\npos = [0, -0.5, 0]\n\
                     collider = { shape = \"box\", size = [40, 0.5, 40] }\n";

fn play(name: &str) -> Play {
    Play::new(&format!("built_{name}"), &[("scenes/s.toml", FLOOR)])
}
#[test]
fn every_component_of_the_engine_starts_and_ticks() {
    for (name, values) in [
        ("bounce", "{}"),
        ("checkpoint", "{}"),
        ("door", "{ move = v3(0, 2, 0) }"),
        ("health", "50"),
        ("hurt", "5"),
        ("mover", "{ path = { v3(), v3(0, 2, 0) } }"),
        ("pickup", "{ item = 'key' }"),
        ("spawn", "true"),
        ("spin", "45"),
        ("switch", "'weight'"),
        ("trigger", "{}"),
        ("use", "{ text = 'Open' }"),
    ] {
        let mut p = play(name);
        p.eval(&format!("e = world:spawn({{ name = 'e', pos = v3(0, 1, 0), {name} = {values} }})"));
        p.steps(30);
        p.fine();
        p.eval(&format!("c = e:get('{name}') c.active = false c.active = true copy = e:copy({{ pos = v3(4, 1, 0) }})"));
        p.steps(5);
        assert_eq!(p.eval(&format!("return copy:get('{name}') ~= nil and copy:get('{name}') ~= c")), "true", "{name}");
        p.eval("e:remove() copy:remove()");
        p.steps(2);
        p.fine();
    }
}
#[test]
fn a_door_below_something_that_moves_keeps_its_place_there() {
    let mut p = play("lift");
    p.eval(
        "lift = world:spawn({ name = 'lift', mover = { path = { v3(), v3(0, 6, 0) }, speed = 2, wait = 0 } })\n\
         door = world:spawn({ parent = lift, name = 'door', pos = v3(1, 0, 0), door = { move = v3(1, 0, 0), secs = 0.2 } })",
    );
    p.steps(60);
    p.eval("door:get('door').open = true");
    p.steps(30);
    assert_eq!(
        p.eval("return door.local_pos == v3(2, 0, 0), door.pos.y > 1, dist(door.pos, lift.pos + v3(2, 0, 0)) < 0.05"),
        "true true true"
    );
    p.fine();
}
#[test]
fn a_lever_opens_a_door_and_both_are_saved() {
    let scene = format!(
        "{FLOOR}[[entity]]\nname = \"lever\"\npos = [3, 1, 0]\ncomponents.switch = {{ by = \"shot\" }}\n\
         [[entity]]\nname = \"gate\"\npos = [0, 1, 0]\ncomponents.door = {{ move = [0, 3, 0], secs = 0.2, needs = [\"lever\"] }}\n"
    );
    let mut p = Play::new("built_lever", &[("scenes/s.toml", &scene)]);
    p.eval("world:find('lever'):get('switch').on = true");
    p.steps(30);
    let look =
        "return world:find('gate').pos.y, world:find('gate'):get('door').open, world:find('lever'):get('switch').on";
    assert_eq!(p.eval(look), "4 true true");
    assert_eq!(
        p.eval("return require('skald/parts').of('gate', 'door').open, #require('skald/parts').all('door')"),
        "true 1"
    );
    p.g.script.settle().unwrap();
    let store = p.g.world.borrow().kept(true);
    let mut g = skald_core::script::Game::new(&p.a, "s", store).unwrap();
    assert_eq!(g.eval(look).unwrap(), "4 true true");
    super::run(&mut g, &p.a, 5);
    assert_eq!(g.eval(look).unwrap(), "4 true true");
    p.fine();
}
#[test]
fn health_is_hurt_and_dies() {
    let mut p = play("die");
    p.eval("e = world:spawn({ name = 'e', pos = v3(0, 1, 0), health = { hp = 20, gone = 0.1 } })");
    p.eval("on('died', function(d) print(d.who.name .. ' died') end)");
    p.steps(1);
    p.eval("e:send('hurt', 15)");
    assert_eq!(p.eval("return e:get('health').hp"), "5");
    p.steps(40);
    p.eval("e:get('health'):hurt(50)");
    assert_eq!(p.eval("return e:get('health').dead"), "true");
    p.steps(20);
    assert_eq!(p.eval("return e.alive"), "false");
    p.fine();
}
