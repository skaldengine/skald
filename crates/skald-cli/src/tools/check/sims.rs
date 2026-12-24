//! Simulationen prüfen: Namen, Formeln, Bilder. Wie lange eine Wirtschaft hält, zeigt `skald sim balance`.
use super::Errors;
use anyhow::{Context, Result};
use skald_core::{assets::Assets, scene::SceneDesc, sim};
use skald_sim::{Flat, Sim, SimDesc};

pub fn sims(a: &Assets, err: &mut Errors) {
    for n in a.list("sims", "toml") {
        if let Err(e) = one(a, &n).with_context(|| format!("sims/{n}.toml")) {
            err.insert(format!("{e:#}"));
        }
    }
}
/// Straßen, Höfe und Erz werden nur auf Gelände gemalt. Gibt es keins, sieht sie niemand
pub fn hints(a: &Assets) -> Vec<String> {
    if a.materials().is_ok_and(|m| m.iter().any(|(_, d)| d.special == "terrain")) {
        return vec![];
    }
    let one = |s: String| {
        let d = SceneDesc::load(a, &s).ok().filter(|d| d.land.is_none())?;
        let n = d.sim?;
        let looks = SimDesc::read(&sim::files(a, &n).ok()?, &[]).ok()?.materials();
        (!looks.is_empty()).then(|| {
            format!(
                "Hint: sims/{n}.toml paints {} onto the ground, but the ground of scenes/{s}.toml cannot show it. Give \
                 the material of the ground special = \"terrain\"",
                looks.join(", ")
            )
        })
    };
    a.list("scenes", "toml").into_iter().filter_map(one).collect()
}
/// Ein Schritt mit wenigen Leuten auf ebenem Boden übersetzt jede Formel. Auf ihrem eigenen Boden läuft sie in ihrer
/// Szene
fn one(a: &Assets, name: &str) -> Result<()> {
    let mut d = SimDesc::read(&sim::files(a, name)?, &[])?;
    if let Some(p) = &mut d.people {
        p.start = p.start.min(50);
    }
    // Auf ebenem Boden gibt es weder Wasser noch Erz: Wer eines braucht, steht hier nicht
    let part = &d.part;
    d.start.part.retain(|p| part.get(&p.kind).is_none_or(|p| !p.wet && p.digs.is_empty()));
    Sim::new(d, &Flat, 1)?.step();
    let found = sim::models(a, name)?;
    for m in SimDesc::read(&sim::files(a, name)?, &[])?.models() {
        let head = m.trim_end_matches('#');
        anyhow::ensure!(found.iter().any(|f| f.starts_with(head)), "there is no model '{m}'");
    }
    Ok(())
}
