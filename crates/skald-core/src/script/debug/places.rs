use super::super::{files::all_std, require};
use skald_packages::Packages;
use std::path::{Path, PathBuf};

fn plain(p: &Path) -> String {
    let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let s = p.to_string_lossy().replace('\\', "/");
    s.strip_prefix("//?/").map(String::from).unwrap_or(s)
}
fn below(dir: &Path, whole: &str) -> Option<String> {
    let dir = plain(dir);
    let (head, tail) = (whole.get(..dir.len())?, whole.get(dir.len()..)?);
    let same = if cfg!(windows) { head.eq_ignore_ascii_case(&dir) } else { head == dir };
    tail.strip_prefix('/').filter(|_| same).map(String::from)
}

pub fn name_of(packs: &Packages, file: &Path) -> Option<String> {
    let whole = plain(file);
    for p in packs.list.iter() {
        let Some(rest) = below(&p.dir, &whole) else { continue };
        let name = &p.info.name;
        return match rest.strip_prefix("scripts/") {
            Some(f) => Some(format!("scripts/{name}/{f}")),
            None => rest.starts_with("parts/").then(|| format!("scripts/{name}/{rest}")),
        };
    }
    below(&packs.game, &whole).filter(|r| r.ends_with(".luau"))
}

pub fn path_of(packs: &Packages, name: &str) -> Option<PathBuf> {
    if name.starts_with("skald/") {
        return None;
    }
    let module = name.strip_prefix("scripts/").and_then(|n| n.strip_suffix(".luau"));
    let p = module.map_or_else(|| packs.path(name), |n| require::found(packs, n)).ok()?;
    p.is_file().then(|| std::path::absolute(&p).unwrap_or(p))
}

pub fn text_of(name: &str) -> Option<&'static str> {
    let n = name.strip_suffix(".luau").unwrap_or(name);
    match n {
        "skald/prelude" => Some(include_str!("../../../lua/prelude.luau")),
        "skald/debug" => Some(include_str!("shim.luau")),
        "skald/store" => Some(include_str!("../../../lua/store.luau")),
        _ => all_std().find(|(k, _)| *k == n).map(|(_, t)| *t),
    }
}
