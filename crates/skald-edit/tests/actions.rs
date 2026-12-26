mod support;
use serde_json::{Value, json};
use skald_core::{
    scene::object::{Component, Owner},
    script::declared,
};
use skald_edit::{
    Project,
    actions::{ALL, Action, Answer, Arg, Args, Effect, Kind, act},
};
use std::collections::BTreeSet;
use support::Place;

const DRIVER: &str = include_str!("../../skald-scene/tests/objects/game/scripts/components/driver.luau");

fn args(v: Value) -> Args {
    v.into()
}
fn says(p: &mut Project, name: &str, with: Value) -> String {
    p.act(name, &args(with)).unwrap_err().to_string()
}

#[test]
fn every_command_can_be_shown_everywhere() {
    let names: BTreeSet<&str> = ALL.iter().map(|a| a.name).collect();
    assert_eq!(names.len(), ALL.len());
    for a in ALL {
        assert!(a.name.split('.').count() == 2 && !a.help.is_empty(), "{}", a.name);
        assert!(a.run.is_some(), "{} does nothing", a.name);
        let args: Vec<&Arg> = a.all_args().collect();
        let own: BTreeSet<&str> = args.iter().map(|a| a.name).collect();
        assert_eq!(own.len(), args.len(), "{}", a.name);
        assert!(args.iter().all(|a| !a.help.is_empty()), "{}", a.name);
        assert_eq!(own.contains("dry"), a.effect == Effect::Changes, "{}", a.name);
        let plain: Vec<bool> = a.args.iter().filter(|a| !a.flag).map(|a| a.must).collect();
        assert!(plain.is_sorted_by(|a, b| a >= b), "{}: what is needed comes first", a.name);
    }
}

#[test]
fn wrong_arguments_are_named() {
    let mut p = Project::new("nowhere");
    assert_eq!(
        says(&mut p, "object.mvoe", json!({})),
        "there is no command 'object.mvoe', did you mean 'object.move'?"
    );
    for (word, meant) in [("file.rename", "file.move"), ("scene.rename", "file.move"), ("file.remove", "file.delete")] {
        let hint = format!("there is no command '{word}', did you mean '{meant}'?");
        assert_eq!(says(&mut p, word, json!({})), hint);
    }
    let wrong = [
        (
            json!({"what": "car", "root": true, "kep": "world"}),
            "object.move has no argument 'kep', did you mean 'keep'?",
        ),
        (json!({"what": 3}), "object.move: what has to be one or more addresses of objects"),
        (json!({"what": "car", "keep": "both"}), "object.move: keep has to be one of world, local"),
        (
            json!({"what": "car", "to": "bus", "dry": true}),
            "say which scene you mean with scene, game.toml names no start",
        ),
    ];
    for (with, expected) in wrong {
        assert_eq!(says(&mut p, "object.move", with), expected);
    }
    assert!(says(&mut p, "object.delete", json!({})).starts_with("object.delete needs 'what': An object"));
}

#[test]
fn undo_and_redo_name_their_steps() {
    let g = Place::new("actions", &[("scenes/s.toml", "[[entity]]\nname = \"lamp\"\nmodel = \"lamp\"\n")]);
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    assert_eq!(says(&mut p, "edit.undo", json!({})), "there is nothing to undo");
    let lamp = p.find("s", "lamp").unwrap();
    p.transact("Thicker", |p| p.set(lamp, "glow", json!(2))).unwrap();
    p.transact("Thickest", |p| p.set(lamp, "glow", json!(3))).unwrap();
    let mut told = |name: &str, with: Value| p.act(name, &args(with)).unwrap().more["text"].clone();
    assert_eq!(told("edit.undo", json!({"count": 2, "dry": true})), json!(["Thickest", "Thicker"]));
    assert_eq!(told("edit.undo", json!({"count": 9})), json!(["Thickest", "Thicker"]));
    assert_eq!(told("edit.redo", json!({"dry": true})), json!(["Thicker"]));
    assert_eq!(told("edit.redo", json!({})), json!(["Thicker"]));
}

#[test]
fn components_of_engine_and_game_are_one_list() {
    let mut p = Project::new("nowhere");
    p.components.add(declared("driver", Owner::Game, "scripts/components/driver.luau", DRIVER).unwrap()).unwrap();
    let mut list = |from: Value| {
        let all = p.act("component.list", &args(from)).unwrap().more["components"].clone();
        serde_json::from_value::<Vec<Component>>(all).unwrap()
    };
    let (all, own) = (list(json!({"full": true})), list(json!({"from": "game", "full": true})));
    assert_eq!((own.len(), own[0].name.as_str()), (1, "driver"));
    assert_eq!(list(json!({"from": "engine", "full": true})).len() + 1, all.len());
    assert!(all.iter().any(|c| c.name == "light" && c.field("power").is_some()));
    assert_eq!(list(json!({"name": "driver"})), own);
    let short = p.act("component.list", &args(json!({"from": "game"}))).unwrap().more["components"].clone();
    assert_eq!(short, json!([{"name": "driver", "from": "game", "help": own[0].help, "keys": "speed, lamps"}]));
    let wrong = says(&mut p, "component.list", json!({"name": "ligt"}));
    assert_eq!(wrong, "there is no component 'ligt', did you mean 'light'?");
    let player = says(&mut p, "component.list", json!({"name": "player"}));
    assert!(player.contains("an object with a character") && player.contains("skald/player"), "{player}");
    let several = says(&mut p, "object.set", json!({"what": ["taxi", "bin"], "key": "pos", "value": [0, 0, 0]}));
    assert!(several.contains("what has to be one text") && several.contains("tag:coin"), "{several}");
}

#[test]
fn one_kind_of_table_serves_other_contexts() {
    struct Screen {
        selected: String,
    }
    fn select(on: &mut Screen, args: &Args) -> anyhow::Result<Answer> {
        on.selected = args.text("what").unwrap_or_default().into();
        Ok(Answer::default())
    }
    static TABLE: &[Action<Screen>] = &[Action {
        name: "editor.select",
        help: "Select objects",
        args: &[Arg::must("what", Kind::Address, "An object")],
        effect: Effect::Shows,
        run: Some(select),
    }];
    let mut screen = Screen { selected: String::new() };
    let answer = act(TABLE, &mut screen, "editor.select", &args(json!({"what": "taxi/flag"}))).unwrap();
    assert_eq!((screen.selected.as_str(), json!(answer)), ("taxi/flag", json!({"changed": []})));
}
