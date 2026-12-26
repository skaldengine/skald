use super::*;
use std::path::Path;

fn sources(dir: &Path, all: &mut Vec<String>) {
    for path in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
        if path.is_dir() {
            sources(&path, all);
        } else if path.extension().is_some_and(|x| x == "rs") {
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
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/script"), &mut all);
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
        for line in block.lines().map(|l| l.trim().trim_start_matches("read ")) {
            let field = line.split_once(':').is_some_and(|(name, _)| !name.contains('('));
            assert!(field || line.starts_with("function "), "an editor cannot read this line of {name}: {line}");
        }
        for field in all.fields.keys().chain(all.calls.keys()) {
            let has = |line: &str| {
                let line = line.trim().trim_start_matches("read ").trim_start_matches("function ");
                line.strip_prefix(field.as_str()).is_some_and(|rest| rest.starts_with(['(', ':']))
            };
            assert!(block.lines().any(has), "{name}.{field}");
        }
    }
    let live = live::names(&Packages::default()).unwrap();
    assert!(live.iter().any(|n| n == "world") && live.iter().any(|n| n == "tween"), "{live:?}");
    let told = told();
    let new: Vec<_> = live.iter().filter(|n| !told.contains(n.as_str())).collect();
    assert!(new.is_empty(), "write these into lua/types/globals.txt: {new:?}");
}
#[test]
fn nothing_is_described_that_is_not_there() {
    let all: BTreeMap<_, _> = kinds().into_iter().collect();
    for ((kind, name), _) in said() {
        let there = all.get(kind).is_some_and(|m| m.fields.contains_key(name) || m.calls.contains_key(name));
        assert!(there, "lua/types/members.txt describes {kind}.{name}, which no longer exists");
    }
    assert_eq!(said().len(), MEMBERS.lines().count());
    let live = live::names(&Packages::default()).unwrap();
    let words = ["component", "old_part", "slider", "one_of", "object", "objects", "model", "sound", "need", "may"];
    for name in told() {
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
        "export type Driver = { -- Drives a car\n    object: Object,\n    active: boolean,\n    listen: (self: Driver, ",
        "    speed: number, -- top speed\n",
        "    lamps: { Object },\n",
        "    kind: \"slow\" | \"fast\",\n",
        "    goal: Object?,\n",
        "    function get(self, name: \"driver\"): Driver?\n",
        "    function add(self, name: \"driver\", values: any?): Driver\n",
        "    function get(self, name: \"world\"): GameWorld?\n",
        "    function get(self, name: \"door\"): Door?\n",
        "export type BigWheel = { -- Turns by itself\n",
        "    speed: number, -- turns per minute\n",
        "declare extern type Light with",
        "    parent: Object?\n",
        "    read path: string\n",
        "    function find(self, path: string): Object?\n",
        "    function remove(self): ()\n",
        "    function drop(self, component: string): boolean\n",
        "    function spawn(self, what: { [string]: any }): Object\n",
    ];
    for part in wanted {
        assert!(text.contains(part), "{part}\n{text}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
