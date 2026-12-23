//! Klänge für das fertige Spiel packen: Aus WAV und FLAC wird Opus, etwa ein Zehntel so groß. Fertiges bleibt im Cache
//! und wird am Inhalt wiedererkannt.
use anyhow::{Context, Result};
use rayon::prelude::*;
use skald_core::{assets::Assets, audio::book::Book, files::list};
use skald_sound::{Source, clip};
use std::path::{Path, PathBuf};

/// Datei und ihr Name im Paket. Klänge des Spiels stehen hinten, sie gehen vor
pub fn cook(a: &Assets) -> Result<Vec<(PathBuf, String)>> {
    let to = a.cook.cooked.join("opus");
    std::fs::create_dir_all(&to)?;
    let bits = Book::load(a)?.master.quality.clamp(16, 256) * 1000;
    let dirs = [&a.cook.art, &a.cook.game].map(|d| list(d.join("sounds")));
    dirs.concat().par_iter().filter(|p| known(p)).map(|p| pack(p, &to, bits)).collect()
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
