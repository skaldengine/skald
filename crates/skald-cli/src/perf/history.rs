//! `skald perf history`: frühere Messungen je Szene, was sich geändert hat, und ein Bild davon.
use super::{chart, history};
use crate::engine::measure::r2;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_work::Entry;
use std::{collections::BTreeMap, path::Path};

/// Ab so viel Unterschied zum üblichen Wert steht eine Zeile unter `changed`
const NOTABLE: f32 = 0.15;
/// Werte, die in ms gemessen werden und unter so viel nur Rauschen sind
const NOISE: f32 = 0.05;

/// `only`: Teil des Namens einer Szene
pub fn show(root: &Path, game: &str, only: Option<&str>) -> Result<Value> {
    let h = history(root, game);
    let mut groups: BTreeMap<[&str; 3], Vec<&Entry>> = BTreeMap::new();
    for e in h.all.iter().filter(|e| only.is_none_or(|o| e.scene.contains(o))) {
        groups.entry([&e.scene, &e.kind, &e.setup]).or_default().push(e);
    }
    ensure!(
        !groups.is_empty(),
        "Nothing measured yet{}. 'skald test', 'skald play --bench 20' and 'skald perf budget' write into the history",
        only.map_or(String::new(), |o| format!(" for a scene with '{o}' in its name"))
    );
    let (mut latest, mut changed) = (vec![], vec![]);
    for ([scene, kind, setup], all) in &groups {
        let Some(last) = all.last() else { continue };
        let values: BTreeMap<_, _> = last.got.values.iter().map(|(k, v)| (k, r2(*v))).collect();
        latest.push(json!({"scene": scene, "kind": kind, "setup": setup, "commit": last.commit,
            "measurements": all.len(), "values": values}));
        for (k, now) in &last.got.values {
            let Some(was) = h.usual(last, k) else { continue };
            if (now - was).abs() > (was * NOTABLE).max(if k.ends_with("_ms") { NOISE } else { 0.0 }) {
                let more = (now / was.max(1e-6) - 1.0) * 100.0;
                changed
                    .push((more.abs(), format!("{scene} ({kind}): {k} {now:.2} instead of {was:.2} ({more:+.0} %)")));
            }
        }
    }
    changed.sort_by(|a, b| b.0.total_cmp(&a.0));
    let changed: Vec<String> = changed.into_iter().map(|c| c.1).collect();
    let picture = root.join(format!("cache/perf/{game}.png"));
    chart::draw(&groups, &picture)?;
    Ok(json!({"changed": changed, "latest": latest, "images": [picture]}))
}
