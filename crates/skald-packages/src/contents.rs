mod script;

use crate::{Manifest, tree};
use anyhow::{Context, Result};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub const LARGEST: u64 = 512 << 20;
pub const NETWORK: [&str; 25] = [
    "goods",
    "match",
    "match/board",
    "match/board/bag",
    "match/board/hall",
    "match/board/heard",
    "match/client",
    "match/crew",
    "match/drive",
    "match/fair",
    "match/flow",
    "match/hits",
    "match/honours",
    "match/lobby",
    "match/loot",
    "match/news",
    "match/online",
    "match/places",
    "match/ranks",
    "match/replay",
    "match/server",
    "match/trials",
    "match/veil",
    "net",
    "race/online",
];
pub static ENDINGS: [&str; 20] = [
    "toml", "luau", "slang", "md", "txt", "json", "csv", "talk", "glb", "skraw", "png", "jpg", "webp", "ktx2", "ies",
    "wav", "ogg", "flac", "ttf", "otf",
];
const BARE: &str = "LICENSE";
static KINDS: [(&str, &[&str]); 5] = [
    ("scripts", &["luau"]),
    ("shaders", &["slang"]),
    ("models", &["glb", "skraw"]),
    ("textures", &["png", "jpg", "webp", "ktx2"]),
    ("sounds", &["wav", "ogg", "flac"]),
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Contents {
    pub files: Vec<File>,
    pub bytes: u64,
    pub brings: BTreeMap<String, u32>,
    pub uses: Vec<String>,
    pub hidden: Vec<String>,
    pub problems: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct File {
    pub path: String,
    pub bytes: u64,
}

impl Contents {
    pub fn read(dir: &Path) -> Result<Self> {
        let tree = tree::read(dir)?;
        let (mut files, mut network) = (vec![], false);
        for path in tree.files {
            let at = dir.join(&path);
            let cannot = || format!("{} cannot be read", at.display());
            let low = path.to_ascii_lowercase();
            network |= low == "net.toml" || low.starts_with("net/");
            if let Some(kind) = ending(&path).filter(|e| !network && ["luau", "toml", "talk"].contains(e)) {
                network = script::asks_for_network(kind, &fs::read(&at).with_context(cannot)?);
            }
            let bytes = fs::metadata(&at).with_context(cannot)?.len();
            files.push(File { path, bytes });
        }
        let readable =
            |path: &String| ending(path).is_some_and(|e| ENDINGS.contains(&e) && !["md", "txt"].contains(&e));
        Ok(Self {
            bytes: files.iter().map(|f| f.bytes).sum(),
            brings: brings(files.iter().map(|f| f.path.as_str())),
            uses: if network { vec!["network".into()] } else { vec![] },
            hidden: tree.hidden.into_iter().filter(readable).collect(),
            problems: problems(files.iter().map(|f| (f.path.as_str(), f.bytes))),
            files,
        })
    }
    pub fn unsaid(&self, info: &Manifest) -> Vec<&str> {
        let unsaid = self.uses.iter().filter(|u| info.format >= 2 && !info.uses.contains(u));
        unsaid.map(String::as_str).collect()
    }
    pub fn unfound<'a>(&self, info: &'a Manifest) -> Vec<&'a str> {
        info.uses.iter().filter(|u| !self.uses.contains(u)).map(String::as_str).collect()
    }
    pub fn all_uses(&self, info: &Manifest) -> Vec<String> {
        let unfound = self.unfound(info).into_iter().map(String::from);
        self.uses.iter().cloned().chain(unfound).collect()
    }
}
pub fn brings<'a>(paths: impl IntoIterator<Item = &'a str>) -> BTreeMap<String, u32> {
    let mut found: BTreeMap<String, u32> = KINDS.iter().map(|k| (k.0.to_string(), 0)).collect();
    for path in paths.into_iter().filter(|p| !p.starts_with("bots/")) {
        let kind = KINDS.iter().find(|k| ending(path).is_some_and(|e| k.1.contains(&e)));
        if let Some(count) = kind.and_then(|k| found.get_mut(k.0)) {
            *count += 1;
        }
    }
    found
}
pub fn problems<'a>(files: impl IntoIterator<Item = (&'a str, u64)>) -> Vec<String> {
    let (mut paths, mut found, mut bytes) = (BTreeSet::new(), BTreeSet::new(), 0u64);
    for (path, size) in files {
        bytes = bytes.saturating_add(size);
        found.extend(name_problem(path));
        if !paths.insert(path) {
            found.insert(format!("{path:?} is there twice"));
        }
    }
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    for path in &paths {
        let ends = path.match_indices('/').map(|m| m.0).chain([path.len()]);
        for part in ends.map(|end| &path[..end]) {
            let other = *seen.entry(part.to_lowercase()).or_insert(part);
            if other != part {
                found.insert(format!("{other:?} and {part:?} differ only in capital letters, rename one"));
            }
            if part.len() < path.len() && paths.contains(part) {
                found.insert(format!("{part:?} is a file and a folder"));
            }
        }
    }
    if !paths.contains("package.toml") {
        found.insert("package.toml is missing at the top".into());
    }
    if bytes > LARGEST {
        found.insert(format!("the files are larger than {} MB together", LARGEST >> 20));
    }
    found.into_iter().collect()
}
fn name_problem(path: &str) -> Option<String> {
    if path.split('/').any(|part| part.starts_with('.') && part.trim_matches('.') != "") {
        return Some(format!("{path:?} begins with a dot, so the sum of the package does not cover it. Take it out"));
    }
    if !path.split('/').all(good_part) {
        return Some(format!("{path:?} cannot be a name here, use a-z, A-Z, 0-9, '_', '-' and '.'"));
    }
    if path.split('/').any(is_device) {
        return Some(format!("{path:?} has a name that Windows keeps for itself, rename it"));
    }
    let name = path.rsplit('/').next().unwrap_or_default();
    if name != BARE && !ending(name).is_some_and(|e| ENDINGS.contains(&e)) {
        let all = ENDINGS.join(" ");
        return Some(format!("{path:?} is not a kind of file a package may have, allowed are {all} and {BARE}"));
    }
    None
}
fn good_part(part: &str) -> bool {
    let good = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    part.bytes().next().is_some_and(good)
        && part.bytes().all(|b| good(b) || b == b'-' || b == b'.')
        && !part.ends_with('.')
}
pub(crate) fn is_device(part: &str) -> bool {
    let name = part.split('.').next().unwrap_or_default().to_ascii_lowercase();
    let port = |s: &str| name.strip_prefix(s).is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit());
    ["con", "prn", "aux", "nul"].contains(&name.as_str()) || port("com") || port("lpt")
}
fn ending(path: &str) -> Option<&str> {
    path.rsplit('/').next()?.rsplit_once('.').map(|n| n.1)
}

#[cfg(test)]
mod tests;
