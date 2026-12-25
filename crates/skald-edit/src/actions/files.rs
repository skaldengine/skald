use super::{Answer, Args, Change, materials};
use crate::{Place, Plan, Project, Shelf, Use, Value, What};
use anyhow::{Context, Result, ensure};
use serde_json::json;

const MOST: usize = 200;

pub(super) fn list(p: &mut Project, args: &Args) -> Result<Answer> {
    let dir = args.text("folder").unwrap_or_default().trim_matches('/');
    let find = args.text("find").unwrap_or_default().to_lowercase();
    let most = args.number("limit").map_or(MOST, |n| n.max(0.0) as usize);
    let mut all = p.every_file(dir);
    all.retain(|f| f.to_lowercase().contains(&find));
    let count = all.len();
    let files = all.iter().take(most).map(|f| json!({ "file": f, "kind": Shelf::title_of(f) }));
    let mut a = Answer::with("files", files.collect());
    a.more.insert("count".into(), count.into());
    Ok(a)
}
pub(super) fn uses(p: &mut Project, args: &Args) -> Result<Answer> {
    let file = match p.what(text(args, "file")?)? {
        What::File(file) => file,
        What::Material(name) => return Ok(materials::uses(p, &name)),
    };
    let plan = p.plan_delete(&[file], None);
    ensure!(!plan.moves.is_empty(), "{}", plan.refusals.join(". "));
    let uses = plan.places.iter().map(|u| shown(&u.found)).collect();
    Ok(Answer { warnings: warnings(&plan), ..Answer::with("uses", uses) })
}
pub(super) fn shown(u: &Use) -> Value {
    json!({ "file": u.file, "line": u.line, "text": u.text, "sure": u.sure })
}
pub(super) fn go(p: &mut Project, args: &Args) -> Result<Answer> {
    let (from, to) = (text(args, "file")?, text(args, "to")?);
    let file = match p.what(from)? {
        What::File(file) => file,
        What::Material(name) => return materials::go(p, &name, to, args),
    };
    let to = p.goal(&file, to, from.contains(':'))?;
    let plan = p.plan_move(&[(file, to)]);
    carry(p, plan, args)
}
pub(super) fn copy(p: &mut Project, args: &Args) -> Result<Answer> {
    let (from, to) = (text(args, "file")?, text(args, "to")?);
    let file = match p.what(from)? {
        What::File(file) => file,
        What::Material(name) => return materials::copy(p, &name, to, args),
    };
    let to = p.goal(&file, to, from.contains(':'))?;
    let plan = p.plan_copy(&file, &to);
    carry(p, plan, args)
}
pub(super) fn delete(p: &mut Project, args: &Args) -> Result<Answer> {
    let file = match p.what(text(args, "file")?)? {
        What::File(file) => file,
        What::Material(name) => return materials::delete(p, &name, args),
    };
    let instead = args.text("instead").map(|name| p.stand_in(&file, name)).transpose()?;
    let plan = p.plan_delete(&[file], instead.as_deref());
    let missed = left(plan.sure().filter(|u| !u.on).map(|u| &u.found));
    let mut answer = carry(p, plan, args)?;
    answer.warnings.splice(0..0, missed).for_each(drop);
    Ok(answer)
}
pub(super) fn scene(p: &mut Project, args: &Args) -> Result<Answer> {
    let name = text(args, "name")?;
    let made = p.new_scene(name)?;
    Ok(Answer { undo: Some(format!("New scene {name}")), ..Answer::with("files", json!(made)) })
}
pub(super) fn folder(p: &mut Project, args: &Args) -> Result<Answer> {
    let path = text(args, "path")?;
    if args.yes("dry") {
        p.may_make(path)?
    } else {
        p.make_folder(path)?
    }
    Ok(Answer { undo: Some(format!("New folder {path}")), ..Answer::default() })
}
fn text<'a>(args: &'a Args, name: &str) -> Result<&'a str> {
    args.text(name).with_context(|| format!("'{name}' is missing"))
}
pub(super) fn left<'u>(missed: impl Iterator<Item = &'u Use>) -> Option<String> {
    let all: Vec<&str> = missed.map(|u| u.file.as_str()).collect();
    let files = all.iter().collect::<std::collections::BTreeSet<_>>().len();
    let places = |n: usize| if n == 1 { "1 place still names".into() } else { format!("{n} places still name") };
    (!all.is_empty()).then(|| {
        let files = if files == 1 { "1 file".into() } else { format!("{files} files") };
        format!("{} what is deleted, in {files}. --instead NAME gives them another one", places(all.len()))
    })
}
fn carry(p: &mut Project, plan: Plan, args: &Args) -> Result<Answer> {
    ensure!(plan.refusals.is_empty(), "{}", plan.refusals.join(". "));
    let change = |u: &Place| Change {
        old: u.found.text.clone().into(),
        new: u.becomes().into(),
        file: u.found.file.clone(),
        line: u.found.line,
        ..Change::default()
    };
    let changed = plan.places.iter().filter(|u| u.on).map(change).collect();
    let moves = plan.moves.iter().map(|(from, to)| json!({ "from": from, "to": to })).collect();
    let word = if plan.copy { "copied" } else { "moved" };
    let mut answer =
        Answer { changed, undo: Some(plan.label.clone()), warnings: warnings(&plan), ..Answer::with(word, moves) };
    if !args.yes("dry")
        && let Some(bin) = p.carry_out(&plan)?
    {
        answer.more.insert("trash".into(), json!(bin));
    }
    Ok(answer)
}
fn warnings(plan: &Plan) -> Vec<String> {
    let guess = plan
        .guesses
        .iter()
        .map(|g| format!("{}:{} puts a name together that may be {}: {}", g.file, g.line, g.name, g.text));
    let left = plan.places.iter().filter(|p| !p.on).map(|p| {
        let why = if p.found.sure { "names something that is gone" } else { "has the same word, look at it yourself" };
        format!("{}:{} {why}: {}", p.found.file, p.found.line, p.found.text)
    });
    let unread = plan.unread.iter().map(|f| format!("{f} cannot be read right now, look at it yourself"));
    plan.notes.iter().cloned().chain(guess).chain(left).chain(unread).collect()
}
