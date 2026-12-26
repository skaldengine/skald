mod support;
use serde_json::{Value, json};
use skald_edit::{Project, actions::Answer};
use std::fmt::Write;
use support::Place;

const LAND: &str = "size = 512\ngrid = 2\n\n[[layer]]\nkind = \"hills\"\nname = \"hills\"\nheight = 12\nsize = 180\n";
const MOVES: &str = r#"# how it goes
start = "run"
to = [{ state = "run", when = "speed > 2" }]

[state.run] # fast
rest = true
to = [{ state = "stand", when = "speed < 0.1" }]

[state.stand]
rest = true
to = [
  { state = "runner", when = "time > 3" },
  { state = "run", when = "speed > 0.3" }, # off
]

[state.runner]
rest = true
"#;

fn open(name: &str, files: &[(&str, &str)]) -> (Place, Project) {
    let place = Place::new(name, files);
    let p = Project::new(place.game());
    (place, p)
}
fn act(p: &mut Project, name: &str, args: Value) -> Answer {
    p.act(name, &args.clone().into()).unwrap_or_else(|e| panic!("{name} {args}: {e:#}"))
}
fn fails(p: &mut Project, name: &str, args: Value) -> String {
    format!("{:#}", p.act(name, &args.into()).unwrap_err())
}

