use super::source::{Online, Source};
use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use skald_core::files::Workspace;
use skald_edit::{
    Project, Value,
    actions::{Args, Change},
    json,
};
use skald_editor::projects::Shelf;
use skald_packages::{
    Lock, Locked, Places,
    choose::Allowed,
    lock, shared,
    source::{Asked, At},
};
use std::{collections::BTreeMap, env, path::PathBuf};

pub const GAME: &str = "game.toml";
pub type Wants = BTreeMap<String, Asked>;

pub struct Shop {
    pub root: Workspace,
    pub game: Result<Project, String>,
    pub at: PathBuf,
    pub store: PathBuf,
    pub source: Box<dyn Source>,
    pub recent: Vec<PathBuf>,
    pub say: fn(&str),
    pub shown: bool,
}
#[derive(Clone, Default, Deserialize)]
pub struct State {
    #[serde(default)]
    pub packages: Wants,
    #[serde(default)]
    pub allow_blocked: Vec<Allowed>,
    #[serde(skip)]
    pub lock: Lock,
}

impl Shop {
    pub fn open(root: &Workspace, game: Result<String, String>) -> Result<Self> {
        let store =
            shared().context("there is no place for packages: this computer does not say where your files are")?;
        Ok(Self {
            source: Box::new(Online::open(&store, root)?),
            game: game.map(|name| Project::new(root.game(&name))),
            root: root.clone(),
            at: env::current_dir()?,
            recent: Shelf::default().paths(),
            say: |text| eprintln!("{text}"),
            shown: false,
            store,
        })
    }
    pub fn project(&mut self) -> Result<&mut Project> {
        self.game.as_mut().map_err(|e| anyhow!("{e}"))
    }
    pub fn places(&self) -> Result<Places> {
        let game = self.game.as_ref().map_err(|e| anyhow!("{e}"))?.game();
        Ok(Places { store: Some(self.store.clone()), ..Places::new(&self.root, game) })
    }
    pub fn state(&mut self) -> Result<State> {
        let p = self.project()?;
        p.open(GAME)?;
        let text = p.text(GAME).unwrap_or_default();
        let mut state: State = toml::from_str(&text).with_context(|| format!("error in {GAME}"))?;
        if p.has(lock::FILE) {
            p.open(lock::FILE)?;
            state.lock = Lock::parse(&p.text(lock::FILE).unwrap_or_default())?;
        }
        Ok(state)
    }
    pub fn write(&mut self, label: &str, old: &State, packages: &Wants, lock: &Lock) -> Result<()> {
        let text = lock.text()?;
        let is_new = text != old.lock.text()?;
        self.project()?.transact(label, |p| {
            for name in old.packages.keys().filter(|n| !packages.contains_key(*n)) {
                enter(p, name, None)?;
            }
            for (name, asked) in packages.iter().filter(|(n, a)| old.packages.get(*n) != Some(*a)) {
                enter(p, name, Some(value(asked)))?;
            }
            if is_new && lock.package.is_empty() {
                return if p.has(lock::FILE) { p.remove_file(lock::FILE) } else { Ok(()) };
            }
            if is_new {
                p.open_or_create(lock::FILE)?;
                p.set_text(lock::FILE, &text)?;
            }
            Ok(())
        })
    }
    pub fn save(&mut self) -> Result<()> {
        let Ok(p) = &mut self.game else { return Ok(()) };
        if !p.is_dirty() {
            return Ok(());
        }
        if let Some(c) = p.save_whole()?.blocked.first() {
            bail!("{} was changed by somebody else at the same moment, nothing is written. Try again", c.file);
        }
        Ok(())
    }
}
fn enter(p: &mut Project, name: &str, new: Option<Value>) -> Result<()> {
    let root = p.root(GAME).context("game.toml is not open")?;
    let (at, path) = match p.table(GAME, "packages") {
        Some(table) => (table, name.to_string()),
        None if p.get(root, "packages").is_some() => (root, format!("packages.{name}")),
        None => {
            let Some(new) = new else { return Ok(()) };
            return p.add_table(GAME, "packages", false, json!({ name: new })).map(drop);
        }
    };
    if let Some(new) = new {
        return p.set(at, &path, new);
    }
    p.unset(at, &path)?;
    if p.source(at).is_some_and(|text| text.trim() == "[packages]") {
        p.delete(&[at.into()])?;
    }
    Ok(())
}
pub fn value(asked: &Asked) -> Value {
    match asked {
        Asked::Listed { version, from: None } => json!(version.to_string()),
        Asked::Listed { version, from: Some(list) } => json!({"version": version.to_string(), "from": list}),
        Asked::Git { address, at: At::Tag(tag) } => json!({"git": address, "tag": tag}),
        Asked::Git { address, at: At::Rev(rev) } => json!({"git": address, "rev": rev}),
        Asked::Folder(path) => json!({ "path": path }),
    }
}
pub fn changed(old: &State, packages: &Wants, lock: &Lock) -> Vec<Change> {
    let mut names: Vec<&String> = old.packages.keys().chain(packages.keys()).collect();
    names.sort();
    names.dedup();
    let told = |all: &Wants, name: &str| all.get(name).map_or(Value::Null, value);
    let change = |file: &str, key: String, old: Value, new: Value| Change {
        file: file.into(),
        key,
        old,
        new,
        ..Change::default()
    };
    let in_game = names
        .into_iter()
        .filter(|n| old.packages.get(*n) != packages.get(*n))
        .map(|name| change(GAME, format!("packages.{name}"), told(&old.packages, name), told(packages, name)));
    let in_lock = lock.package.iter().filter_map(|new| {
        let old = old.lock.get(&new.name).filter(|old| *old != new)?;
        let (a, b) = if old.from == new.from && old.version != new.version {
            (old.version.to_string(), new.version.to_string())
        } else {
            (whole(old), whole(new))
        };
        Some(change(lock::FILE, new.name.clone(), json!(a), json!(b)))
    });
    in_game.chain(in_lock).collect()
}
fn whole(l: &Locked) -> String {
    let commit = l.commit.as_ref().map(|c| format!(" commit {}", &c.to_string()[..8])).unwrap_or_default();
    format!("{l}{commit}")
}
pub fn texts(args: &Args, name: &str) -> Vec<String> {
    match args.get(name) {
        Some(Value::String(one)) => vec![one.clone()],
        Some(Value::Array(all)) => all.iter().filter_map(Value::as_str).map(String::from).collect(),
        _ => vec![],
    }
}
