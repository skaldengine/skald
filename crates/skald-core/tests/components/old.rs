use super::Play;

const DRUM: &str = "-- Beats when somebody comes near\nlocal Drum = {}\n\
Drum.keys = { near = 2, sound = need(\"text\"), once = may(\"yes_no\"), tags = {} }\n\
function Drum.new(e, o) return { beats = o.near, count = #o.tags } end\n\
function Drum:tick(dt) self.beats += 1 end\n\
function Drum:hit() return `{self.where} {self.o.sound} {self.name} {self.e.name}` end\n\
function Drum:state() return { beats = self.beats } end\n\
function Drum:restore(s) self.beats = s.beats end\n\
function Drum:removed() print('removed') end\n\
return old_part(Drum)\n";

#[test]
fn a_part_of_today_runs_as_a_component() {
    let mut p = Play::new("old", &[("scripts/components/drum.luau", DRUM)]);
    p.eval("e = world:spawn({ name = 'd', drum = { sound = 'boom', tags = { 'a', 'b' } } })");
    p.steps(3);
    assert_eq!(p.eval("local d = e:get('drum') return d.beats, d.count, d:hit()"), "5 2 d: drum boom drum d");
    assert_eq!(
        p.eval("return #world:components('drum'), require('components/drum').hit == e:get('drum').hit"),
        "1 true"
    );
    let bad = p.error("world:spawn({ name = 'x', drum = {} })");
    assert!(bad.contains("drum needs 'sound'"), "{bad}");
    p.g.script.settle().unwrap();
    p.eval("e:remove()");
    assert_eq!(p.said(), ["removed"]);
    p.fine();
}
#[test]
fn a_part_with_a_name_the_engine_calls_is_told_so() {
    let part = DRUM.replace("Drum:hit()", "Drum:enable()");
    let mut p = Play::new("old_name", &[("scripts/components/drum.luau", &part)]);
    let e = p.error("world:spawn({ name = 'x', drum = { sound = 'a' } })");
    assert!(e.contains("calls a function 'enable' by itself. Give this function of the part another name"), "{e}");
}
#[test]
fn signals_open_doors() {
    let mut p = Play::new("signal", &[]);
    p.eval("gate = world:spawn({ name = 'gate', door = { move = v3(0, 3, 0), secs = 0.2, needs = { 'power' } } })");
    p.eval("signal('power', false)");
    p.steps(3);
    assert_eq!(p.eval("return gate:get('door').open"), "false");
    p.eval("signal('power')");
    p.steps(20);
    assert_eq!(p.eval("return gate:get('door').open, gate.pos.y"), "true 3");
    p.eval("signal('power', false)");
    p.steps(20);
    assert_eq!(p.eval("return gate:get('door').open, gate.pos.y"), "false 0");
    assert!(p.error("signal(5)").contains("signal(\"name\")"));
    p.fine();
}
