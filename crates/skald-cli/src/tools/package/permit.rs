use super::{
    card::{self, Card},
    line::Cmd,
    shop::{Shop, texts},
    table::ALL,
};
use crate::{
    acts::permit::{self, Wish},
    place::Place,
};
use anyhow::Result;
use serde::Deserialize;
use skald_edit::{
    Value,
    actions::{Args, Effect, act, find},
    json,
};

const NEWS: [&str; 4] = ["installed", "removed", "would_load", "folder"];

pub(super) fn permit(here: &Place, shop: &mut Shop, cmd: &Cmd) -> Result<Option<Value>> {
    let Ok(game) = here.game() else { return Ok(None) };
    let action = find(ALL, cmd.name)?;
    if action.effect != Effect::Changes || cmd.args.yes("dry") || !permit::is_needed(&here.root, game) {
        return Ok(None);
    }
    let mut args = cmd.args.clone();
    args.0.insert("dry".into(), json!(true));
    let tried = act(ALL, shop, cmd.name, &args)?;
    if tried.changed.is_empty() && !NEWS.iter().any(|key| tried.more.contains_key(*key)) {
        return Ok(None);
    }
    let list = |key: &str| tried.more.get(key).and_then(Value::as_array).cloned().unwrap_or_default();
    let cards: Vec<Card> = list("installed").iter().filter_map(|c| Card::deserialize(c).ok()).collect();
    let mut about: Vec<String> = card::text(&cards).lines().map(String::from).collect();
    let said = |before: &str, all: Vec<Value>| {
        let names: Vec<&str> = all.iter().filter_map(Value::as_str).collect();
        (!names.is_empty()).then(|| format!("{before} {}", names.join(", ")))
    };
    about.extend(said("goes away:", list("removed")));
    about.extend(said("loads:", list("would_load")));
    let can_say_yes = action.all_args().any(|a| a.name == "yes") && !cmd.args.yes("yes");
    let wish = Wish {
        label: label(cmd.name, &cmd.args),
        about,
        changed: tried.changed,
        warnings: tried.warnings,
        ..Wish::default()
    };
    permit::ask(&here.root, wish, if can_say_yes { &["--yes"] } else { &[] })
}
fn label(name: &str, args: &Args) -> String {
    let one = args.text("name").unwrap_or_default();
    match name {
        "package.add" => {
            let all = texts(args, "what");
            format!("Add the package{} {}", if all.len() == 1 { "" } else { "s" }, all.join(", "))
        }
        "package.remove" => format!("Take out the package {one}"),
        "package.update" if one.is_empty() => "Update the packages".into(),
        "package.update" => format!("Update the package {one}"),
        "package.own" if args.yes("back") => format!("Take the published package {one} again"),
        "package.own" => format!("Copy the package {one} into the game"),
        "package.new" => format!("Begin the package {one}"),
        _ => "Load the packages of the game".into(),
    }
}

#[test]
fn the_human_reads_what_is_about_to_happen() {
    for (name, args, text) in [
        ("package.add", json!({"what": ["racing"]}), "Add the package racing"),
        ("package.add", json!({"what": ["racing", "../fog"]}), "Add the packages racing, ../fog"),
        ("package.remove", json!({"name": "racing"}), "Take out the package racing"),
        ("package.update", json!({}), "Update the packages"),
        ("package.own", json!({"name": "cars", "back": true}), "Take the published package cars again"),
        ("package.new", json!({"name": "fog"}), "Begin the package fog"),
        ("package.fetch", json!({}), "Load the packages of the game"),
    ] {
        assert_eq!(label(name, &args.into()), text);
    }
}
