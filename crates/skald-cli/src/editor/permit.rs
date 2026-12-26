use super::{agents, held};
use crate::{
    acts::{self, permit::Wish},
    dev::Request,
};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use skald_core::assets::Folder;
use skald_edit::{
    Project,
    actions::{Answer, Args, Fate},
};
use skald_editor::{Editor, review::Proposal};

pub(super) fn permit(ed: &mut Editor, r: &Request) -> Result<Value> {
    let wish: Wish =
        serde_json::from_value(Value::Object(r.args.clone())).context("this skald and the open editor differ")?;
    agents::answered(ed, r, true, |ed| {
        ed.review.look_again();
        if !ed.review.ways.now.asks_outside() {
            return Ok(json!({"review": Fate::None}));
        }
        let same = ed.review.proposals.waiting().find(|p| p.errand.as_ref() == Some(&wish.errand)).map(Proposal::id);
        if let Some(id) = same {
            let text = format!("nothing has happened yet, the human was asked before: {}", held::look(&id));
            return Ok(json!({"review": Fate::Waiting, "proposal": id, "warnings": [text]}));
        }
        let by = ed.docs.p.with_task(&r.by);
        let p = Proposal::new(by, "errand", Args::default(), wish.label, wish.changed, false);
        let answer = held::wait(ed, p.about(wish.about).sent(wish.errand), wish.warnings);
        let mut out = json!(answer);
        out.as_object_mut().into_iter().for_each(|o| drop(o.remove("changed")));
        Ok(out)
    })
}
pub(super) fn of_git(ed: &mut Editor, folder: &Folder, r: &Request, args: &Args) -> Result<Option<Answer>> {
    ed.review.look_again();
    if !ed.review.ways.now.asks_outside() {
        return Ok(None);
    }
    acts::checked(&r.cmd, args)?;
    let word = |key: &str| args.text(key).unwrap_or_default();
    let (label, look) = match r.cmd.as_str() {
        "git.keep" => (format!("Keep the version \"{}\"", word("text")), Some(json!({}))),
        "git.back" => {
            let what = args.text("file").map(|f| format!("Bring {f}")).unwrap_or("Bring the game".into());
            let look = json!({"version": word("version"), "now": true});
            (format!("{what} back to the version {}", word("version")), Some(look))
        }
        "git.start" => ("Begin to keep versions of the game".into(), None),
        "git.name" => (format!("Sign the versions as \"{}\"", word("name")), None),
        _ => bail!("nobody can be asked about '{}' yet. Let the human do it in the editor", r.cmd),
    };
    let about = look.map(|look| files(&mut ed.docs.p, folder, &look.into(), args.text("file"))).transpose()?;
    if about.as_ref().is_some_and(Vec::is_empty) {
        return Ok(None);
    }
    let by = ed.docs.p.with_task(&r.by);
    let p = Proposal::new(by, &r.cmd, args.clone(), label, vec![], false);
    Ok(Some(held::wait(ed, p.about(about.unwrap_or_default()), vec![])))
}
fn files(p: &mut Project, folder: &Folder, look: &Args, only: Option<&str>) -> Result<Vec<String>> {
    let answer = acts::act(p, folder, None, "git.changes", look)?;
    let all = answer.more.get("files").and_then(Value::as_array).cloned().unwrap_or_default();
    let line = |f: &Value| {
        let text = |key: &str| f[key].as_str().filter(|t| !t.is_empty()).map(String::from);
        let file = text("file").filter(|file| only.is_none_or(|only| only == file))?;
        Some([Some(file), text("how"), text("what")].into_iter().flatten().collect::<Vec<_>>().join(", "))
    };
    let unsaved = p.unsaved_files().into_iter().filter(|file| only.is_none_or(|only| only == file));
    let unsaved = unsaved.map(|file| format!("{file}, not saved yet"));
    Ok(all.iter().filter_map(line).chain(unsaved).collect())
}
