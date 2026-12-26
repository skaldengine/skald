use skald_core::files::{self, Workspace};
use skald_packages::{Package, Packages, is_hidden};
use std::{collections::BTreeSet, path::Path};

const MOST: usize = 12;
const BARE: [&str; 2] = ["parts", "components"];
const QUOTED: [&str; 14] = [
    "models",
    "textures",
    "sounds",
    "characters",
    "anims",
    "effects",
    "lands",
    "sims",
    "shaders",
    "cutscenes",
    "dialogue",
    "quests",
    "materials",
    "volumes",
];

pub struct Names {
    required: Vec<String>,
    front: Vec<String>,
    bare: BTreeSet<String>,
    quoted: BTreeSet<String>,
}
impl Names {
    pub fn of(gone: &[&Package], rest: &Packages, game: &Path) -> Self {
        let front = gone.iter().flat_map(|p| ['"', '\'', '`'].map(|q| format!("{q}{}/", p.info.name))).collect();
        let required = gone.iter().map(|p| format!("@{}", p.info.name)).collect();
        let stems = |dirs: &[&str]| {
            let mut out = BTreeSet::new();
            for (p, dir) in gone.iter().flat_map(|p| dirs.iter().map(move |dir| (p, dir))) {
                for file in p.list(dir) {
                    let Some(name) = file.file_name() else { continue };
                    let there = |at: &Path| at.join(dir).join(name).is_file();
                    if !there(game) && !rest.dirs().any(there) {
                        out.extend(called(&file, dir));
                    }
                }
            }
            out
        };
        let mut quoted = stems(&QUOTED);
        quoted.extend(gone.iter().flat_map(|p| tables(&p.dir)));
        let own = tables(game);
        quoted.retain(|name| !own.contains(name));
        Self { required, front, bare: stems(&BARE), quoted }
    }
    pub fn seen(&self, game: &Path) -> Vec<String> {
        let mut out = vec![];
        let own = |p: &Path| {
            let rel = p.strip_prefix(game).unwrap_or(p);
            Workspace::is_source(game, p) && !is_hidden(rel) && !rel.starts_with("packages")
        };
        let text = |p: &Path| p.extension().is_some_and(|x| x == "toml" || x == "luau" || x == "talk");
        for file in files::walk(game).iter().filter(|p| text(p) && own(p) && !p.ends_with("game.toml")) {
            let Ok(all) = files::read_to_string(file) else { continue };
            let rel = file.strip_prefix(game).unwrap_or(file).to_string_lossy().replace('\\', "/");
            let lines = all.lines().enumerate().filter(|(_, line)| self.are_in(line));
            out.extend(lines.map(|(i, _)| format!("{rel}:{}", i + 1)));
            if out.len() > MOST {
                out.truncate(MOST);
                out.push("…".into());
                break;
            }
        }
        out
    }
    fn are_in(&self, line: &str) -> bool {
        let quoted = || line.split(['"', '\'', '`']).skip(1).any(|word| self.quoted.contains(word));
        let words = || line.split(|c: char| !c.is_alphanumeric() && c != '_');
        let ends = |rest: &str| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        let required = self.required.iter().any(|name| line.split(name.as_str()).skip(1).any(ends));
        required
            || self.front.iter().any(|f| line.contains(f))
            || quoted()
            || words().any(|word| self.bare.contains(word))
    }
}
fn called(file: &Path, dir: &str) -> Vec<String> {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let base = ["textures", "sounds"].contains(&dir).then(|| stem.rsplit_once('_')).flatten();
    let base = base.map(|(base, _)| base.to_string());
    [stem].into_iter().chain(base).collect()
}
fn tables(dir: &Path) -> Vec<String> {
    let read = |p: &Path| files::read_to_string(p).ok()?.parse::<toml::Table>().ok();
    let all = files::list(dir.join("materials")).into_iter().chain([dir.join("materials.toml")]);
    all.filter_map(|p| read(&p)).flat_map(|t| t.into_iter().map(|(name, _)| name)).collect()
}
