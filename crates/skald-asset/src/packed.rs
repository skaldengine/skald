//! Gemeinsames Dateiformat von `.skm` und `.skt`: zstd-gepackt, Länge des Kopfs, Kopf als JSON, dann die Daten.
use anyhow::Result;
use serde::Serialize;
use skald_files::Stream;
use std::{
    fs::File,
    io::{BufReader, Read, Write},
    path::Path,
};

/// Name für die halbe Datei neben der fertigen. Zwei Programme, die dasselbe aufbereiten, stören einander nicht
pub fn beside(path: &Path) -> std::path::PathBuf {
    path.with_extension(format!("{}.tmp", std::process::id()))
}
/// Erst daneben schreiben, dann umbenennen: So sieht niemand eine halbe Datei.
pub(crate) fn save(path: &Path, level: i32, head: &impl Serialize, parts: &[&[u8]]) -> Result<()> {
    let head = serde_json::to_vec(head)?;
    let tmp = beside(path);
    let mut z = zstd::Encoder::new(File::create(&tmp)?, level)?;
    z.multithread(4).ok();
    z.write_all(&(head.len() as u32).to_le_bytes())?;
    z.write_all(&head)?;
    for p in parts {
        z.write_all(p)?;
    }
    z.finish()?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

/// Datei öffnen und den Kopf lesen. Der Leser steht danach am Anfang der Daten.
pub(crate) fn open(path: &Path) -> Result<(zstd::Decoder<'static, BufReader<Stream<'static>>>, Vec<u8>)> {
    let mut z = zstd::Decoder::new(skald_files::open(path)?)?;
    let mut n = [0; 4];
    z.read_exact(&mut n)?;
    let mut head = vec![0; u32::from_le_bytes(n) as usize];
    z.read_exact(&mut head)?;
    Ok((z, head))
}
