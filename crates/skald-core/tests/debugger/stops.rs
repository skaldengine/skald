use super::{
    stage::{FILE, Stage, value},
    support::frame,
};
use skald_core::script::{
    Game,
    debug::{self, Break, Go, Why},
};

pub const ADD: &str = "local sum = 0
local function add(n)
    local twice = n * 2
    sum += twice
    return twice
end

function tick(dt)
    count = (count or 0) + 1
    local got = add(count)
    last = got
end
";

#[test]
fn a_breakpoint_stops_the_game_and_shows_where() {
    let mut s = Stage::new("stop", ADD);
    s.lines(&[3]);
    let stop = s.until();
    assert_eq!((stop.why, stop.file.as_str(), stop.line), (Why::Breakpoint, FILE, 3));
    let all = debug::stack(1);
    assert!(all.iter().all(|f| f.file != "skald/debug"), "{all:?}");
    let own: Vec<_> = all.iter().filter(|f| !f.engine).map(|f| (f.name.as_str(), f.line)).collect();
    assert_eq!(own, [("add", 3), ("tick", 10)]);
    assert_eq!(["n", "sum", "count", "last"].map(value), ["1", "0", "1", "nil"]);
    assert_eq!(debug::evaluate(all[1].id, "dt > 0").unwrap().text, "true");
    let time = s.g.world.borrow().time;
    assert!(s.g.eval("return 1").unwrap_err().to_string().contains("stopped"));
    assert!(s.g.tick(&s.a, frame(), [640, 480]).unwrap_err().to_string().contains("stopped"));
    assert_eq!(s.g.world.borrow().time, time);
    assert_eq!(s.go(Go::On), None);
    assert_eq!(s.g.eval("return last").unwrap(), "2");
    let again = s.until();
    assert!(again.id > stop.id && value("n") == "2");
}

#[test]
fn a_condition_a_count_and_a_message() {
    let mut s = Stage::new("condition", ADD);
    let at = |line| Break { line, ..Default::default() };
    let placed = s.mark(vec![
        Break { condition: Some("n == 3 and count > 2".into()), ..at(3) },
        Break { log: Some("{n} of {count}, {nothing.here}".into()), ..at(4) },
        Break { hits: Some(5), ..at(11) },
        Break { condition: Some("n ==".into()), ..at(5) },
        at(7),
        at(90),
    ]);
    let short: Vec<_> = placed.iter().map(|p| (p.line, p.ok)).collect();
    assert_eq!(short, [(3, true), (4, true), (11, true), (5, false), (8, true), (90, false)]);
    assert!(placed[3].why.as_ref().unwrap().starts_with("condition:"), "{placed:?}");
    s.mark(marks());
    let stop = s.until();
    assert_eq!((stop.line, value("n")), (3, "3".into()));
    let notes = debug::notes();
    assert!(notes.len() == 2 && notes[1].starts_with("2 of 2, <"), "{notes:?}");
    assert_eq!(s.go(Go::On), None);
    let stop = s.until();
    assert_eq!((stop.line, value("count")), (11, "5".into()));
}
fn marks() -> Vec<Break> {
    let at = |line| Break { line, ..Default::default() };
    vec![
        Break { condition: Some("n == 3 and count > 2".into()), ..at(3) },
        Break { log: Some("{n} of {count}, {nothing.here}".into()), ..at(4) },
        Break { hits: Some(5), ..at(11) },
    ]
}

#[test]
fn a_condition_that_fails_stops_and_says_so() {
    let mut s = Stage::new("condition_fails", ADD);
    s.mark(vec![Break { line: 3, condition: Some("nothing.here".into()), ..Default::default() }]);
    let stop = s.until();
    assert!(stop.text.contains("condition") && stop.text.contains("nil"), "{}", stop.text);
}

#[test]
fn the_file_itself_and_start_can_be_stopped() {
    let mut s = Stage::new("start", "early = 1\nfunction start()\n    later = early + 1\nend\n");
    s.lines(&[1, 3]);
    assert_eq!(s.until().line, 1);
    assert_eq!(debug::stack(1)[0].name, "(the file itself)");
    assert_eq!(s.go(Go::On).map(|s| s.line), Some(3));
    assert_eq!((s.go(Go::On), s.g.eval("return later").unwrap()), (None, "2".into()));
}

#[test]
fn it_stops_in_the_next_scene_too() {
    let next = "function start()\n    here = true\nend\n";
    let more = [("scenes/t.toml", ""), ("scripts/t.luau", next)];
    let mut s = Stage::with("next", "function tick() world:load('t') end\n", &more);
    debug::place("scripts/t.luau", next, vec![Break { line: 2, ..Default::default() }]).unwrap();
    let stop = s.until();
    assert_eq!((stop.file.as_str(), stop.line), ("scripts/t.luau", 2));
    assert_eq!(s.go(Go::On), None);
    assert_eq!(s.g.eval("return here").unwrap(), "true");
}

#[test]
fn a_breakpoint_can_come_and_go_while_the_game_runs() {
    let mut s = Stage::new("later", ADD);
    assert_eq!(s.steps(5), None);
    s.lines(&[4]);
    assert_eq!(s.until().line, 4);
    s.lines(&[]);
    assert_eq!((s.go(Go::On), s.steps(5)), (None, None));
    debug::pause();
    let stop = s.until();
    assert_eq!((stop.why, stop.line), (Why::Pause, 9));
}

#[test]
fn a_stopped_game_can_be_let_go_or_thrown_away() {
    let mut s = Stage::new("finish", ADD);
    s.lines(&[3, 4]);
    s.until();
    s.finish();
    assert_eq!((debug::stopped(), s.g.eval("return last").unwrap()), (None, "2".into()));
    s.until();
    drop(s);
    assert_eq!(debug::stopped(), None);
}

#[test]
fn without_a_debugger_nothing_stops() {
    let mut s = Stage::new("nobody", ADD);
    debug::attach(false);
    s.lines(&[3]);
    s.g = Game::new(&s.a, "s", Default::default()).unwrap();
    assert!(!debug::attached());
    assert_eq!(s.steps(5), None);
    assert_eq!(s.g.eval("return count").unwrap(), "5");
}