#[test]
fn rivers_and_roads_come_into_a_landscape_and_can_be_taken_back() {
    let scene = "land = \"valley\"\n\n[[object]]\nname = \"a\"\n";
    let (_place, mut p) = open("others_land", &[("scenes/s.toml", scene), ("lands/valley.toml", LAND)]);
    p.open_scene("s").unwrap();
    let points = json!(["-200,40", "0,10", "200,-30"]);
    let river = act(&mut p, "land.add", json!({"kind": "river", "points": points, "scene": "s", "with": {"width": 8}}));
    assert_eq!((&river.more["land"], &river.more["name"]), (&json!("valley"), &json!("river")));
    let again = act(&mut p, "land.add", json!({"kind": "river", "points": points, "land": "valley"}));
    assert_eq!(again.more["name"], json!("river2"));
    act(&mut p, "land.add", json!({"kind": "road", "points": points, "land": "valley", "with": {"width": 5}}));
    act(&mut p, "land.add", json!({"kind": "road", "points": ["0,0", "9,9"], "land": "valley", "name": "pass"}));
    act(&mut p, "land.add", json!({"kind": "lake", "points": "60,60", "land": "valley"}));
    let text = p.text("lands/valley.toml").unwrap();
    let t: toml::Table = text.parse().unwrap();
    let layer = t["layer"].as_array().unwrap();
    assert_eq!(layer.len(), 4, "{text}");
    let first = layer[1].as_table().unwrap();
    assert_eq!(first["via"].as_array().unwrap().len(), 1, "{text}");
    assert!(first["width"].as_integer() == Some(8) && first.contains_key("from") && first.contains_key("to"), "{text}");
    let roads = t["spline"].as_array().unwrap();
    assert_eq!(roads[1]["name"].as_str(), Some("pass"));
    assert_eq!(roads[0]["width"], roads[1]["width"], "a road is as wide as the one before");
    (0..5).for_each(|_| assert!(p.undo().is_some()));
    assert_eq!(p.text("lands/valley.toml").unwrap(), LAND);
}
#[test]
fn what_does_not_fit_into_a_landscape_is_refused_and_changes_nothing() {
    let scene = "[[object]]\nname = \"a\"\n";
    let (_place, mut p) = open("others_badland", &[("scenes/s.toml", scene), ("lands/valley.toml", LAND)]);
    p.open_scene("s").unwrap();
    let cases = [
        (json!({"kind": "river", "points": "1,2", "land": "valley"}), "at least two places"),
        (json!({"kind": "lake", "points": ["1,2", "3,4"], "land": "valley"}), "has one place"),
        (json!({"kind": "lake", "points": "1;2;3", "land": "valley"}), "has to be a place as x,z"),
        (json!({"kind": "lake", "points": "1,2", "land": "valley", "with": {"widht": 3}}), "widht"),
        (json!({"kind": "lake", "points": "1,2", "land": "valley", "name": "hills"}), "is used twice"),
        (json!({"kind": "lake", "points": "1,2", "land": "vale"}), "there is no landscape lands/vale.toml"),
        (json!({"kind": "lake", "points": "1,2", "scene": "s"}), "the scene 's' has no landscape"),
        (json!({"kind": "sea", "points": "1,2"}), "kind has to be one of river, lake"),
    ];
    for (args, says) in cases {
        let error = fails(&mut p, "land.add", args.clone());
        assert!(error.contains(says), "{args}: {error}");
    }
    assert!(!p.is_dirty());
}
#[test]
fn a_state_is_renamed_with_the_ways_to_it_and_scripts_are_named() {
    let script = "function tick()\n    if hero.state == \"run\" then dust() end\n    print(\"runner\")\nend\n";
    let files =
        [("moves/car.toml", MOVES), ("scripts/s.luau", script), ("moves/bus.toml", "[state.stand]\nrest = true\n")];
    let (_place, mut p) = open("others_moves", &files);
    let answer = act(&mut p, "moves.rename", json!({"state": "run", "name": "sprint"}));
    let text = p.text("moves/car.toml").unwrap();
    let mut expected = MOVES.replace("\"run\"", "\"sprint\"");
    expected = expected.replace("[state.run]", "[state.sprint]");
    assert_eq!(text, expected);
    assert_eq!(answer.more["file"], json!("moves/car.toml"));
    assert!(answer.warnings.len() == 1 && answer.warnings[0].ends_with(": scripts/s.luau:2"), "{:?}", answer.warnings);
    let two = fails(&mut p, "moves.rename", json!({"state": "stand", "name": "wait"}));
    assert!(two.contains("moves/bus.toml, moves/car.toml") && two.contains("--file"), "{two}");
    act(&mut p, "moves.rename", json!({"state": "stand", "name": "wait", "file": "bus"}));
    assert_eq!(p.text("moves/bus.toml").unwrap(), "[state.wait]\nrest = true\n");
    let mut said = String::new();
    for (state, name) in [("sprint", "runner"), ("sprnt", "a"), ("sprint", "a b")] {
        writeln!(said, "{}", fails(&mut p, "moves.rename", json!({"state": state, "name": name}))).unwrap();
    }
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "moves/car.toml already has a state 'runner'");
    assert_eq!(lines[1], "no file in moves/ has a state 'sprnt', did you mean 'sprint'?");
    assert_eq!(lines[2], "the name of a state has only letters, digits and _");
}
#[test]
fn views_become_a_cutscene_shot_by_shot() {
    let (_place, mut p) = open("others_cutscene", &[]);
    let mut key = |more: Value| {
        let mut args = json!({"name": "opening", "pos": [0, 2, 6.004], "look": [0, 1, 0], "fov": 40});
        args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        act(&mut p, "cutscene.key", args).more
    };
    assert_eq!(key(json!({}))["set"], json!("its start"));
    let end = key(json!({"at": 3, "pos": [4, 2, 6]}));
    assert_eq!((&end["shot"], &end["set"], &end["seconds"]), (&json!(1), &json!("its end"), &json!(3)));
    let next = key(json!({"new": true, "pos": [9, 2, 6]}));
    assert_eq!((&next["shot"], &next["at"], &next["seconds"]), (&json!(2), &json!(3), &json!(6)));
    let t: toml::Table = p.text("cutscenes/opening.toml").unwrap().parse().unwrap();
    let shots = t["shot"].as_array().unwrap();
    assert!(shots.len() == 2 && shots[0].get("to").is_some() && shots[0].get("fov_to").is_some(), "{t}");
    assert!(shots[1].get("to").is_none(), "{t}");
    let args = |more: Value| {
        let mut args = json!({"name": "opening", "pos": [0, 0, 0], "look": [0, 1, 0]});
        args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        args
    };
    assert!(fails(&mut p, "cutscene.key", args(json!({}))).contains("lasts 6 s"));
    assert!(fails(&mut p, "cutscene.key", args(json!({"at": 9}))).contains("is over at 6 s"));
    assert!(fails(&mut p, "cutscene.key", json!({"name": "opening"})).contains("skald look"));
    assert!(
        fails(&mut p, "cutscene.key", json!({"name": "a/b", "pos": [0, 0, 0], "look": [0, 1, 0]})).contains("only")
    );
}
#[test]
fn a_flight_gets_keys_in_between_and_behind_its_end() {
    let flight =
        "[[shot]]\nkey = [\n  { t = 0, pos = [0, 1, 0], look = [0, 0, 0] }, # in\n  { t = 4, pos = [4, 1, 0] },\n]\n";
    let rig = "[[shot]]\ntime = 4\nrig = { kind = \"orbit\", at = \"stone\" }\n";
    let (_place, mut p) = open("others_flight", &[("cutscenes/a.toml", flight), ("cutscenes/b.toml", rig)]);
    let view = |name: &str, at: f64| json!({"name": name, "at": at, "pos": [1, 1, 1], "look": [0, 0, 0]});
    assert_eq!(act(&mut p, "cutscene.key", view("a", 2.0)).more["set"], json!("key 2"));
    assert_eq!(act(&mut p, "cutscene.key", view("a", 4.02)).more["set"], json!("key 3"));
    let last = act(&mut p, "cutscene.key", view("a", 6.5)).more;
    assert_eq!((&last["set"], &last["seconds"]), (&json!("key 4"), &json!(6.5)));
    let text = p.text("cutscenes/a.toml").unwrap();
    assert!(text.contains("}, # in\n  { t = 2, pos = [1, 1, 1], look = [0, 0, 0] },\n"), "{text}");
    assert_eq!(text.lines().count(), 7, "{text}");
    assert!(fails(&mut p, "cutscene.key", view("b", 1.0)).contains("moves on a rig"));
}
