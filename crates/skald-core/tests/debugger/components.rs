use super::stage::{Stage, value};
use skald_core::script::debug::{self, Break, Go, Why};

const FILE: &str = "scripts/components/bell.luau";
const BELL: &str = "local Bell = component({ n = 0 })
function Bell:start()
    self.n = 1
end
function Bell:tick()
    self.n += 1
    self.rope.length = self.n
end
return Bell
";

#[test]
fn a_component_stops_at_a_breakpoint_and_at_its_mistake() {
    let mut s = Stage::with("components", "world:spawn({ name = 'a', bell = true })", &[(FILE, BELL)]);
    debug::place(FILE, BELL, vec![Break { line: 3, ..Default::default() }]).unwrap();
    let stop = s.until();
    assert_eq!((stop.why, stop.file.as_str(), stop.line), (Why::Breakpoint, FILE, 3));
    assert_eq!(value("self.n"), "0");
    let stop = match s.go(Go::On) {
        Some(stop) => stop,
        None => s.until(),
    };
    assert_eq!((stop.why, stop.file.as_str(), stop.line), (Why::Error, FILE, 7));
    assert_eq!(value("self.n"), "2");
    assert_eq!((s.go(Go::On), s.steps(3)), (None, None));
    let off = s.g.script.faults();
    assert!(
        off.len() == 1 && off[0].contains("the component 'bell' stopped in tick(): scripts/components/bell"),
        "{off:?}"
    );
    assert_eq!(s.wrong, None);
}
