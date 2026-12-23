//! `skald perf hitches`: die aufgezeichneten Ruckler nachschlagen. Geht auch, wenn kein Spiel läuft.
use super::folder::folders;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::path::Path;

/// `root`: siehe `boot::notes_dir`. Ohne Nummer alle in Kürze, der jüngste zuerst, sonst einer mit allen Zeiten
pub fn list(root: &Path, nr: Option<u32>) -> Result<Value> {
    let all = folders(&root.join("hitches"));
    let read = |p: &Path| -> Result<Value> { Ok(serde_json::from_slice(&std::fs::read(p.join("hitch.json"))?)?) };
    if let Some(n) = nr {
        let (_, p) = all.iter().find(|f| f.0 == n).with_context(|| {
            let have: Vec<_> = all.iter().map(|f| f.0.to_string()).collect();
            format!(
                "There is no hitch number {n}. Recorded: {}",
                if have.is_empty() { "none".into() } else { have.join(", ") }
            )
        })?;
        let mut v = read(p)?;
        v["files"] = files(p);
        return Ok(v);
    }
    let short = |n: u32, p: &Path| {
        let v = read(p).ok()?;
        let pick = |k: &str| v[k].clone();
        Some(json!({
            "nr": n, "scene": pick("scene"), "time": pick("time"), "ms": pick("ms"), "usual_ms": pick("usual_ms"),
            "causes": pick("causes"), "folder": p,
        }))
    };
    let v: Vec<_> = all.iter().rev().filter_map(|(n, p)| short(*n, p)).collect();
    let hint = if v.is_empty() {
        "No hitches recorded. They are looked for while 'skald play' or 'skald dev' run in a window"
    } else {
        "'skald perf hitches <nr>' shows every frame. 'skald replay load <game.replay>' goes to that moment"
    };
    Ok(json!({"hitches": v, "hint": hint}))
}
fn files(p: &Path) -> Value {
    json!(
        ["picture.png", "game.replay", "hitch.json"]
            .map(|n| p.join(n))
            .into_iter()
            .filter(|p| p.exists())
            .collect::<Vec<_>>()
    )
}
