use super::Play;

const BAD: &str = "local Bad = component({ at = one_of(\"tick\", \"start\", \"wait\", \"go\", \"listen\", \"draw\") })\n\
function Bad:boom(at) if self.at == at then error(\"boom\") end end\n\
function Bad:start()\n    self:boom(\"start\")\n    self:listen(\"now\", function() self:boom(\"listen\") end)\n    \
go(function() wait(0.02) self:boom(\"go\") end)\n    if self.at == \"wait\" then wait(0.02) self:boom(\"wait\") end\nend\n\
function Bad:tick() self:boom(\"tick\") end\n\
function Bad:draw() self:boom(\"draw\") end\n\
function Bad:disable() print(\"disable\") end\n\
function Bad:removed() print(\"removed\") end\n\
return Bad\n";
const GOOD: &str = "local Good = component({ n = 0 })\nfunction Good:tick() self.n += 1 end\nreturn Good\n";

fn play(name: &str) -> Play {
    Play::new(name, &[("scripts/components/bad.luau", BAD), ("scripts/components/good.luau", GOOD)])
}

#[test]
fn an_error_ends_one_component_and_nothing_else() {
    for (at, call) in [
        ("tick", "tick()"),
        ("start", "start()"),
        ("wait", "start()"),
        ("go", "go()"),
        ("listen", "listen(\"now\")"),
        ("draw", "draw()"),
    ] {
        let mut p = play(&format!("fault_{at}"));
        p.eval(&format!("x = world:spawn({{ name = 'x', bad = {{ at = '{at}' }}, good = {{}} }})"));
        p.steps(2);
        p.eval("emit('now')");
        p.steps(8);
        assert_eq!(p.eval("return x:get('bad') == nil, x:get('good').n"), "true 10", "{at}");
        let all = p.faults();
        assert_eq!(all.len(), 1, "{at}: {all:?}");
        let start = format!("x: the component 'bad' stopped in {call}: scripts/components/bad.luau:");
        assert!(all[0].starts_with(&start) && all[0].ends_with(": boom"), "{at}: {}", all[0]);
        p.said();
        p.eval("x:remove()");
        assert!(p.said().is_empty(), "{at}: disable and removed are not called after an error");
    }
}
#[test]
fn the_same_mistake_is_told_once() {
    let mut p = play("fault_many");
    p.eval("for i = 1, 20 do world:spawn({ name = 'x' .. i, bad = {} }) end");
    p.steps(3);
    assert_eq!(p.faults().len(), 1);
    let said = p.said();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[1].contains("the same problem on more objects"), "{}", said[1]);
}
#[test]
fn an_endless_loop_ends_only_its_component() {
    let mut p = Play::new(
        "fault_endless",
        &[
            (
                "scripts/components/round.luau",
                "local R = component({})\nfunction R:tick() while true do end end\nreturn R\n",
            ),
            ("scripts/components/good.luau", GOOD),
        ],
    );
    p.eval("x = world:spawn({ name = 'x', good = {}, round = {} })");
    p.steps(3);
    assert_eq!(p.eval("return x:get('good').n"), "3");
    assert!(p.faults()[0].contains("'round' stopped in tick()"), "{:?}", p.faults());
}
#[test]
fn every_message_says_what_to_do() {
    let mut p = play("fault_words");
    p.eval("x = world:spawn({ name = 'x', good = {} }) x2 = world:spawn({ name = 'gone' }) x2:remove()");
    for (code, parts) in [
        ("x:get('goood')", &["x: there is no component 'goood'", "did you mean 'good'"][..]),
        ("x:add('good')", &["x has a component 'good' already", "get(\"good\")", "drop it first"]),
        ("x:add('bad', { att = 1 })", &["'att'", "did you mean 'at'"]),
        ("x:add('bad', { at = 'never' })", &["bad.at is 'never'", "tick, start, wait"]),
        ("x:drop('good') x:add('good', { n = 'two' })", &["good.n has to be a number, not a text"]),
        ("x:drop('good') x:add('good', 5)", &["good has to be a table with its values, or true, not a number"]),
        ("world:spawn({ name = 'y', goood = {} })", &["there is no key and no component 'goood'", "did you mean"]),
        ("world:spawn({ name = 'y', good = { m = 1 } })", &["y: good:", "no key 'm'"]),
        ("x.active = 'no'", &["active has to be true or false"]),
        ("x.parent = 'gone'", &["parent has to be an object or nil"]),
        ("x.speeed = 5", &["an object has no 'speeed' that can be set", "self.speeed = …"]),
        ("world:spawn({ name = 'y', parent = 'x' })", &["parent has to be an object, not a string"]),
        ("world:spawn({ name = 'y', at = 'head' })", &["at names a bone of the parent"]),
        ("world:spawn({ name = 'y', parent = x, at = 'head' })", &["needs a figure above, but x is none"]),
        ("world:spawn({ name = 'y', parent = x2 })", &["the parent no longer exists"]),
        ("x2:add('good')", &["this object no longer exists"]),
        ("x.parent = x", &["x"]),
        ("cam:use(x)", &["x has no camera", "camera = { fov = 60 }"]),
        ("x:hang(world:spawn({ name = 'z', parent = x }))", &["x"]),
    ] {
        let e = p.error(code);
        for part in parts {
            assert!(e.contains(part), "{code}\n{e}\nhas not: {part}");
        }
    }
    p.fine();
    assert_eq!(p.eval("return world:find('y') == nil"), "true", "a refused spawn leaves nothing behind");
}
#[test]
fn a_wrong_reference_switches_off_one_component() {
    let lamp = "local L = component({ lever = object(\"lever\") })\nreturn L\n";
    let scene = "[[entity]]\nname = \"a\"\ncomponents.lamper = {}\ncomponents.good = {}\n\
                 [[entity]]\nname = \"b\"\ncomponents.goood = {}\n";
    let mut p = Play::new(
        "fault_reference",
        &[("scenes/s.toml", scene), ("scripts/components/lamper.luau", lamp), ("scripts/components/good.luau", GOOD)],
    );
    p.steps(3);
    let all = p.faults();
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all[0].contains("a") && all[0].contains("lamper.lever: there is no object called 'lever'"), "{}", all[0]);
    assert!(all[1].starts_with("b") && all[1].contains("did you mean 'good'"), "{}", all[1]);
    assert_eq!(p.eval("return world:find('a'):get('good').n"), "3");
}
#[test]
fn a_broken_file_says_so_where_it_is_used() {
    let files = [
        ("scripts/components/torn.luau", "local T = component({ x = 1 )\nreturn T\n"),
        ("scripts/components/both.luau", "local B = component({ x = 1 })\nfunction B:x() end\nreturn B\n"),
        ("scripts/components/open.luau", "local O = component({ x = 1 })\n"),
        ("scripts/components/good.luau", GOOD),
    ];
    let mut p = Play::new("fault_file", &files);
    let e = p.error("world:spawn({ name = 'x', torn = {} })");
    assert!(e.contains("scripts/components/torn.luau:1"), "{e}");
    let e = p.error("world:spawn({ name = 'x', open = {} })");
    assert!(e.contains("open.luau") && e.contains("has to end with return"), "{e}");
    let e = p.error("world:spawn({ name = 'x', both = {} })");
    assert!(e.contains("'x' is a key and a function of both at once. Rename one of them"), "{e}");
    assert_eq!(p.eval("return world:spawn({ name = 'x', good = {} }):get('good').n"), "0");
}
