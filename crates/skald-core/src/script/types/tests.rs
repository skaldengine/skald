use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

fn sources(dir: &Path, end: &str, all: &mut Vec<String>) {
    for path in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
        if path.is_dir() {
            sources(&path, end, all);
        } else if path.extension().is_some_and(|x| x == end) {
            all.push(std::fs::read_to_string(path).unwrap());
        }
    }
}
fn plain() -> String {
    types(&Packages::default()).unwrap()
}

#[test]
fn every_type_of_the_scripts_is_known() {
    let mut all = vec![];
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/script"), "rs", &mut all);
    let start = "\nimpl UserData for ";
    let named = |text: &String| text.split(start).skip(1).map(|t| t.split(' ').next().unwrap().to_string()).collect();
    let used: BTreeSet<String> = all.iter().flat_map(|text| -> Vec<String> { named(text) }).collect();
    let mut known: BTreeSet<String> = KINDS.iter().map(|k| k.0.to_string()).collect();
    known.insert("Part".into());
    assert_eq!(used, known);
}
#[test]
fn every_name_a_script_can_reach_is_in_the_types() {
    let text = plain();
    for (name, all) in kinds() {
        let block =
            text.split(&format!("declare extern type {name} with\n")).nth(1).unwrap_or_else(|| panic!("{name}"));
        let block = block.split("\nend\n").next().unwrap();
        let lines = block.lines().map(|l| l.trim().trim_start_matches("read "));
        for line in lines.filter(|l| !l.is_empty() && !l.starts_with("---")) {
            let field = line.split_once(':').is_some_and(|(name, _)| !name.contains('('));
            assert!(field || line.starts_with("function "), "an editor cannot read this line of {name}: {line}");
        }
        for field in all.fields.keys().chain(all.calls.keys()).filter(|name| !name.starts_with('_')) {
            let has = |line: &str| {
                let line = line.trim().trim_start_matches("read ").trim_start_matches("function ");
                line.strip_prefix(field.as_str()).is_some_and(|rest| rest.starts_with(['(', ':']))
            };
            assert!(block.lines().any(has), "{name}.{field}");
        }
    }
    let live = live::names(&Packages::default()).unwrap();
    assert!(live.iter().any(|n| n == "world") && live.iter().any(|n| n == "tween"), "{live:?}");
    let told = told::globals();
    let new: Vec<_> = live.iter().filter(|n| !told.contains(n.as_str())).collect();
    assert!(new.is_empty(), "write these into lua/types/globals.txt: {new:?}");
}
#[test]
fn nothing_is_described_that_is_not_there() {
    let all: BTreeMap<_, _> = kinds().into_iter().collect();
    for ((kind, name), _) in told::members() {
        let there = all.get(kind).is_some_and(|m| m.fields.contains_key(name) || m.calls.contains_key(name));
        assert!(there, "lua/types/members describes {kind}.{name}, which does not exist");
    }
    assert_eq!(told::members().len(), told::MEMBERS.iter().map(|topic| topic.lines().count()).sum::<usize>());
    let live = live::names(&Packages::default()).unwrap();
    let words = ["component", "old_part", "slider", "one_of", "object", "objects", "model", "sound", "need", "may"];
    for name in told::globals() {
        assert!(words.contains(&name) || live.iter().any(|n| n == name), "{name} is not there");
    }
}
#[test]
fn a_component_of_the_game_gets_its_type() {
    let dir = std::env::temp_dir().join("skald_types_of_a_game");
    std::fs::create_dir_all(dir.join("scripts/components")).unwrap();
    let put = |name: &str, text: &str| std::fs::write(dir.join("scripts/components").join(name), text).unwrap();
    put(
        "driver.luau",
        "-- Drives a car\nreturn component({\n    speed = slider(22, 0, 60), -- top speed\n    \
         lamps = objects(\"a\"),\n    kind = one_of(\"slow\", \"fast\"),\n    goal = may(\"object\"),\n})\n",
    );
    put("world.luau", "return component({ near = 3 })\n");
    put(
        "big_wheel.luau",
        "-- Turns by itself\nlocal BigWheel = component({\n    speed = slider(1, 0, 10), -- turns per minute\n})\n\
         function BigWheel.tick(self: BigWheel, dt: number)\nend\nreturn BigWheel\n",
    );
    let packs = Packages { game: dir.clone(), ..Default::default() };
    let text = types(&packs).unwrap();
    let wanted = [
        "--- Drives a car\nexport type Driver = {\n    --- The object that carries this component\n    object: Object,\n",
        "    listen: (self: Driver, name: EventName, f: (event: any) -> ()) -> () -> (),\n",
        "    --- top speed\n    speed: number,\n",
        "    lamps: { Object },\n",
        "    kind: \"slow\" | \"fast\",\n",
        "    goal: Object?,\n",
        "    function get(self, name: \"driver\"): Driver\n",
        "    function add(self, name: \"driver\", values: any?): Driver\n",
        "    function get(self, name: \"world\"): GameWorld\n",
        "    function get(self, name: \"door\"): Door\n",
        "--- Turns by itself\nexport type BigWheel = {\n",
        "    --- turns per minute\n    speed: number,\n",
        "declare extern type Light with\n\n",
        "    parent: Object?\n",
        "    read path: string\n",
        "    function find(self, path: string): Object\n",
        "    function remove(self): ()\n",
        "export type HitEvent = { who: Object, ",
        "export type MatchJoinEvent = { p: any }\n",
        "export type EventName = \"hit\" | ",
        "    function drop(self, component: string): boolean\n",
    ];
    for part in wanted {
        assert!(text.contains(part), "{part}\n{text}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn everything_has_a_sentence_that_explains_it() {
    let good = |help: &str| help.len() > 8 && !help.contains('\n');
    for ((kind, name), said) in told::members() {
        assert!(good(said.help), "lua/types/members: {kind}.{name} has no help, add it behind ' -- '");
    }
    for (name, said) in told::events() {
        assert!(good(said.help) && !said.kind.is_empty(), "lua/types/events.txt: {name} has no help");
    }
    assert_eq!(told::events().len(), told::EVENTS.lines().count());
    for line in told::GLOBALS.lines().filter(|line| !line.is_empty()) {
        assert!(line.split_once(" -- ").is_some_and(|(_, help)| good(help)), "lua/types/globals.txt: {line}");
    }
    for (kind, all) in kinds() {
        let said = told::members();
        let names = all.fields.keys().chain(all.calls.keys()).filter(|name| !name.starts_with('_'));
        let new: Vec<_> = names.filter(|name| !said.contains_key(&(kind, name.as_str()))).collect();
        assert!(new.is_empty(), "describe these of {kind} in lua/types/members: {new:?}");
    }
}
#[test]
fn every_event_is_described() {
    let all: BTreeSet<&str> = told::events().iter().map(|e| e.0).collect();
    let read = |p: &str| std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(p)).unwrap();
    let code = read("src/script/events.rs") + &read("src/script/stir.rs");
    let sent = code.lines().filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix('"'));
    let guide = read("../../docs/en/scripting.md").replace('\r', "");
    let part = |title: &str| guide.split(title).nth(1).unwrap().split("\n## ").next().unwrap().lines();
    let rows = part("\n## Events\n").chain(part("\n## Events of the modules\n"));
    let cells = rows.filter(|line| line.starts_with("| `")).filter_map(|line| line.split(" | ").next());
    let told = cells.flat_map(|cell| cell.split('`').skip(1).step_by(2)).filter(|name| !name.contains('<'));
    let new: BTreeSet<&str> = sent.chain(told).filter(|name| !all.contains(name)).collect();
    assert!(all.len() > 100 && new.is_empty(), "describe these in lua/types/events.txt: {new:?}");
}
#[test]
fn every_event_a_module_sends_is_described() {
    let all: BTreeSet<&str> = told::events().iter().map(|e| e.0).collect();
    let mut modules = vec![];
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("lua"), "luau", &mut modules);
    let sent = modules.iter().flat_map(|text| text.split("emit(\"").skip(1)).filter_map(|rest| rest.split_once('"'));
    let sent: BTreeSet<&str> = sent.filter(|(_, rest)| !rest.starts_with(" ..")).map(|(name, _)| name).collect();
    let new: Vec<_> = sent.iter().filter(|name| !all.contains(*name)).collect();
    assert!(sent.len() > 60 && new.is_empty(), "describe these in lua/types/events.txt: {new:?}");
}
#[cfg(feature = "debug")]
#[test]
fn the_debugger_uses_the_same_names() {
    let shown: BTreeSet<&str> = crate::script::roster::KINDS.iter().map(|k| k.name).collect();
    let told: BTreeSet<&str> = KINDS.iter().map(|k| k.1).collect();
    assert_eq!(shown, told);
}
