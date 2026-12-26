use super::stage::{Stage, value};
use skald_core::script::debug::{self, Break, Go, Why, name_of, path_of, text_of};

const PLACE: &str = "scripts/components/lamp.luau";
const LAMP: &str = "local Lamp = component({ power = 3 })
function Lamp:start()
    self.lit = true
end
function Lamp:tick(dt)
    self.power += 1
end
function Lamp:touched()
    self.nothing.here = 1
end
return Lamp
";
const MAKE: &str = "function start()\n    lamp = world:spawn({ name = 'lamp', lamp = { power = 5 } })\nend\n";

fn stage(name: &str) -> Stage {
    let s = Stage::with(name, MAKE, &[(PLACE, LAMP)]);
    let at = |line| Break { line, ..Default::default() };
    let placed = debug::place(PLACE, LAMP, vec![at(3), at(6)]).unwrap();
    assert!(placed.iter().all(|p| p.ok), "{placed:?}");
    s
}

#[test]
fn a_component_stops_like_a_script() {
    let mut s = stage("component");
    let stop = s.until();
    assert_eq!((stop.why, stop.file.as_str(), stop.line), (Why::Breakpoint, PLACE, 3));
    assert_eq!(["self.power", "self.object.name", "self.lit"].map(value), ["5", "\"lamp\"", "nil"]);
    let stop = s.go(Go::On).unwrap_or_else(|| s.until());
    assert_eq!((stop.line, value("self.power"), value("self.lit")), (6, "5".into(), "true".into()));
    debug::place(PLACE, LAMP, vec![]).unwrap();
    assert_eq!(s.go(Go::On), None);
    assert_eq!(s.g.eval("return lamp:get('lamp').power").unwrap(), "6");
}

#[test]
fn a_file_of_the_disk_and_a_file_of_a_script_are_the_same() {
    let copy = "cache/types/skald/menu/init.luau";
    let own = [(PLACE, LAMP), (copy, ""), ("cache/types/skald/health.luau", ""), ("cache/types/plugin.luau", "")];
    let s = Stage::with("places", MAKE, &own);
    let packs = &s.a.packs;
    let both = [
        (PLACE, PLACE),
        ("scripts/s.luau", "scripts/s.luau"),
        (copy, "skald/menu.luau"),
        ("cache/types/skald/health.luau", "skald/health.luau"),
    ];
    for (file, name) in both {
        assert_eq!(name_of(packs, &packs.game.join(file)).as_deref(), Some(name));
        let path = path_of(packs, name).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(path.canonicalize().unwrap(), packs.game.join(file).canonicalize().unwrap());
    }
    assert_eq!(name_of(packs, &packs.game.join("cache/types/plugin.luau")), None);
    assert_eq!(path_of(packs, "skald/crowd.luau"), None);
    assert!(text_of("skald/crowd.luau").is_some_and(|text| text.contains("function")));
}
