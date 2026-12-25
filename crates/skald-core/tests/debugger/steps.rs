use super::{
    stage::{Stage, value},
    stops::ADD,
};
use skald_core::script::debug::{self, Go, Why};

#[test]
fn over_into_and_out() {
    let mut s = Stage::new("step", ADD);
    s.lines(&[10]);
    s.until();
    s.lines(&[]);
    assert_eq!(s.line(Go::Into), 3);
    assert_eq!((s.line(Go::Over), value("twice")), (4, "2".into()));
    assert_eq!(s.line(Go::Out), 10);
    let stop = s.go(Go::Over).unwrap();
    assert_eq!((stop.why, stop.line, value("got")), (Why::Step, 11, "2".into()));
    s.lines(&[10]);
    assert_eq!(s.go(Go::On), None);
    s.until();
    s.lines(&[]);
    assert_eq!((s.line(Go::Over), value("got")), (11, "4".into()));
}

#[test]
fn a_step_leaves_a_function_that_ends_and_skips_the_engine() {
    let text = "local function one()
    return clamp(5, 0, 1)
end
function tick()
    local a = one()
    b = a
end
";
    let mut s = Stage::new("leave", text);
    s.lines(&[2]);
    s.until();
    s.lines(&[]);
    assert_eq!(s.line(Go::Into), 5);
    assert_eq!((s.line(Go::Over), value("a")), (6, "1".into()));
    while s.line(Go::Over) == 7 {}
    assert_eq!(debug::stack(1)[0].line, 5, "the next frame");
}

#[test]
fn a_step_waits_with_the_script() {
    let text = "function start()
    local a = 1
    wait(0.05)
    a = a + 1
    tween(0.05, function(k) part = k end)
    done = a
end
";
    let mut s = Stage::new("wait", text);
    s.lines(&[3]);
    s.until();
    let before = s.g.world.borrow().time;
    assert_eq!((s.line(Go::Over), value("a")), (4, "1".into()));
    assert!(s.g.world.borrow().time > before);
    assert_eq!((s.line(Go::Over), s.line(Go::Over)), (5, 6));
    assert_eq!((value("a"), value("part")), ("2".into(), "1".into()));
}

#[test]
fn every_coroutine_has_its_own_stack() {
    let text = "function start()
    go(function()
        local who = 'guard'
        wait(10)
    end)
    go(function()
        wait(0.01)
        ready = true
    end)
end
";
    let mut s = Stage::new("courses", text);
    s.lines(&[8]);
    s.until();
    let all = debug::courses();
    assert_eq!(all.iter().map(|c| c.id).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(all[1].name, "Waits in scripts/s.luau:4");
    let frames = debug::stack(2);
    let own = frames.iter().find(|f| !f.engine).unwrap();
    assert_eq!((own.line, own.name.as_str()), (4, "function of line 2"));
    assert!(frames[0].engine && frames[0].file == "skald/prelude.luau");
    assert_eq!(debug::evaluate(own.id, "who").unwrap().text, "\"guard\"");
    assert_eq!(debug::stack(1)[0].line, 8);
}
