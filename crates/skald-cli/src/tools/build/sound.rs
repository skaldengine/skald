//! Klänge für das fertige Spiel packen: Aus WAV und FLAC wird Opus, etwa ein Zehntel so groß. Fertiges bleibt im Cache
//! und wird am Inhalt wiedererkannt.
use anyhow::{Context, Result};
use rayon::prelude::*;
use skald_core::{assets::Assets, audio::book::Book, files::list};
use skald_sound::{Source, clip};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    slice::from_ref,
};

/// Datei und ihr Name im Paket
pub fn cook(a: &Assets) -> Result<Vec<(PathBuf, String)>> {
    let to = a.cook.cooked.join("opus");
    std::fs::create_dir_all(&to).with_context(|| format!("The folder {} cannot be created", to.display()))?;
    let bits = Book::load(a)?.master.quality.clamp(16, 256) * 1000;
    // In derselben Reihenfolge wie beim Entwickeln, siehe `Assets::sounds`
    let [game, art] = [&a.cook.game, &a.cook.art].map(|d| list(d.join("sounds")));
    let packs = a.packs.list.iter().map(|p| p.list("sounds"));
    first([game].into_iter().chain(packs).chain([art]))
        .par_iter()
        .filter(|p| known(p))
        .map(|p| pack(p, &to, bits))
        .collect()
}
/// Gibt es einen Klang in mehreren Ordnern, zählt der erste mit allen seinen Fassungen
fn first(dirs: impl Iterator<Item = Vec<PathBuf>>) -> Vec<PathBuf> {
    let (mut seen, mut all) = (BTreeSet::new(), vec![]);
    for mut files in dirs {
        files.retain(|p| clip::names_in(from_ref(p)).iter().all(|n| !seen.contains(n)));
        seen.extend(clip::names_in(&files));
        all.extend(files);
    }
    all
}
fn known(p: &Path) -> bool {
    p.extension().is_some_and(|x| clip::KINDS.iter().any(|k| x.eq_ignore_ascii_case(k)))
}
fn pack(p: &Path, to: &Path, bits: u32) -> Result<(PathBuf, String)> {
    let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wav") || x.eq_ignore_ascii_case("flac")) {
        return Ok((p.into(), name));
    }
    let bytes = std::fs::read(p).with_context(|| p.display().to_string())?;
    let stem = p.file_stem().unwrap_or_default().to_string_lossy();
    let out = to.join(format!("{stem}-{:016x}.opus", print(&bytes, bits)));
    if !out.exists() {
        let s = Source::new(bytes).with_context(|| p.display().to_string())?;
        let c = s.channels();
        let o = clip::encode(&s.samples()?, c, (bits * c as u32) as i32).with_context(|| p.display().to_string())?;
        let half = out.with_extension(format!("{}.part", std::process::id()));
        std::fs::write(&half, o)?;
        std::fs::rename(&half, &out)?;
    }
    Ok((out, format!("{stem}.opus")))
}
/// Fingerabdruck von Inhalt und Güte (FNV-1a)
fn print(b: &[u8], bits: u32) -> u64 {
    let mix = |h: u64, x: &u8| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3);
    bits.to_le_bytes().iter().chain(b).fold(0xcbf2_9ce4_8422_2325, mix)
}

#[test]
fn the_first_folder_with_a_sound_wins_with_all_its_versions() {
    let own = |v: &[&str]| v.iter().map(PathBuf::from).collect::<Vec<_>>();
    let dirs =
        [own(&["g/step_1.wav"]), own(&["p/bell.ogg"]), own(&["a/bell.wav", "a/step_1.wav", "a/step_2.wav", "a/x.wav"])];
    assert_eq!(first(dirs.into_iter()), own(&["g/step_1.wav", "p/bell.ogg", "a/x.wav"]));
}
