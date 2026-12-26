use super::Play;

const ONE: &str = "local B = component({ size = 1 })\nfunction B:start() self.n = 0 print('start') end\n\
function B:tick() self.n += 1 end\nreturn B\n";

#[test]
fn a_changed_file_goes_on_with_the_old_values() {
    let mut p = Play::new("reload", &[("scripts/components/ball.luau", ONE)]);
    p.eval("e = world:spawn({ name = 'e', ball = { size = 4 } })");
    p.steps(5);
    let new = ONE.replace("size = 1", "size = 2, extra = 7").replace("self.n += 1", "self.n += 100");
    p.write("scripts/components/ball.luau", &new);
    p.g.script.renew().unwrap();
    p.steps(1);
    assert_eq!(p.eval("local b = e:get('ball') return b.n, b.size, b.extra"), "105 4 7");
    assert_eq!(p.said(), ["start"], "start does not run again");
    p.write("scripts/components/ball.luau", "local B = component({ size = 1 )\nreturn B\n");
    let e = format!("{:#}", p.g.script.renew().unwrap_err());
    assert!(e.contains("scripts/components/ball.luau:1"), "{e}");
    p.steps(1);
    assert_eq!(p.eval("return e:get('ball').n"), "205", "the last working file keeps running");
}
#[test]
fn a_mended_component_runs_again() {
    let bad = ONE.replace("self.n += 1", "self.n += nil");
    let mut p = Play::new("mend", &[("scripts/components/ball.luau", &bad)]);
    p.eval("e = world:spawn({ name = 'e', ball = {} })");
    p.steps(2);
    assert_eq!(p.faults().len(), 1);
    p.write("scripts/components/ball.luau", ONE);
    p.g.script.renew().unwrap();
    p.steps(3);
    p.fine();
    assert_eq!(p.eval("return e:get('ball').n"), "3");
}
#[test]
fn a_new_file_is_there_after_a_reload() {
    let mut p = Play::new("reload_new", &[]);
    assert!(p.error("world:spawn({ name = 'e', late = {} })").contains("'late'"));
    p.write("scripts/components/late.luau", "local L = component({ x = 5 })\nreturn L\n");
    p.g.script.renew().unwrap();
    assert_eq!(p.eval("return world:spawn({ name = 'e', late = {} }):get('late').x"), "5");
}
#[test]
fn a_package_brings_a_component() {
    let files = [
        ("game.toml", "title = \"t\"\nstart = \"s\"\n[packages]\nlamps = \"1\"\n"),
        ("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\n"),
        ("packages/lamps/components/blink.luau", "local B = component({ every = 0.5 })\nreturn B\n"),
        ("packages/lamps/components/ball.luau", "local B = component({ size = 9 })\nreturn B\n"),
        ("scripts/components/ball.luau", ONE),
    ];
    let mut p = Play::new("package", &files);
    assert_eq!(p.eval("return world:spawn({ name = 'e', blink = {} }):get('blink').every"), "0.5");
    let e = p.error("world:spawn({ name = 'f', ball = {} })");
    assert!(e.contains("lamps and game") && e.contains("\"lamps:ball\""), "{e}");
    assert_eq!(p.eval("return world:spawn({ name = 'f', ['lamps:ball'] = {} }):get('lamps:ball').size"), "9");
}
