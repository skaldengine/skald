use super::{Play, list};

pub const PROBE: &str = r#"
local Probe = component({ mark = "", other = may("object"), loud = false })
function Probe:say(what) print(`{self.object.path}{self.mark} {what}`) end
function Probe:start() self:say("start") end
function Probe:enable() self:say("enable") end
function Probe:tick(dt) if self.loud then self:say("tick") end end
function Probe:draw() if self.loud then self:say("draw") end end
function Probe:touched(other, hit) self:say(`touched {if other then other.path else "ground"}`) end
function Probe:disable() self:say("disable") end
function Probe:removed() self:say("removed") end
return Probe
"#;
const ZEBRA: &str = "local Zebra = component({})\n\
    function Zebra:start() print(self.object.path .. ' zebra start') end\n\
    function Zebra:enable() print(self.object.path .. ' zebra enable') end\n\
    function Zebra:disable() print(self.object.path .. ' zebra disable') end\n\
    function Zebra:removed() print(self.object.path .. ' zebra removed') end\n\
    return Zebra\n";
const TREE: &str = r#"
    a = world:spawn({ name = "a", probe = {}, zebra = {}, active = false })
    world:spawn({ name = "b", parent = a, probe = {} })
    world:spawn({ name = "c", parent = a, probe = {} })
"#;

fn play(name: &str, more: &[(&str, &str)]) -> Play {
    let own = [("scripts/components/probe.luau", PROBE), ("scripts/components/zebra.luau", ZEBRA)];
    Play::new(name, &own.iter().chain(more).copied().collect::<Vec<_>>())
}

