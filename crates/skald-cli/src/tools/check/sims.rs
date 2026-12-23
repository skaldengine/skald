//! Simulationen prüfen: Namen, Formeln, Bilder. Wie lange eine Wirtschaft hält, zeigt `skald sim balance`.
use super::Errors;
use anyhow::{Context, Result};
use skald_core::{assets::Assets, sim};
use skald_sim::{Flat, Sim, SimDesc};

pub fn sims(a: &Assets, err: &mut Errors) {
    for n in a.list("sims", "toml") {
        if let Err(e) = one(a, &n).with_context(|| format!("sims/{n}.toml")) {
            err.insert(format!("{e:#}"));
        }
    }
}
/// Ein Schritt mit wenigen Leuten auf ebenem Boden übersetzt jede Formel. Auf ihrem eigenen Boden läuft sie in ihrer
/// Szene
fn one(a: &Assets, name: &str) -> Result<()> {
    let mut d = SimDesc::read(&sim::files(a, name)?, &[])?;
    if let Some(p) = &mut d.people {
        p.start = p.start.min(50);
    }
    Sim::new(d, &Flat, 1)?.step();
    let found = sim::models(a, name)?;
    for m in SimDesc::read(&sim::files(a, name)?, &[])?.models() {
        let head = m.trim_end_matches('#');
        anyhow::ensure!(found.iter().any(|f| f.starts_with(head)), "there is no model '{m}'");
    }
    Ok(())
}
