use super::{
    cards::{Card, Spot, join, last, parent},
    desk::Moves,
    packs,
    sheet::{Sheet, Way},
};
use crate::{
    editor::{Ask, Cx},
    edits::objects,
    naming,
    prompt::Prompt,
    toast::Tone,
};
use anyhow::Result;
use skald_edit::{Item, Named, Plan, ThingId, Value, json};

pub fn free(cx: &Cx) -> bool {
    !cx.ed.play.on()
}
pub fn chosen(cx: &Cx) -> bool {
    let desk = &cx.ed.library.desk;
    free(cx) && !desk.paths().is_empty() && !desk.picked.iter().any(Card::fixed)
}
pub fn single(cx: &Cx) -> bool {
    chosen(cx) && cx.ed.library.desk.paths().len() == 1
}
pub fn rename(cx: &mut Cx) {
    let mut all = cx.ed.library.desk.paths();
    if let Some(one) = all.pop().filter(|_| all.is_empty()) {
        rename_this(cx, one);
    }
}
pub fn rename_this(cx: &mut Cx, file: String) {
    cx.ed.library.desk.sheet = Some(Sheet::new(cx, Way::Rename, vec![file]));
}
pub fn delete(cx: &mut Cx) {
    let all = cx.ed.library.desk.paths();
    if !all.is_empty() {
        delete_these(cx, all);
    }
}
pub fn delete_these(cx: &mut Cx, files: Vec<String>) {
    cx.ed.library.desk.sheet = Some(Sheet::new(cx, Way::Delete, files));
}
pub fn relocate(cx: &mut Cx) {
    let here = cx.ed.library.desk.here.clone();
    let hint = "The folder it goes to, seen from the folder of the game. Empty: the folder of the game itself";
    cx.ed.prompt = Some(Prompt::new("Move to a folder", hint, &here, |cx, dir| {
        let dir = dir.trim().replace('\\', "/");
        let dir = dir.trim_matches('/');
        let all = cx.ed.library.desk.paths().into_iter().filter(|f| parent(f) != dir);
        let all: Vec<_> = all.map(|f| (f.clone(), join(dir, last(&f)))).collect();
        if !all.is_empty() {
            carry(cx, all);
        }
    }));
}
pub fn carry(cx: &mut Cx, items: Vec<(String, String)>) {
    let plan = cx.ed.docs.p.plan_move(&items);
    let quiet = plan.places.is_empty() && plan.guesses.is_empty() && plan.notes.is_empty() && plan.unread.is_empty();
    if quiet && plan.refusals.is_empty() {
        if let Err(e) = run(cx, &plan) {
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
        }
        return;
    }
    let dir = items.first().map_or("", |i| parent(&i.1)).to_string();
    let files = items.into_iter().map(|i| i.0).collect();
    cx.ed.library.desk.sheet = Some(Sheet::new(cx, Way::Move(dir), files));
}
pub fn run(cx: &mut Cx, plan: &Plan) -> Result<()> {
    cx.ed.docs.p.carry_out(plan)?;
    follow(cx, plan.moves.clone());
    cx.ed.save();
    let undo = if plan.moves.iter().any(|m| m.1.is_none()) { ". Undo brings it back" } else { "" };
    cx.ed.toasts.add(Tone::Good, format!("{}{undo}", plan.label));
    Ok(())
}
pub fn moved(cx: &mut Cx, told: Option<&Value>) {
    let text = |m: &Value, end: &str| m[end].as_str().map(String::from);
    let all = told.and_then(Value::as_array).into_iter().flatten();
    let moves: Moves = all.filter_map(|m| Some((text(m, "from")?, text(m, "to")))).collect();
    follow(cx, moves);
}
pub fn new_folder(cx: &mut Cx) {
    let here = &cx.ed.library.desk.here;
    let text = if here.is_empty() { String::new() } else { format!("{here}/") };
    let hint = "Its path from the folder of the game, for example prefabs/houses";
    cx.ed.prompt = Some(Prompt::new("New folder", hint, &text, |cx, path| {
        let path = path.trim().replace('\\', "/");
        let path = path.trim_matches('/');
        match cx.ed.docs.p.make_folder(path) {
            Ok(()) => {
                cx.ed.library.desk.done.push((cx.ed.docs.p.step_id(), vec![]));
                cx.ed.library.again();
                cx.ed.library.desk.go = Some(Spot::Folder(parent(path).into()));
            }
            Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
        }
    }));
}
pub fn prefab(cx: &mut Cx, things: Vec<Item>, dir: &str) {
    let things = if on_objects(cx, &things) { objects::tops(&cx.ed.docs.p, &things) } else { things };
    let name = things.first().and_then(|t| cx.ed.docs.p.get(*t, "name"));
    let name = name.as_ref().and_then(|n| n.as_str()).unwrap_or_default();
    let name = last(name).to_string();
    let within = dir.strip_prefix("prefabs").unwrap_or_default().trim_matches('/').to_string();
    cx.ed.library.desk.making = Some((things, within));
    let hint = "Letters, digits, _ and -. A copy of it stands in the scene from now on";
    cx.ed.prompt = Some(Prompt::new("Make a prefab", hint, &name, make));
}
fn make(cx: &mut Cx, name: &str) {
    let Some((things, dir)) = cx.ed.library.desk.making.take() else { return };
    let name = join(&dir, name.trim());
    if on_objects(cx, &things) {
        if let Err(e) = Named::Prefab.check(&name) {
            return cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
        }
        cx.ed.act_select("prefab.make", &things, json!({ "name": name }));
        return cx.ed.library.again();
    }
    let ids: Vec<ThingId> = things.iter().map(|i| i.thing).collect();
    let new = cx.ed.edit(&format!("Make the prefab {name}"), |p| {
        Named::Prefab.check(&name)?;
        p.make_prefab(&ids, &name, None)
    });
    if let Some(id) = new {
        cx.ed.select.only(id);
        cx.ed.library.again();
    }
}
fn on_objects(cx: &Cx, things: &[Item]) -> bool {
    things.first().is_some_and(|i| objects::is_object(&cx.ed.docs.p, *i))
}
pub fn open(cx: &mut Cx, card: &Card) {
    let Some(path) = card.path.as_deref() else { return };
    if card.folder {
        cx.ed.library.desk.go = Some(Spot::Folder(path.into()));
        return;
    }
    if packs::holds(path) {
        let place = cx.ed.library.packs.iter().find_map(|p| p.place(path));
        return cx.ed.open_file(&place.map_or(path.into(), |p| p.to_string_lossy().into_owned()));
    }
    if let Some((Named::Scene, name)) = Named::of_file(path) {
        return cx.ed.ask(Ask::Scene(name.into()));
    }
    if !cx.ed.show_file(path) {
        cx.ed.open_file(path);
    }
}
pub fn moves(cx: &Cx, step: u64) -> Option<Moves> {
    cx.ed.library.desk.done.iter().find(|d| d.0 == step).map(|d| d.1.clone())
}
fn follow(cx: &mut Cx, moves: Moves) {
    cx.ed.library.desk.done.push((cx.ed.docs.p.step_id(), moves.clone()));
    after(cx, &moves, true);
}
pub fn after(cx: &mut Cx, moves: &Moves, forward: bool) {
    for (from, to) in moves {
        let ends = [Some(from.as_str()), to.as_deref()];
        let [old, new] = if forward { ends } else { [ends[1], ends[0]] };
        let Some(old) = old else { continue };
        let named = |f: &str| {
            let material = f.strip_prefix("material:").map(|name| (Named::Material, name));
            material.or_else(|| Named::of_file(f)).map(|(what, name)| (what, name.to_string()))
        };
        if let (Some((what, a)), Some((_, b))) = (named(old), new.and_then(named)) {
            naming::follow(cx, what, &a, &b);
        }
        let goes = |f: &str| {
            let rest = f.strip_prefix(old).filter(|r| r.is_empty() || r.starts_with('/'))?;
            Some(new.map(|n| format!("{n}{rest}")))
        };
        let script = cx.ed.code.file.clone();
        if let Some(Some(to)) = goes(&script) {
            cx.ed.code.renamed(&script, &to);
        }
        if let Some(to) = goes(&cx.ed.data.file) {
            cx.ed.data.file = to.unwrap_or_default();
        }
        if cx.ed.docs.inside.as_ref().is_some_and(|i| goes(&i.file).is_some()) {
            crate::inside::leave(cx);
        }
        if let Some(to) = goes(&cx.ed.library.desk.here).filter(|_| !cx.ed.library.desk.here.is_empty()) {
            let to = to.unwrap_or_else(|| parent(old).into());
            cx.ed.library.desk.go = Some(Spot::Folder(to));
        }
    }
    let scenes = moves.iter().flat_map(|(a, b)| [Some(a.as_str()), b.as_deref()]).flatten();
    let scenes: Vec<&str> =
        scenes.filter_map(|f| Named::of_file(f).filter(|n| n.0 == Named::Scene)).map(|n| n.1).collect();
    naming::stay(cx, &scenes);
    cx.ed.library.desk.picked.clear();
    cx.ed.library.again();
}
