use super::stage::{Stage, inside, names, value};
use skald_core::script::debug::{self, Go};

const BAG: &str = "local bag = { 3, 5, name = 'sack', deep = { a = 1 } }
local at = v3(1, 2, 3)
function tick(...)
    local size = #bag + at.x
    seen = size
end
";

fn stage(name: &str) -> Stage {
    let mut s = Stage::new(name, BAG);
    s.lines(&[5]);
    s.until();
    s
}

#[test]
fn values_open_like_drawers() {
    let _s = stage("values");
    let locals = names(&inside("Locals"));
    assert!(locals[0] == "size 3" && locals[1].starts_with("...1 0.01"), "{locals:?}");
    let captured = inside("Captured");
    assert_eq!((captured[0].name.as_str(), names(&captured[1..])), ("bag", vec!["at (1, 2, 3)".to_string()]));
    let short = &captured[0].text;
    assert!(short.starts_with("{ 3, 5, ") && short.contains("deep = {…}") && short.contains("name = \"sack\""));
    let bag = debug::open(captured[0].inside).unwrap();
    assert_eq!(names(&bag), ["[1] 3", "[2] 5", "deep { a = 1 }", "name \"sack\""]);
    assert_eq!(names(&debug::open(bag[2].inside).unwrap()), ["a 1"]);
    assert_eq!(names(&debug::open(captured[1].inside).unwrap()), ["x 1", "y 2", "z 3"]);
    assert_eq!((bag[0].inside, bag[0].kind), (0, "number"));
    let globals = inside("Globals");
    assert!(globals.iter().map(|g| g.name.as_str()).eq(["tick"]), "{globals:?}");
    let cam = debug::evaluate(0, "cam").unwrap();
    assert_eq!(cam.kind, "Camera");
    let parts = debug::open(cam.inside).unwrap();
    assert!(parts.iter().any(|p| p.name == "pos" && p.kind == "vector"), "{parts:?}");
}

#[test]
fn values_can_be_changed() {
    let mut s = stage("change");
    let place = |name: &str| debug::scopes(0).into_iter().find(|s| s.name == name).unwrap().inside;
    assert_eq!(debug::change(place("Locals"), "size", "size * 10").unwrap().text, "30");
    assert_eq!(value("size"), "30");
    let bag = inside("Captured").remove(0).inside;
    debug::open(bag).unwrap();
    debug::change(bag, "name", "'box'").unwrap();
    debug::change(bag, "[2]", "50").unwrap();
    assert_eq!((value("bag.name"), value("bag[2]")), ("\"box\"".into(), "50".into()));
    debug::change(place("Captured"), "at", "v3(9, 0, 0)").unwrap();
    assert!(debug::change(place("Locals"), "nobody", "1").unwrap_err().to_string().contains("nobody"));
    assert_eq!(s.go(Go::On), None);
    assert_eq!(s.g.eval("return seen").unwrap(), "30");
    s.until();
    assert_eq!(value("size"), "11");
}

#[test]
fn an_expression_sees_what_the_line_sees() {
    let mut s = stage("evaluate");
    assert_eq!(value("size + bag[1]"), "6");
    assert_eq!(value("size, bag.name"), "3, \"sack\"");
    assert_eq!(value("size = 4"), "nil");
    assert_eq!((value("size"), value("extra = size")), ("4".into(), "nil".into()));
    let wrong = |t: &str| debug::evaluate(0, t).unwrap_err().to_string();
    assert!(wrong("wait(1)").contains("wait"), "{}", wrong("wait(1)"));
    assert!(wrong("bag.none.more").contains("nil") && wrong("a b c").len() > 5);
    let old = debug::scopes(0)[0].inside;
    assert_eq!(s.go(Go::On), None);
    assert_eq!(s.g.eval("return seen, extra").unwrap(), "4 4");
    assert!(debug::open(old).is_err() && debug::evaluate(0, "size").is_err());
}
