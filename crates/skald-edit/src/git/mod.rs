mod lines;
mod now;
mod repo;
mod run;
mod start;
mod words;

pub use repo::Version;

use crate::{
    Project,
    actions::{Action, Answer, Arg, Args, Effect, Kind},
};
use Effect::{Reads, Runs};
use anyhow::{Result, bail, ensure};
use repo::Repo;
use run::Git;
use serde_json::{Value, json};
use std::path::Path;

const VERSION: &str = "The start of its number from 'git history', or last";
const NAME: &str = "Your name. Everybody who gets the project can read it";
const MAIL: Arg = Arg::flag("mail", Kind::Text, "Your e-mail address, if it may stand in every version");
const FILE: Arg = Arg::flag("file", Kind::Text, "Only this file, for example scenes/start.toml");

pub const STATE: Action = Action {
    name: "git.state",
    help: "Show whether the game keeps versions, how much changed since the last one and what hinders the next",
    args: &[],
    effect: Reads,
    run: Some(|p, args| read(p, "git.state", args)),
};
pub const CHANGES: Action = Action {
    name: "git.changes",
    help: "List what changed since the last version, or what a version changed, file by file",
    args: &[
        Arg::may("version", Kind::Text, VERSION),
        FILE,
        Arg::flag("now", Kind::YesNo, "Compare that version with the files as they are now"),
    ],
    effect: Reads,
    run: Some(|p, args| read(p, "git.changes", args)),
};
pub const HISTORY: Action = Action {
    name: "git.history",
    help: "List the versions of the game, the newest first",
    args: &[FILE, Arg::flag("limit", Kind::Number, "At most this many, usually 30")],
    effect: Reads,
    run: Some(|p, args| read(p, "git.history", args)),
};
pub const KEEP: Action = Action {
    name: "git.keep",
    help: "Keep the game as it is now as a version, on this computer only",
    args: &[Arg::must("text", Kind::Text, "What changed, in a few words")],
    effect: Runs,
    run: Some(|p, args| write(p, "git.keep", args)),
};
pub const BACK: Action = Action {
    name: "git.back",
    help: "Bring the game back to a version. What is not kept yet is kept first, and no version is lost",
    args: &[Arg::must("version", Kind::Text, VERSION), FILE],
    effect: Runs,
    run: Some(|p, args| write(p, "git.back", args)),
};
pub const START: Action = Action {
    name: "git.start",
    help: "Begin to keep versions of the game, and keep the first one",
    args: &[Arg::flag("name", Kind::Text, NAME), MAIL],
    effect: Runs,
    run: Some(|p, args| write(p, "git.start", args)),
};
pub const WHO: Action = Action {
    name: "git.name",
    help: "Say whose versions these are, for this game only",
    args: &[Arg::must("name", Kind::Text, NAME), MAIL],
    effect: Runs,
    run: Some(|p, args| write(p, "git.name", args)),
};

pub fn act(game: &Path, name: &str, args: &Args) -> Result<Answer> {
    let value = match name {
        "git.state" => state(game)?,
        "git.changes" => changes(game, args)?,
        "git.history" => history(game, args)?,
        "git.keep" => keep(game, args)?,
        "git.back" => back(game, args)?,
        "git.start" => start::start(game, args)?,
        "git.name" => start::name(game, args)?,
        _ => bail!("there is no command '{name}'"),
    };
    let mut more = Args::from(value).0;
    let warnings = more.remove("warnings").and_then(|w| serde_json::from_value(w).ok()).unwrap_or_default();
    Ok(Answer { warnings, more, ..Answer::default() })
}
fn read(p: &mut Project, name: &str, args: &Args) -> Result<Answer> {
    let mut answer = act(p.game(), name, args)?;
    let unsaved = p.unsaved_files();
    if !unsaved.is_empty() && name != "git.history" {
        answer.warnings.push(format!("not saved yet and not looked at: {}", unsaved.join(", ")));
    }
    Ok(answer)
}
fn write(p: &mut Project, name: &str, args: &Args) -> Result<Answer> {
    ensure!(!p.is_open(), "somebody is moving something at this moment, try again");
    if p.is_dirty() {
        let saved = p.save()?;
        if let Some(c) = saved.blocked.first() {
            bail!("{} was changed on both sides, decide that first in the history of the editor", c.file);
        }
    }
    let game = p.game().to_path_buf();
    let done = act(&game, name, args);
    let seen = p.refresh()?;
    let mut answer = done?;
    answer.warnings.extend(seen.errors.iter().map(|(file, e)| format!("{file} cannot be read: {e}")));
    Ok(answer)
}

