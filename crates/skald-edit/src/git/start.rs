use super::{repo::Repo, run::Git};
use crate::actions::Args;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{fs, path::Path};

const MADE: [&str; 2] = ["/cache", "/dist"];

pub fn start(game: &Path, args: &Args) -> Result<Value> {
    let found = Repo::find(game)?;
    if let Some(repo) = &found {
        let above = if repo.prefix.is_empty() { "" } else { ", together with the folder around it" };
        ensure!(
            !repo.has_versions()?,
            "the game keeps versions already{above}. Keep the next one with: skald git keep"
        );
    }
    let git = Git::at(game);
    if args.text("name").is_none() && Repo::who(&git)?.is_none() {
        bail!("Git does not know your name yet. Say it: skald git start --name \"Your name\"");
    }
    leave_out(game)?;
    if found.is_none() {
        let own = git.yes(&["config", "--get", "init.defaultBranch"])?;
        git.text(if own { &["init", "-q"] } else { &["-c", "init.defaultBranch=main", "init", "-q"] })?;
    }
    if args.text("name").is_some() {
        name(game, args)?;
    }
    let repo = Repo::open(game)?;
    let now = repo.ready()?;
    let (version, warnings) = repo.keep(&now, "The first version")?;
    Ok(json!({"version": version, "files": now.files.len(), "warnings": warnings}))
}
pub fn name(game: &Path, args: &Args) -> Result<Value> {
    let repo = Repo::open(game)?;
    let fits = |t: &str| !t.trim().is_empty() && !t.contains(['<', '>', '\n']);
    let name = args.text("name").unwrap_or_default().trim();
    let mail = args.text("mail").unwrap_or("none").trim();
    ensure!(fits(name) && fits(mail), "a name is needed, and neither < nor > may stand in it");
    repo.git.text(&["config", "--local", "user.name", name])?;
    repo.git.text(&["config", "--local", "user.email", mail])?;
    Ok(json!({"by": name}))
}
fn leave_out(game: &Path) -> Result<()> {
    let file = game.join(".gitignore");
    let old = fs::read_to_string(&file).unwrap_or_default();
    let has = |made: &str| old.lines().any(|l| l.trim().trim_matches('/') == made.trim_matches('/'));
    let missing: Vec<&str> = MADE.into_iter().filter(|made| !has(made)).collect();
    if missing.is_empty() {
        return Ok(());
    }
    let gap = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
    fs::write(&file, format!("{old}{gap}{}\n", missing.join("\n"))).with_context(|| format!("{}", file.display()))
}
