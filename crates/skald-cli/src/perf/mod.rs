//! Rechenzeit, Speicher und Grenzen: was `skald perf`, `skald test` und `--bench` gemeinsam haben.
#[cfg(feature = "dev")]
mod chart;
pub mod cores;
#[cfg(feature = "dev")]
pub mod history;

use crate::engine::measure::r2;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::assets::Assets;
use skald_work::{Entry, History, Measured, Over, Table, Tally};
use std::{
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

/// Datei mit den Grenzen im Ordner des Spiels
pub const BUDGET: &str = "budget.toml";
/// Spalten von `rows`
pub const COLUMNS: [&str; 7] = ["part", "ms", "longest_ms", "calls", "allocations", "other_cores_ms", "kb"];

/// Abschnitte als Zeilen, jeder mit dem Weg zu ihm: `step/characters/poses`. Kürzere als `least` ms fehlen
pub fn rows(t: &Tally, least: f32) -> Vec<Value> {
    let mut way: Vec<&str> = vec![];
    let line = |r: &skald_work::Row| {
        way.truncate(r.depth);
        way.push(r.name);
        let name = if r.depth == 0 || way[0] != "frame" { way.join("/") } else { way[1..].join("/") };
        let (ms, longest) = (r2(r.ms), r2(r.longest_ms));
        (r.ms >= least)
            .then(|| json!([name, ms, longest, r2(r.calls), r.allocs.round(), r2(r.helped_ms), r.kb.round()]))
    };
    t.rows().iter().filter_map(line).collect()
}
/// Die Grenzen des Spiels, leer ohne Datei
pub fn limits(a: &Assets) -> Result<Table> {
    if !a.has(BUDGET) {
        return Ok(Table::default());
    }
    Table::parse(&a.text(BUDGET)?).with_context(|| format!("{}", a.game.join(BUDGET).display()))
}
/// Alle Messungen eines Spiels
pub fn history(root: &Path, game: &str) -> History {
    History::open(&root.join(format!("cache/perf/{game}.jsonl")))
}
pub fn entry(root: &Path, kind: &str, scene: &str, setup: String, got: Measured) -> Entry {
    let when = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let commit = commit(root).unwrap_or_default();
    Entry { when, kind: kind.into(), scene: scene.into(), setup, machine: machine(), commit, got }
}
fn machine() -> String {
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    format!("{} {n} threads", std::env::var("PROCESSOR_IDENTIFIER").unwrap_or(std::env::consts::ARCH.into()))
}
/// Stand des Quelltexts, ohne `git` zu starten
fn commit(root: &Path) -> Option<String> {
    let read = |p: PathBuf| std::fs::read_to_string(p).ok();
    let at = root.join(".git");
    // In einem zweiten Arbeitsordner ist `.git` eine Datei, die auf den echten Ordner zeigt
    let git = read(at.clone()).and_then(|t| Some(PathBuf::from(t.strip_prefix("gitdir:")?.trim()))).unwrap_or(at);
    let head = read(git.join("HEAD"))?;
    let id = match head.trim().strip_prefix("ref: ") {
        None => head.trim().to_string(),
        Some(r) => {
            let common = read(git.join("commondir")).map_or(git.clone(), |c| git.join(c.trim()));
            let packed = || {
                let all = read(common.join("packed-refs"))?;
                all.lines().find_map(|l| l.strip_suffix(r).map(|l| l.trim().to_string()))
            };
            read(common.join(r)).map(|t| t.trim().to_string()).or_else(packed)?
        }
    };
    id.get(..8).map(String::from)
}
/// Was über der Grenze liegt, als Sätze. Ist ein Schritt zu lang, steht dabei, woran es liegt
pub fn sentences(over: &[Over], got: &Measured) -> Vec<String> {
    let mut parts: Vec<_> = got.parts.iter().collect();
    parts.sort_by(|a, b| b.1.total_cmp(a.1));
    let most: Vec<_> = parts.iter().take(4).map(|(n, ms)| format!("{n} {ms:.2}")).collect();
    let line = |o: &Over| {
        let why = o.what.starts_with("step") && !most.is_empty();
        if why { format!("{o} ({})", most.join(", ")) } else { o.to_string() }
    };
    over.iter().map(line).collect()
}
/// Megabyte im Hauptspeicher: `ram_mb` gehört nur diesem Programm
pub fn ram() -> Value {
    let (r, mb) = (skald_work::ram(), |b: u64| b >> 20);
    json!({"private": mb(r.private), "resident": mb(r.resident), "peak": mb(r.peak),
        "allocated": mb(skald_work::held())})
}

/// Beginn des Programms, für die Zeit bis zum ersten Bild des Spiels
static BORN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
pub fn born() -> Instant {
    *BORN.get_or_init(Instant::now)
}
