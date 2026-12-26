use super::act_as;
use anyhow::{Result, bail};
use skald_core::{assets::Folder, files::personal};
use skald_edit::{
    Project,
    actions::{Agents, Args},
};

pub(super) fn agents() -> Agents {
    let text = std::fs::read_to_string(personal::notes().join("agents.toml")).unwrap_or_default();
    toml::from_str(&text).unwrap_or_default()
}
pub fn may_go(p: &mut Project, folder: &Folder, shown: Option<&str>, name: &str, args: &Args) -> Result<()> {
    let agents = agents();
    if !agents.ask_before_large_delete {
        return Ok(());
    }
    let (answer, _) = act_as(p, folder, shown, name, args, |p, args| p.rehearse(&[], name, args))?;
    let what = match (name, answer.deleted()) {
        ("file.delete", _) => "files".to_string(),
        (_, n) if agents.is_large(n, 0) => format!("{n} objects"),
        _ => return Ok(()),
    };
    bail!(
        "this deletes {what}, and no editor is open where a human could be asked. If that is what they want, say it \
         again with --yes"
    );
}
