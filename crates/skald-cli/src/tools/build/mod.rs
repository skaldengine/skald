//! `skald build`: fertiges Spiel zusammenstellen, Programm ohne Dev-Teile, dazu nur benutzte Dateien.
mod pack;
mod program;

use super::check;
use crate::boot;
use anyhow::Result;
use pack::Pack;
use serde_json::json;
use skald_core::assets::Assets;
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

pub fn build(root: &Path, game: &str, out: Option<PathBuf>) -> Result<()> {
    let t = Instant::now();
    let err = check(root, game)?;
    anyhow::ensure!(err.is_empty(), "Fix these errors first:\n{}", err.join("\n"));
    println!("Checked ({:.0} s). Building the program …", t.elapsed().as_secs_f32());
    let exe = program::program(root)?;
    let mut a = Assets::open(root, game)?;
    // Alles aufbereiten und jeden Shader übersetzen, auch wenn der Dev-Modus noch nie lief
    let gpu = boot::gpu(None, false, root)?;
    let mut r = boot::renderer(&gpu, root)?;
    let need = a.needs(None)?;
    a.upload(&mut r, &need)?;
    let title = file_name(&a.info.title).unwrap_or(game.into());
    let dist = out.unwrap_or_else(|| root.join("dist").join(&title));
    clear(&dist)?;
    let p = Pack { dist: &dist };
    p.copy(&exe, &format!("{title}{}", std::env::consts::EXE_SUFFIX))?;
    p.texts(game, &a)?;
    p.shaders(root, &r)?;
    p.art(&a, &r, &need)?;
    p.sources(&a)?;
    p.sounds(&a)?;
    std::fs::write(dist.join("skald.pack"), serde_json::to_vec(&json!({"game": game}))?)?;
    report(&dist, t);
    Ok(())
}
/// Der Titel wird zum Dateinamen, manche Zeichen darf Windows dort nicht haben
fn file_name(title: &str) -> Option<String> {
    let t = title.replace(|c: char| c.is_control() || "<>:\"/\\|?*".contains(c), " ");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(t.trim_matches('.').to_string()).filter(|t| !t.is_empty())
}
/// Alten Stand löschen, aber nie einen Ordner mit fremden Dateien
fn clear(dist: &Path) -> Result<()> {
    if !dist.exists() {
        return Ok(());
    }
    anyhow::ensure!(
        dist.join("skald.pack").exists() || std::fs::read_dir(dist)?.next().is_none(),
        "{} contains other files, nothing was deleted. Choose another folder with --out",
        dist.display()
    );
    Ok(std::fs::remove_dir_all(dist)?)
}
/// Größe des Ordners und seine größten Dateien ausgeben
fn report(dist: &Path, t: Instant) {
    let mut all = vec![];
    sizes(dist, &mut all);
    all.sort();
    let sum: u64 = all.iter().map(|x| x.0).sum();
    println!(
        "Done in {:.0} s: {} ({:.2} GB, {} files)",
        t.elapsed().as_secs_f32(),
        dist.display(),
        sum as f64 / 1e9,
        all.len()
    );
    for (b, p) in all.iter().rev().take(5) {
        println!("  {:6} MB  {}", b >> 20, p.strip_prefix(dist).unwrap_or(p).display());
    }
}
fn sizes(d: &Path, out: &mut Vec<(u64, PathBuf)>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            sizes(&p, out);
        } else {
            out.push((e.metadata().map_or(0, |m| m.len()), p));
        }
    }
}
