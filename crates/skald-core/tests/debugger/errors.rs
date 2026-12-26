use super::stage::{FILE, Stage, value};
use skald_core::script::debug::{self, Go, Why};

const DOOR: &str = "function tick()
    local name = 'door'
    local x = nothing.here
end
";

#[test]
fn a_mistake_stops_where_it_happens() {
    let mut s = Stage::new("error", DOOR);
    let stop = s.until();
    assert_eq!((stop.why, stop.file.as_str(), stop.line), (Why::Error, FILE, 3));
    assert!(stop.text.contains("attempt to index nil"), "{}", stop.text);
    assert_eq!(value("name"), "\"door\"");
    assert_eq!(s.go(Go::On), None);
    let wrong = s.wrong.take().unwrap();
    assert!(wrong.contains("scripts/s.luau:3") && !wrong.contains("skald/debug"), "{wrong}");
    debug::catch(false, false);
    assert_eq!(s.steps(3), None);
    assert!(s.wrong.is_some());
}

#[test]
fn a_mistake_in_a_coroutine_an_event_and_a_condition() {
    let text = "function start()
    local n = 7
    wait(0.02)
    error('the door is stuck')
end
on('knock', function(e)
    local who = e.who
    who.name.first = 1
end)
go(function()
    wait(0.2)
    emit('knock', { who = {} })
end)
go(function()
    wait(0.4)
    wait_for(function() return nobody.here end)
end)
";
    let mut s = Stage::new("error_co", text);
    let stop = s.until();
    assert_eq!((stop.why, stop.line, value("n")), (Why::Error, 4, "7".into()));
    assert!(stop.text.contains("the door is stuck"));
    assert_eq!(s.go(Go::On), None);
    assert_eq!((s.until().line, value("who")), (8, "{}".into()));
    assert_eq!(s.go(Go::On), None);
    assert_eq!(s.until().line, 16);
    assert_eq!((s.go(Go::On), s.steps(5)), (None, None));
}

#[test]
fn a_mistake_that_pcall_catches_stops_only_on_request() {
    let text = "function tick()
    ok = pcall(function()
        local deep = 1
        error('caught')
    end)
end
";
    let mut s = Stage::new("caught", text);
    assert_eq!(s.steps(3), None);
    assert_eq!(s.g.eval("return ok").unwrap(), "false");
    debug::catch(true, true);
    let stop = s.until();
    assert_eq!((stop.why, stop.line, value("deep")), (Why::Error, 4, "1".into()));
}

#[test]
fn a_mistake_that_a_rust_function_reports() {
    let mut s = Stage::new("rust", "function tick()\n    world:load(nil)\nend\n");
    let stop = s.until();
    assert_eq!((stop.why, stop.line), (Why::Error, 2));
    assert!(!stop.text.is_empty() && !stop.text.contains('\n'), "{}", stop.text);
}
