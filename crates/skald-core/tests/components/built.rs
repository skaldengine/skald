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
        p.eval("return require('skald/parts').of('gate', 'door').on, #require('skald/parts').all('door')"),
        "true 1"
    );
    let store = p.save();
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
#[test]
fn a_door_that_slides_far_away_stays_open_for_who_stands_before_it() {
    let mut p = play("slide");
    p.eval(
        "hall = world:spawn({ name = 'hall', pos = v3(5, 0, 0), rot = { 90, 0, 0 } })\n\
         world:spawn({ parent = hall, name = 'gate', pos = v3(1, 0, 0), \
         door = { move = v3(0, 9, 0), near = 2, secs = 0.1, needs = {} } })\n\
         world:spawn({ name = 'hero', pos = world:find('hall/gate').pos })",
    );
    p.steps(60);
    assert_eq!(
        p.eval("local g = world:find('hall/gate') return g:get('door').open, math.round(g.local_pos.y)"),
        "true 9"
    );
    p.eval("world:find('hero').pos = v3(0, 0, 40)");
    p.steps(60);
    assert_eq!(
        p.eval("local g = world:find('hall/gate') return g:get('door').open, math.round(g.local_pos.y)"),
        "false 0"
    );
    p.fine();
}
#[test]
fn a_script_of_the_old_form_uses_a_door_of_the_new_one() {
    let mut p = play("old_words");
    p.eval(
        "world:spawn({ name = 'gate', door = { move = v3(0, 1, 0), key = 'silver' } })\n\
         door = require('skald/parts').of('gate', 'door')",
    );
    p.steps(2);
    assert_eq!(p.eval("return door.on, door.locked, door.o.key, door.e.name"), "false true silver gate");
    p.eval("door:open()");
    p.steps(2);
    assert_eq!(p.eval("return door.on, door.t > 0, world:find('gate'):get('door').open"), "true true true");
    p.eval("door:close() door.locked = false");
    assert_eq!(p.eval("return door.on, world:find('gate'):get('door').shut"), "false false");
    p.fine();
}
#[test]
fn a_trigger_tells_its_whole_path() {
    let mut p = play("path");
    p.eval(
        "west = world:spawn({ name = 'west' }) world:spawn({ parent = west, name = 'plate', trigger = {} })\n\
         on('entered', function(ev) print(ev.name .. ' ' .. ev.path) end) world:spawn({ name = 'hero' })\n\
         on('switched', function(ev) print(ev.path) end) signal('west/power')",
    );
    p.steps(3);
    assert_eq!(p.said(), ["west/power", "plate west/plate"]);
}
fn hero(name: &str, script: &str) -> Play {
    let scene = format!("{FLOOR}[[entity]]\nname = \"hero\"\ncharacter = \"man\"\ncomponents.player = \"third\"\n");
    let man = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";
    let files = [("scenes/s.toml", &scene[..]), ("scripts/s.luau", script), ("characters/man.toml", man)];
    Play::new(&format!("built_{name}"), &files)
}
const PLAYS: &str = "local l = require('skald/player').list return #l, l[1] and l[1].e.name, l[1] and l[1].kind";
#[test]
fn a_figure_with_a_player_is_played_without_a_script() {
    let mut p = hero("player", "");
    p.steps(5);
    assert_eq!(p.eval(PLAYS), "1 hero third");
    assert_eq!(p.eval("c = world:find('hero'):get('player') return c.me.active, c.me.move.o.speed"), "true 4.4");
    assert_eq!(p.eval("c.active = false return c.me.active"), "false");
    assert_eq!(p.eval("c.active = true return c.me.active"), "true");
    p.eval("world:find('hero'):remove()");
    p.steps(3);
    assert_eq!(p.eval("return #require('skald/player').list"), "0");
    p.fine();
}
#[test]
fn a_script_that_plays_the_figure_itself_takes_the_place_of_the_part() {
    let mut p = hero("player_script", "require('skald/player').new(world:find('hero'), { kind = 'first' })");
    p.steps(5);
    assert_eq!(p.eval(PLAYS), "1 hero first");
    p.eval("me = require('skald/player').new(world:find('hero'), { kind = 'side' })");
    p.steps(5);
    p.fine();
}
