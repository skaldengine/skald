use anyhow::{Context, Result};
use notify::{RecursiveMode, Watcher};
use skald_core::{cars::model_of, files::Workspace};
use std::{
    collections::BTreeMap,
    fmt,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, channel},
    time::{Duration, Instant},
};

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Kind {
    Shader,
    Materials,
    Anims,
    World,
    Components,
    Sim,
    Fabrics,
    Sound,
    Art(Art),
}
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Art {
    Model(String),
    Set(String),
}
impl fmt::Display for Art {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Art::Model(n) => write!(f, "model {n}"),
            Art::Set(n) => write!(f, "texture {n}"),
        }
    }
}

fn inner(p: &Path) -> &Path {
    let mut c = p.components();
    c.next();
    c.as_path()
}
fn within<'a>(game: &Path, packages: &Path, p: &'a Path) -> Option<&'a Path> {
    let own = p.strip_prefix(game).ok().map(|r| r.strip_prefix("packages").map_or(r, inner));
    own.or_else(|| p.strip_prefix(packages).ok().map(inner))
}
fn named(game: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(game.join("game.toml")).unwrap_or_default();
    let info = text.parse::<toml::Table>().unwrap_or_default();
    let packages = info.get("packages").and_then(toml::Value::as_table).into_iter().flat_map(|p| p.values());
    packages.filter_map(|p| Some(skald_packages::straight(&game.join(p.get("path")?.as_str()?)))).collect()
}

fn model_in(within: Option<&Path>, p: &Path) -> Option<String> {
    let all: Vec<_> = within.unwrap_or(p).components().collect();
    let at = match within {
        Some(_) => 0,
        None => all.iter().rposition(|c| c.as_os_str() == "models")?,
    };
    all.get(at).filter(|c| c.as_os_str() == "models")?;
    let rest: PathBuf = all[at + 1..].iter().collect();
    Some(rest.with_extension("").to_str()?.replace('\\', "/"))
}

fn is_component(p: &Path) -> bool {
    p.parent().is_some_and(|d| d == Path::new("scripts/components") || d == Path::new("components"))
}

