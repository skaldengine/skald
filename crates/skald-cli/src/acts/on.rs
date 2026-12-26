use super::{
    checked, large,
    measure::{falls, measured},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::{
    assets::Folder,
    scene::object::{Owner, closest},
    script::{declared, gather},
};
use skald_edit::{
    Project,
    actions::{ALL, Action, Answer, Args, DELETES, Effect, Fate, Kind, Who, find},
};

const MOST: usize = 20;

pub fn act(p: &mut Project, folder: &Folder, shown: Option<&str>, name: &str, args: &Args) -> Result<Answer> {
    act_as(p, folder, shown, name, args, |p, args| p.act(name, args)).map(|done| done.0)
}
pub fn act_as(
    p: &mut Project,
    folder: &Folder,
    shown: Option<&str>,
    name: &str,
    args: &Args,
    run: impl FnOnce(&mut Project, &Args) -> Result<Answer>,
) -> Result<(Answer, Args)> {
    let action = checked(name, args)?;
    ensure!(!p.is_open(), "somebody is moving something in the editor at this moment, try again");
    let found = gather(&folder.packs);
    p.components = found.all;
    know_unsaved(p);
    let mut args = args.clone();
    if let Some(key) = scene_key(action).filter(|key| *key == "name" || !names_a_file(action, &args)) {
        let scene = args.text(key).or(shown).unwrap_or(&folder.info.start).to_string();
        open(p, folder, &scene)?;
        args.0.insert(key.into(), json!(scene));
    }
    if action.group() == "edit" && action.effect == Effect::Changes {
        only_own_steps(p, action, &args)?;
    }
    let said = args.clone();
    let unmeasured = match p.models_to_measure(name, &args)? {
        all if all.is_empty() => None,
        all => measured(folder, &all).map(|sizes| p.sizes = sizes).err(),
    };
    if let Some((scene, all)) = p.objects_to_ground(name, &args)? {
        ensure!(
            !p.is_dirty(),
            "the editor has changes that are in no file yet, and what is below an object is measured in the files. \
             Save them first"
        );
        let down = falls(folder, &scene, &all).with_context(|| format!("the scene '{scene}' cannot be measured"))?;
        args.0.insert("with".into(), Value::Object(down));
    }
    let mut answer = run(p, &args)?;
    answer.warnings.extend(unmeasured.map(|e| format!("the models cannot be measured: {e:#}")));
    if action.group() == "component" {
        answer.warnings.extend(found.failed);
    }
    Ok((answer, said))
}
pub fn on_files(p: &mut Project, folder: &Folder, shown: Option<&str>, name: &str, args: &Args) -> Result<Value> {
    let seen = p.refresh()?;
    let is_agent = p.speaker().is_some_and(|by| by.kind == Who::Agent);
    if is_agent && !args.yes("yes") && !args.yes("dry") && DELETES.contains(&name) {
        large::may_go(p, folder, shown, name, args)?;
    }
    let mut answer = act(p, folder, shown, name, args)?;
    if p.is_dirty() {
        let saved = p.save()?;
        if let Some(c) = saved.blocked.first() {
            bail!("{} was changed by somebody else at the same moment, nothing is written there. Try again", c.file);
        }
    }
    answer.warnings.extend(seen.errors.iter().map(|(file, e)| format!("{file} cannot be read: {e}")));
    let action = find(ALL, name)?;
    let changes = action.effect == Effect::Changes && action.group() != "edit" && !args.yes("dry");
    if changes && is_agent {
        answer.more.insert("review".into(), json!(Fate::None));
    }
    told(name, answer)
}
pub fn told(name: &str, answer: Answer) -> Result<Value> {
    let (action, count) = (find(ALL, name)?, answer.changed.len());
    let says_nothing = action.effect != Effect::Changes || action.group() == "edit";
    let mut out = serde_json::to_value(answer)?;
    if says_nothing && count == 0 {
        out.as_object_mut().into_iter().for_each(|o| drop(o.remove("changed")));
    }
    if count > MOST {
        out["changed"].as_array_mut().into_iter().for_each(|all| all.truncate(MOST));
        out["changed_in_all"] = json!(count);
    }
    Ok(out)
}
fn know_unsaved(p: &mut Project) {
    for file in p.unsaved_files() {
        let name = file.strip_prefix("scripts/components/").and_then(|f| f.strip_suffix(".luau"));
        let Some(name) = name.filter(|n| p.components.find(n).is_err()) else { continue };
        let made = p.text(&file).and_then(|text| declared(name, Owner::Game, &file, &text).ok());
        if let Some(e) = made.and_then(|new| p.components.add(new).err()) {
            log::warn!("{e}");
        }
    }
}
fn scene_key(action: &Action) -> Option<&'static str> {
    if action.name == "scene.new" {
        return None;
    }
    if action.group() == "scene" {
        return action.args.iter().find(|a| a.name == "name").map(|a| a.name);
    }
    action.all_args().find(|a| a.name == "scene").map(|_| "scene")
}
fn names_a_file(action: &Action, args: &Args) -> bool {
    if args.get("in").is_some() {
        return true;
    }
    if let Some(scene) = args.text("scene") {
        return scene.contains('/') || scene.ends_with(".toml");
    }
    let addresses = action.all_args().filter(|a| matches!(a.kind, Kind::Address | Kind::Addresses));
    addresses.filter_map(|a| args.get(a.name)).any(|v| {
        let one = |v: &Value| v.as_str().is_some_and(|text| text.contains('/') && text.contains(".toml:"));
        one(v) || v.as_array().is_some_and(|all| all.iter().any(one))
    })
}
fn open(p: &mut Project, folder: &Folder, scene: &str) -> Result<()> {
    let all = folder.packs.list("scenes", "toml");
    if !all.iter().any(|s| s == scene) && !p.has(&format!("scenes/{scene}.toml")) {
        let near = closest(scene, all.iter().map(String::as_str));
        let near = near.map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
        bail!("there is no scene '{scene}'{near}. Here are: {}", all.join(", "));
    }
    p.open_scene(scene)
}
fn only_own_steps(p: &Project, action: &Action, args: &Args) -> Result<()> {
    let count = args.number("count").unwrap_or(1.0).max(0.0) as usize;
    let (all, done) = p.steps();
    let foreign = match action.name {
        "edit.undo" => all[..done].iter().rev().take(count).any(|s| s.1),
        _ => all[done..].iter().take(count).any(|s| s.1),
    };
    ensure!(
        !foreign,
        "one of these steps is a change that somebody made to the files by hand. Take it back there, or with git"
    );
    Ok(())
}

#[test]
fn a_file_in_an_address_says_where_it_is() {
    let of = |name: &str, args: Value| names_a_file(find(ALL, name).unwrap(), &args.into());
    assert!(of("object.get", json!({"what": "prefabs/lamp.toml:3"})));
    assert!(of("object.move", json!({"what": ["car", "scenes/s/more.toml:12"], "root": true})));
    assert!(of("object.list", json!({"scene": "prefabs/lamp"})));
    assert!(of("object.get", json!({"what": "stall/buy", "in": "stall"})));
    assert!(!of("object.get", json!({"what": "car/lamp"})));
    assert!(!of("object.get", json!({"what": "more.toml:3"})));
    assert!(!of("object.get", json!({"what": "scenes/s.toml:3", "scene": "s"})));
}
