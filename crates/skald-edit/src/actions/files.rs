use super::{Answer, Args, Change};
use crate::{Place, Plan, Project, Shelf};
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
    let plan = p.plan_delete(&[text(args, "file")?.into()], None);
    ensure!(!plan.moves.is_empty(), "{}", plan.refusals.join(". "));
    let one = |u: &Place| {
        let u = &u.found;
        json!({ "file": u.file, "line": u.line, "text": u.text, "sure": u.sure })
    };
    Ok(Answer { warnings: warnings(&plan), ..Answer::with("uses", plan.places.iter().map(one).collect()) })
}
pub(super) fn go(p: &mut Project, args: &Args) -> Result<Answer> {
    let (from, mut to) = (text(args, "file")?, text(args, "to")?.to_string());
    if to.ends_with('/') {
        to.push_str(from.rsplit('/').next().unwrap_or(from));
    }
    let plan = p.plan_move(&[(from.into(), to)]);
    carry(p, plan, args)
}
pub(super) fn delete(p: &mut Project, args: &Args) -> Result<Answer> {
    let plan = p.plan_delete(&[text(args, "file")?.into()], args.text("instead"));
    carry(p, plan, args)
}
pub(super) fn folder(p: &mut Project, args: &Args) -> Result<Answer> {
    let path = text(args, "path")?;
    if args.yes("dry") {
        p.may_make(path)?
    } else {
        p.make_folder(path)?
    }
    let changed = vec![Change { key: "folder".into(), new: path.into(), file: path.into(), ..Change::default() }];
    Ok(Answer { changed, undo: Some(format!("New folder {path}")), ..Answer::default() })
}
fn text<'a>(args: &'a Args, name: &str) -> Result<&'a str> {
    args.text(name).with_context(|| format!("'{name}' is missing"))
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
    let shift = |(from, to): &(String, Option<String>)| Change {
        key: "file".into(),
        old: from.clone().into(),
        new: to.clone().into(),
        file: from.clone(),
        ..Change::default()
    };
    let changed = plan.places.iter().filter(|u| u.on).map(change).chain(plan.moves.iter().map(shift)).collect();
    let moves = plan.moves.iter().map(|(from, to)| json!({ "from": from, "to": to })).collect();
    let answer =
        Answer { changed, undo: Some(plan.label.clone()), warnings: warnings(&plan), ..Answer::with("moved", moves) };
    if !args.yes("dry") {
        p.carry_out(&plan)?;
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