#[test]
fn a_life_is_this_list_of_calls() {
    let mut p = play("life", &[]);
    p.eval(TREE);
    assert_eq!(p.said(), Vec::<String>::new(), "nothing starts before it is switched on");
    p.eval("a.active = true");
    let begin = list(
        "a start
        a enable
        a zebra start
        a zebra enable
        a/b start
        a/b enable
        a/c start
        a/c enable",
    );
    assert_eq!(p.said(), begin);
    p.eval("a.active = false");
    let off = list(
        "a/c disable
        a/b disable
        a zebra disable
        a disable",
    );
    assert_eq!(p.said(), off);
    p.eval("a.active = false a.active = true");
    let on = list(
        "a enable
        a zebra enable
        a/b enable
        a/c enable",
    );
    assert_eq!(p.said(), on, "start runs once");
    p.eval("a:find('b'):get('probe').active = false");
    assert_eq!(p.said(), ["a/b disable"]);
    p.eval("a:remove()");
    let end = list(
        "a/c disable
        a/c removed
        a/b removed
        a zebra disable
        a zebra removed
        a disable
        a removed",
    );
    assert_eq!(p.said(), end);
    p.fine();
}
#[test]
fn a_scene_starts_as_one_and_leaves_as_one() {
    let scene = "[[entity]]\nname = \"one\"\ncomponents.probe = { other = \"two\", loud = true }\n\
                 [[entity]]\nname = \"two\"\ncomponents.probe = {}\n";
    let script = "print('scene script')\nfunction tick() if not told then told = true print('scene tick') end end";
    let mut p = play("scene", &[("scenes/s.toml", scene), ("scripts/s.luau", script)]);
    let begin = p.said();
    let order: Vec<&str> = begin.iter().map(String::as_str).filter(|l| *l != "scene script").collect();
    assert_eq!(order, ["one start", "one enable", "two start", "two enable"]);
    assert_eq!(p.eval("return world:find('one'):get('probe').other == world:find('two')"), "true");
    p.steps(1);
    assert_eq!(p.said(), ["one tick", "scene tick", "one draw"]);
    p.eval("world:find('one'):get('probe').loud = false world:load('t')");
    p.steps(60);
    assert_eq!(p.eval("return world.scene"), "t");
    let mut end = p.said();
    end.extend(p.g.world.borrow().log.clone());
    assert!(p.faults().is_empty(), "{end:?}");
}
#[test]
fn leaving_ends_every_component() {
    let mut p = play("leave", &[]);
    p.eval(TREE);
    p.eval("a.active = true");
    p.said();
    p.g.script.close().unwrap();
    let end = p.said();
    assert_eq!(end.first().map(String::as_str), Some("a/c disable"));
    assert_eq!(end.last().map(String::as_str), Some("a removed"));
    assert_eq!(end.len(), 8);
}
#[test]
fn what_is_added_in_a_tick_starts_at_once_and_ticks_later() {
    let adder = "local Adder = component({})\nfunction Adder:tick()\n    if self.done then return end\n    \
                 self.done = true\n    world:spawn({ name = 'new', probe = { loud = true } })\n    print('spawned')\n\
                 end\nreturn Adder\n";
    let mut p = play("tick", &[("scripts/components/adder.luau", adder)]);
    p.eval("world:spawn({ name = 'first', adder = {} })");
    p.steps(1);
    assert_eq!(p.said(), ["new start", "new enable", "spawned", "new draw"]);
    p.steps(1);
    assert_eq!(p.said(), ["new tick", "new draw"]);
}
#[test]
fn a_component_waits_starts_flows_and_ends_them() {
    let slow = "local Slow = component({})\nfunction Slow:start()\n    wait(0.1)\n    print('ready')\n    \
                go(function() while true do wait(0.1) print('flow') end end)\nend\nreturn Slow\n";
    let mut p = play("flow", &[("scripts/components/slow.luau", slow)]);
    p.eval("s = world:spawn({ name = 's', slow = {} })");
    assert!(p.said().is_empty());
    p.steps(8);
    assert_eq!(p.said(), ["ready"]);
    p.steps(7);
    assert_eq!(p.said(), ["flow"]);
    p.eval("s.active = false");
    p.steps(30);
    assert!(p.said().is_empty(), "a flow rests while its component is off");
    p.eval("s.active = true");
    p.steps(7);
    assert_eq!(p.said(), ["flow"]);
    p.eval("s:remove()");
    p.steps(30);
    assert!(p.said().is_empty());
    p.fine();
}
#[test]
fn touched_tells_both_sides_and_the_ground() {
    let scene = "[[entity]]\nname = \"floor\"\npos = [0, -0.5, 0]\n\
                 collider = { shape = \"box\", size = [20, 0.5, 20], material = \"stone\" }\n";
    let hit = "local Hit = component({})\nfunction Hit:touched(other, hit)\n    if self.done then return end\n    \
               self.done = true\n    print(`{self.object.name} {other and other.name} {hit.speed > 1} {hit.pos.y < 0.2}`)\n\
               end\nreturn Hit\n";
    let mut p = play("touch", &[("scenes/s.toml", scene), ("scripts/components/hit.luau", hit)]);
    p.eval(
        "world:find('floor'):add('hit')\n\
         world:spawn({ name = 'ball', pos = v3(0, 2, 0), collider = { shape = 'sphere', size = { 0.2 } }, \
         body = { mass = 2 }, hit = true })",
    );
    p.steps(90);
    let mut said = p.said();
    said.sort();
    assert_eq!(said, ["ball floor true true", "floor ball true true"]);
    p.fine();
}
#[test]
fn a_component_may_change_its_object_and_the_world_in_every_call() {
    let own = "local Own = component({})\nfunction Own:start()\n    self.object.pos = v3(0, 3, 0)\n    world.fade = 0.5\n    \
               world:spawn({ name = 'child', parent = self.object })\nend\n\
               function Own:enable() self.object.visible = true end\n\
               function Own:disable() self.object.visible = false self.object:find('child').active = false end\n\
               function Own:hurt() self.object.scale = 2 self.object:remove() end\n\
               function Own:removed() print(`{self.object.name} {self.object.scale}`) end\nreturn Own\n";
    let mut p = play("own", &[("scripts/components/own.luau", own)]);
    p.eval("o = world:spawn({ name = 'o', own = {} })");
    assert_eq!(p.eval("return o.pos == v3(0, 3, 0), world.fade, o:find('child') ~= nil"), "true 0.5 true");
    p.eval("o.active = false");
    assert_eq!(p.eval("return o.visible, o:find('child').active"), "false false");
    p.eval("o.active = true o:send('hurt')");
    assert_eq!(p.eval("return o.alive, world:find('child') == nil"), "false true");
    assert_eq!(p.said(), ["o 2"]);
    p.fine();
}
