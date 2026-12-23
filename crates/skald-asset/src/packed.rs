//! Gemeinsames Dateiformat von `.skm` und `.skt`: zstd-gepackt, Länge des Kopfs, Kopf als JSON, dann die Daten.
use anyhow::Result;
use skald_files::Stream;
use std::{
    io::{BufReader, Read},
    path::Path,
};

/// Erst daneben schreiben, dann umbenennen: So sieht niemand eine halbe Datei.
#[cfg(test)]
pub(crate) fn save(path: &Path, level: i32, head: &impl serde::Serialize, parts: &[&[u8]]) -> Result<()> {
    use std::io::Write;
    let head = serde_json::to_vec(head)?;
    let tmp = path.with_extension("tmp");
    let mut z = zstd::Encoder::new(std::fs::File::create(&tmp)?, level)?;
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