fn state(game: &Path) -> Result<Value> {
    if !Git::installed() {
        return Ok(json!({"installed": false, "started": false}));
    }
    let Some(repo) = Repo::find(game)? else {
        return Ok(json!({"installed": true, "started": false, "by": Repo::who(&Git::at(game))?}));
    };
    let now = repo.now()?;
    let last = repo.versions(None, 1)?.pop();
    Ok(json!({
        "installed": true,
        "started": true,
        "by": Repo::who(&repo.git)?,
        "branch": now.branch,
        "last": last,
        "changed": now.files.len(),
        "hindered": repo.hindered(&now)?,
    }))
}
fn changes(game: &Path, args: &Args) -> Result<Value> {
    let repo = Repo::open(game)?;
    let file = args.text("file");
    let version = args.text("version").map(|v| repo.version(v)).transpose()?;
    let (old, new) = match &version {
        Some(v) if args.yes("now") => (v.version.clone(), None),
        Some(v) => (repo.before(&v.version)?, Some(v.version.as_str())),
        None if repo.has_versions()? => ("HEAD".into(), None),
        None => (repo.nothing()?, None),
    };
    let files = repo.between(&old, new, file)?;
    let mut out = match file {
        Some(file) => {
            let Some(how) = files.get(file) else { bail!("{file} did not change") };
            words::one(&repo, &old, new, file, *how)?
        }
        None => json!({"files": words::list(&repo, &old, new, &files)?}),
    };
    if let Some(version) = version {
        out["version"] = json!(version);
    }
    Ok(out)
}
fn history(game: &Path, args: &Args) -> Result<Value> {
    let repo = Repo::open(game)?;
    let most = args.number("limit").unwrap_or(30.0).max(1.0) as usize;
    Ok(json!({"versions": repo.versions(args.text("file"), most)?}))
}
fn keep(game: &Path, args: &Args) -> Result<Value> {
    let repo = Repo::open(game)?;
    let text = args.text("text").unwrap_or_default();
    ensure!(!text.trim().is_empty(), "say in a few words what changed");
    let now = repo.ready()?;
    ensure!(!now.files.is_empty(), "nothing has changed since the last version");
    let (version, warnings) = repo.keep(&now, text)?;
    Ok(json!({"version": version, "files": now.files.len(), "warnings": warnings}))
}
fn back(game: &Path, args: &Args) -> Result<Value> {
    let repo = Repo::open(game)?;
    let file = args.text("file");
    let now = repo.ready()?;
    let to = repo.version(args.text("version").unwrap_or_default())?;
    let lost = repo.in_the_way(&to.version, file)?;
    if let Some(first) = lost.first() {
        bail!(
            "{first} is in that version, but today's file of this name is not kept, because .gitignore leaves it out. \
             Move it away first, then nothing is lost"
        );
    }
    let files = repo.between(&to.version, None, file)?;
    let what = file.unwrap_or("the game");
    ensure!(!files.is_empty(), "{what} is already as it was in \"{}\"", to.text);
    let mut warnings = vec![];
    let before = if now.files.is_empty() {
        None
    } else {
        let (version, more) = repo.keep(&now, &format!("Before going back to \"{}\"", to.text))?;
        warnings = more;
        Some(version)
    };
    let done = repo.put_back(&to.version, file).and_then(|_| {
        let what = file.map(|f| format!(" for {f}")).unwrap_or_default();
        repo.commit(&format!("Back to \"{}\"{what}", to.text))
    });
    if let Err(e) = done {
        let kept = before.map(|v| format!(". What you had is safe as version {}", v.version)).unwrap_or_default();
        bail!("going back did not work: {e:#}{kept}");
    }
    let files: Vec<&String> = files.keys().collect();
    Ok(json!({
        "version": repo.version("last")?, "to": to, "before": before, "files": files, "warnings": warnings,
    }))
}
