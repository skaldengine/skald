use super::{
    Answer, Args, Change,
    files::{left, shown},
};
use crate::{Named, Project, Use, Uses, What, json};
use anyhow::{Result, bail, ensure};

const KIND: Named = Named::Material;

pub(super) fn uses(p: &Project, name: &str) -> Answer {
    let found = p.uses(KIND, name);
    let mut warnings = unread(&found);
    warnings.extend(worn(p, name));
    Answer { warnings, ..Answer::with("uses", found.all.iter().map(shown).collect()) }
}
pub(super) fn go(p: &mut Project, name: &str, to: &str, args: &Args) -> Result<Answer> {
    let from = format!("{}:{name}", KIND.title());
    if to.ends_with(".toml") {
        let label = format!("Move {name} to {to}");
        carry(p, args, &label, |p| p.move_material(name, to))?;
        return Ok(Answer { undo: Some(label), ..Answer::with("moved", json!([{ "from": from, "to": to }])) });
    }
    let to = own(to)?;
    stays(p, name, "Make a copy under the new name and paint it on instead")?;
    let found = p.uses(KIND, name);
    let sure: Vec<Use> = found.sure().cloned().collect();
    let label = format!("Rename {name} to {to}");
    carry(p, args, &label, |p| p.rename_asset(KIND, name, to, &sure))?;
    let moved = json!([{ "from": from, "to": format!("{}:{to}", KIND.title()) }]);
    Ok(Answer {
        changed: sure.iter().map(|u| change(u, to)).collect(),
        undo: Some(label),
        warnings: doubts(&found),
        ..Answer::with("moved", moved)
    })
}
pub(super) fn copy(p: &mut Project, name: &str, to: &str, args: &Args) -> Result<Answer> {
    let to = own(to)?;
    let label = format!("Copy {name} to {to}");
    carry(p, args, &label, |p| p.copy_asset(KIND, name, to))?;
    let [from, to] = [name, to].map(|n| format!("{}:{n}", KIND.title()));
    Ok(Answer { undo: Some(label), ..Answer::with("copied", json!([{ "from": from, "to": to }])) })
}
pub(super) fn delete(p: &mut Project, name: &str, args: &Args) -> Result<Answer> {
    let instead = args.text("instead").map(own).transpose()?;
    if let Some(other) = instead {
        p.what(&format!("{}:{other}", KIND.title()))?;
    }
    stays(p, name, "Change it instead, or give the models another material first")?;
    let found = p.uses(KIND, name);
    let sure: Vec<Use> = found.sure().filter(|u| !u.is_slot()).cloned().collect();
    let (file, ids) = p.material(name)?;
    let text: String = ids.iter().filter_map(|id| p.source(*id)).collect();
    let label = format!("Delete the material {name}");
    let bin = if args.yes("dry") { None } else { Some(p.keep_text(&file, &text)?) };
    carry(p, args, &label, |p| p.delete_asset(KIND, name, instead, &sure))?;
    let moved = json!([{ "from": format!("{}:{name}", KIND.title()), "to": null }]);
    let mut answer = Answer { undo: Some(label), warnings: doubts(&found), ..Answer::with("moved", moved) };
    match instead {
        Some(other) => answer.changed = sure.iter().map(|u| change(u, other)).collect(),
        None => answer.warnings.splice(0..0, left(sure.iter())).for_each(drop),
    }
    if let Some(bin) = bin {
        answer.more.insert("trash".into(), json!(bin));
    }
    Ok(answer)
}
fn own(name: &str) -> Result<&str> {
    match name.split_once(':') {
        Some((kind, name)) if What::is_material(kind) => Ok(name),
        Some((kind, _)) => bail!("A {} is no {kind}, write only the new name", KIND.title()),
        None => Ok(name),
    }
}
fn stays(p: &Project, name: &str, instead: &str) -> Result<()> {
    ensure!(
        p.models_with(name).is_empty(),
        "Models of this game carry the name {name} inside their files: {}. {instead}",
        p.models_with(name).join(", ")
    );
    Ok(())
}
fn worn(p: &Project, name: &str) -> Option<String> {
    let all = p.models_with(name);
    (!all.is_empty()).then(|| format!("Models carry this name inside their files: {}", all.join(", ")))
}
fn carry(p: &mut Project, args: &Args, label: &str, run: impl FnOnce(&mut Project) -> Result<()>) -> Result<()> {
    if args.yes("dry") {
        p.begin(label);
        let done = run(p);
        p.cancel();
        return done;
    }
    save(p)?;
    run(p)?;
    save(p)
}
fn save(p: &mut Project) -> Result<()> {
    let saved = p.save()?;
    ensure!(saved.blocked.is_empty(), "Both sides changed {}, decide that first", saved.blocked[0].file);
    Ok(())
}
fn change(u: &Use, to: &str) -> Change {
    Change { old: u.text.clone().into(), new: to.into(), file: u.file.clone(), line: u.line, ..Change::default() }
}
fn unread(found: &Uses) -> Vec<String> {
    found.unread.iter().map(|f| format!("{f} cannot be read right now, look at it yourself")).collect()
}
fn doubts(found: &Uses) -> Vec<String> {
    let unsure = found.all.iter().filter(|u| !u.sure);
    let unsure = unsure.map(|u| format!("{}:{} has the same word, look at it yourself: {}", u.file, u.line, u.text));
    unsure.chain(unread(found)).collect()
}