pub struct Files {
    game: PathBuf,
    packages: PathBuf,
    named: Vec<PathBuf>,
    changed: Receiver<PathBuf>,
    _watch: notify::RecommendedWatcher,
    open: BTreeMap<PathBuf, Instant>,
    since: Option<Instant>,
    pub rested: f32,
    pub late: Duration,
}
impl Files {
    pub fn watch(root: &Workspace, game: &str) -> Result<Self> {
        let game = root.game(game);
        let (tx, changed) = channel();
        let mut w = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            if let Ok(e) = e
                && !matches!(e.kind, notify::EventKind::Access(_))
            {
                e.paths.into_iter().for_each(|p| drop(tx.send(p)));
                skald_editor::wake::now();
            }
        })?;
        w.watch(&game, RecursiveMode::Recursive)
            .with_context(|| format!("The files in {} cannot be watched for changes", game.display()))?;
        let packages = root.join("packages");
        if !root.is_single() && packages.exists() {
            w.watch(&packages, RecursiveMode::Recursive)?;
        }
        let named = named(&game);
        for dir in named.iter().filter(|d| d.is_dir()) {
            w.watch(dir, RecursiveMode::Recursive)?;
        }
        for dir in skald_core::files::lent(&game).iter().map(|n| game.join(n)).filter(|d| d.is_dir()) {
            w.watch(&dir, RecursiveMode::Recursive)?;
        }
        w.watch(&root.engine("shaders"), RecursiveMode::NonRecursive)?;
        for d in ["models", "textures", "sounds", "motions"].iter().filter(|_| !root.is_single()) {
            let d = root.join("cache/art").join(d);
            std::fs::create_dir_all(&d)?;
            w.watch(&d, RecursiveMode::NonRecursive)?;
        }
        Ok(Self {
            game,
            packages,
            named,
            changed,
            _watch: w,
            open: BTreeMap::new(),
            since: None,
            rested: 0.0,
            late: Duration::ZERO,
        })
    }
    pub fn collect(&mut self) {
        while let Ok(p) = self.changed.try_recv() {
            if self.kind(&p).is_some() {
                self.since.get_or_insert_with(Instant::now);
                self.open.insert(p, Instant::now());
            }
        }
    }
    pub fn is_idle(&self) -> bool {
        self.open.is_empty()
    }
    pub fn touched(&mut self) -> bool {
        self.collect();
        let done = !self.open.is_empty() && self.open.values().all(|t| t.elapsed() > Duration::from_millis(300));
        if done {
            self.open.clear();
        }
        done
    }
    pub fn settled(&mut self) -> Option<Vec<PathBuf>> {
        self.collect();
        let wait = |p: &Path| {
            let text = p.extension().is_some_and(|e| ["toml", "luau", "talk", "slang"].iter().any(|x| e == *x));
            let usual = Duration::from_millis(if text { 120 } else { 500 });
            if self.kind(p) == Some(Kind::Materials) { usual.max(self.late) } else { usual }
        };
        if self.open.iter().any(|(p, t)| t.elapsed() < wait(p)) {
            return None;
        }
        if let Some(t) = self.since.take() {
            self.rested = t.elapsed().as_secs_f32();
        }
        Some(std::mem::take(&mut self.open).into_keys().collect())
    }
    pub fn within<'a>(&self, p: &'a Path) -> Option<&'a Path> {
        let named = || self.named.iter().find_map(|dir| p.strip_prefix(dir).ok());
        within(&self.game, &self.packages, p).or_else(named)
    }
    pub fn kind(&self, p: &Path) -> Option<Kind> {
        let ext = p.extension()?.to_str()?;
        let stem = p.file_stem()?.to_str()?.to_string();
        if p.starts_with(&self.game) && !Workspace::is_source(&self.game, p) {
            return None;
        }
        if let Some(r) = self.within(p) {
            let top = r.components().next()?.as_os_str().to_str()?;
            return match (top, ext) {
                ("materials.toml", _) | ("materials", "toml") => Some(Kind::Materials),
                ("anims" | "moves" | "faces", "toml") => Some(Kind::Anims),
                ("speech", "wav" | "ogg" | "txt") => Some(Kind::Sound),
                ("tracks", "toml") => Some(Kind::Art(Art::Model(model_of(&stem)))),
                ("packages.lock", _) => Some(Kind::World),
                ("pictures" | "imports.toml" | "assets.toml", _) => None,
                ("scripts" | "components", "luau") if is_component(r) && !self.is_plain(p, r) => Some(Kind::Components),
                ("shaders", "slang" | "toml") => Some(Kind::Shader),
                ("sims", "toml") => Some(Kind::Sim),
                ("fabrics.toml", _) | ("fabrics", "toml") => Some(Kind::Fabrics),
                (_, "toml" | "luau" | "talk" | "cube") | ("ui" | "fonts" | "sprites" | "tiles" | "maps", _) => {
                    Some(Kind::World)
                }
                _ => self.raw(p, ext, stem),
            };
        }
        if ext == "slang" { Some(Kind::Shader) } else { self.raw(p, ext, stem) }
    }
    fn is_plain(&self, p: &Path, inside: &Path) -> bool {
        inside.starts_with("components") && p.strip_prefix(&self.game).is_ok_and(|r| r.starts_with("components"))
    }
    fn raw(&self, p: &Path, ext: &str, stem: String) -> Option<Kind> {
        match ext {
            "skraw" => Some(Kind::Art(Art::Model(model_in(self.within(p), p).unwrap_or(stem)))),
            "png" if p.parent()?.ends_with("textures") => Some(Kind::Art(Art::Set(stem.rsplit_once('_')?.0.into()))),
            "wav" | "ogg" | "opus" | "flac" | "mp3" => Some(Kind::Sound),
            "skmo" => Some(Kind::Anims),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_way_inside_the_game_counts() {
        let (game, packages) = (Path::new("effects/my game"), Path::new("scenes/packages"));
        let at = |p: &str| within(game, packages, Path::new(p)).map(Path::to_path_buf);
        assert_eq!(at("effects/my game/scripts/start.luau"), Some("scripts/start.luau".into()));
        assert_eq!(at("effects/my game/packages/rain/effects/drip.toml"), Some("effects/drip.toml".into()));
        assert_eq!(at("scenes/packages/rain/scripts/rain.luau"), Some("scripts/rain.luau".into()));
        assert_eq!(at("shaders/water.slang"), None);
    }
    #[test]
    fn a_model_in_a_folder_keeps_its_path_as_its_name() {
        let own = |p: &str| model_in(Some(Path::new(p)), &Path::new("games/g").join(p));
        assert_eq!(own("models/houses/barn.skraw").as_deref(), Some("houses/barn"));
        assert_eq!(own("models/old/models/barn.skraw").as_deref(), Some("old/models/barn"));
        assert_eq!(own("example/barn.skraw"), None);
        let shared = |p: &str| model_in(None, Path::new(p));
        assert_eq!(shared("models/skald/cache/art/models/houses/barn.skraw").as_deref(), Some("houses/barn"));
        assert_eq!(shared("cache/art/barn.skraw"), None);
    }
    #[test]
    fn a_component_is_told_from_other_scripts() {
        let is = |p: &str| is_component(Path::new(p));
        assert!(is("scripts/components/door.luau") && is("components/door.luau"));
        assert!(!is("scripts/door.luau") && !is("scripts/components/more/door.luau"));
    }
}
