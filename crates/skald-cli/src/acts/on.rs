use super::checked;
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::{assets::Folder, scene::object::closest, script::gather};
use skald_edit::{
    Project,
    actions::{ALL, Action, Answer, Args, Effect, find},
};

const MOST: usize = 20;

pub fn act(p: &mut Project, folder: &Folder, shown: Option<&str>, name: &str, args: &Args) -> Result<Answer> {
    let action = checked(name, args)?;
    ensure!(!p.is_open(), "somebody is moving something in the editor at this moment, try again");
    let found = gather(&folder.packs);
    p.components = found.all;
    let mut args = args.clone();
    if let Some(key) = scene_key(action) {
        let scene = args.text(key).or(shown).unwrap_or(&folder.info.start).to_string();
        open(p, folder, &scene)?;
        args.0.insert(key.into(), json!(scene));
    }
    if action.group() == "edit" {
        only_own_steps(p, action, &args)?;
    }
    let mut answer = p.act(name, &args)?;
    if action.group() == "component" {
        answer.warnings.extend(found.failed);
    }
    Ok(answer)
}
pub fn on_files(p: &mut Project, folder: &Folder, shown: Option<&str>, name: &str, args: &Args) -> Result<Value> {
    let seen = p.refresh()?;
    let mut answer = act(p, folder, shown, name, args)?;
    if p.is_dirty() {
        let saved = p.save()?;
        if let Some(c) = saved.blocked.first() {
            bail!("{} was changed by somebody else at the same moment, nothing is written there. Try again", c.file);
        }
    }
    answer.warnings.extend(seen.errors.iter().map(|(file, e)| format!("{file} cannot be read: {e}")));
    told(name, answer)
}
pub fn told(name: &str, answer: Answer) -> Result<Value> {
    let (action, count) = (find(ALL, name)?, answer.changed.len());
    let says_nothing = action.effect == Effect::Reads || action.group() == "edit";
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
fn scene_key(action: &Action) -> Option<&'static str> {
    if action.group() == "scene" {
        return action.args.iter().find(|a| a.name == "name").map(|a| a.name);
    }
    action.all_args().find(|a| a.name == "scene").map(|_| "scene")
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
