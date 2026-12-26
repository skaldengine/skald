use super::held;
use crate::{acts, dev::Request};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::assets::Folder;
use skald_edit::actions::{Action, Args, Effect, Kind, Who, act};
use skald_editor::{Editor, buttons::object::named};

pub(super) fn answer(ed: &mut Editor, r: &Request, work: impl FnOnce(&mut Editor) -> Result<Value>) -> Result<Value> {
    let is_dry = r.args.get("dry") == Some(&json!(true));
    let action = acts::find(&r.cmd)?;
    let touches = matches!(action.effect, Effect::Changes | Effect::Shows) || held::is_of_git(action);
    answered(ed, r, touches && !is_dry, work)
}
pub(super) fn answered(
    ed: &mut Editor,
    r: &Request,
    touches: bool,
    work: impl FnOnce(&mut Editor) -> Result<Value>,
) -> Result<Value> {
    ed.hear();
    ed.review.news.may(&r.by, touches)?;
    ed.review.news.greet(&r.by);
    let out = work(ed);
    ed.hear();
    let mut out = out?;
    if r.by.kind == Who::Agent {
        let news = ed.review.news.tell(&r.by);
        out["rev"] = json!(ed.review.news.rev());
        if !news.is_empty() {
            out["news"] = json!(news);
        }
    }
    Ok(out)
}
pub(super) fn shows(ed: &mut Editor, name: &str, args: &Args) -> Result<Value> {
    let mut out = serde_json::to_value(act(skald_editor::actions::ALL, ed, name, args)?)?;
    out.as_object_mut().into_iter().for_each(|o| drop(o.remove("changed")));
    Ok(out)
}
pub(super) fn list(ed: &mut Editor, r: &Request, args: &Args) -> Value {
    ed.review.news.tell(&r.by);
    let since = args.number("since").map(|n| n.max(0.0) as u64);
    json!({"happened": ed.review.news.since(since), "rev": ed.review.news.rev()})
}
pub(super) fn selected(ed: &Editor, action: &Action, mut args: Args) -> Result<Args> {
    for arg in action.args.iter().filter(|a| matches!(a.kind, Kind::Address | Kind::Several | Kind::Addresses)) {
        let is_word = |v: &Value| v.as_str() == Some("selected");
        let words = match args.get(arg.name) {
            Some(Value::Array(all)) if all.iter().any(is_word) => all.clone(),
            Some(one) if is_word(one) => vec![one.clone()],
            _ => continue,
        };
        ensure!(!ed.select.is_empty(), "the human has selected nothing");
        let scene = &ed.docs.scene;
        ensure!(
            args.text("scene").is_none_or(|s| s == scene),
            "what is selected belongs to the scene '{scene}', so leave --scene out"
        );
        let items = ed.select.items();
        let names: Vec<Value> = items.iter().filter_map(|i| named(&ed.docs.p, *i)).map(Value::from).collect();
        ensure!(names.len() == items.len(), "something that is selected has no name, so no command can mean it");
        let all: Vec<Value> =
            words.into_iter().flat_map(|w| if is_word(&w) { names.clone() } else { vec![w] }).collect();
        let value = match (&all[..], arg.kind) {
            ([one], _) => one.clone(),
            (_, Kind::Several | Kind::Addresses) => Value::Array(all),
            _ => bail!("{} things are selected and '{}' takes one. Name it", all.len(), arg.name),
        };
        args.0.insert(arg.name.into(), value);
    }
    Ok(args)
}
pub(super) fn meanwhile(ed: &mut Editor, folder: &Folder, r: &Request, args: &Args) -> Result<()> {
    ed.hear();
    let action = acts::find(&r.cmd)?;
    let can_clash = action.group() != "edit" && action.all_args().any(|a| a.name == "over");
    if !can_clash || args.yes("over") || ed.review.news.is_quiet(&r.by) {
        return Ok(());
    }
    let scene = ed.docs.scene.clone();
    let rehearsed = ed.docs.p.signed(&r.by, |p| {
        acts::act_as(p, folder, Some(&scene), &r.cmd, args, |p, args| p.rehearse(&[], &r.cmd, args))
    });
    match ed.review.news.clash(&ed.docs.p, &r.by, &rehearsed?.0.changed) {
        Some(text) => bail!(text),
        None => Ok(()),
    }
}
