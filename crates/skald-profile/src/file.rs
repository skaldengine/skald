use crate::Recording;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn folder(root: &Path, game: &str) -> PathBuf {
    root.join(format!("cache/perf/{game}"))
}
pub fn place(root: &Path, game: &str, name: &str) -> PathBuf {
    folder(root, game).join(format!("{name}.json"))
}
pub fn names(folder: &Path) -> Vec<String> {
    let all = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    let own = all.filter(|p| p.extension().is_some_and(|x| x == "json"));
    let mut names: Vec<String> = own.filter_map(|p| Some(p.file_stem()?.to_string_lossy().into_owned())).collect();
    names.sort();
    names
}
pub fn write(p: &Path, r: &Recording) -> Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).with_context(|| format!("{} cannot be created", d.display()))?;
    }
    std::fs::write(p, r.text()?).with_context(|| format!("{} cannot be written", p.display()))
}
pub fn read(p: &Path) -> Result<Recording> {
    let hint = "'skald perf record --out FILE' makes a recording";
    let text = std::fs::read_to_string(p).with_context(|| format!("{} cannot be read. {hint}", p.display()))?;
    Recording::parse(&text).with_context(|| p.display().to_string())
}
pub fn machine() -> String {
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    format!("{} {n} threads", std::env::var("PROCESSOR_IDENTIFIER").unwrap_or(std::env::consts::ARCH.into()))
}
