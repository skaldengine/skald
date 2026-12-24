//! Sprachaufnahmen: `voice/<sprache>/<gespräch>/<schlüssel>.ogg` oder `.wav`. Ihre Länge bestimmt, wie lange eine Zeile
//! steht, deshalb ist sie bekannt, bevor etwas klingt, auch ohne Lautsprecher.
use crate::files;
use rayon::prelude::*;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// Gespräch/Schlüssel → Datei und Sekunden
pub type Voices = HashMap<String, (PathBuf, f32)>;

/// Aufnahmen einer Sprache. Was fehlt, kommt aus der Ausgangssprache
pub fn load(game: &Path, talks: &[String], lang: &str, source: &str) -> Voices {
    let mut out = Voices::new();
    for l in [lang, source] {
        let all: Vec<(String, PathBuf)> = talks
            .iter()
            .flat_map(|t| files::list(game.join("voice").join(l).join(t)).into_iter().map(move |p| (t, p)))
            .filter(|(_, p)| p.extension().is_some_and(|x| x == "ogg" || x == "wav"))
            .filter_map(|(t, p)| Some((format!("{t}/{}", p.file_stem()?.to_str()?), p)))
            .filter(|(k, _)| !out.contains_key(k))
            .collect();
        let read = |(k, p): (String, PathBuf)| {
            let secs = files::read(&p).ok().and_then(|b| length(&b));
            if secs.is_none() {
                log::warn!("{} is not a WAV or Ogg Vorbis file", p.display());
            }
            Some((k, (p, secs?)))
        };
        out.extend(all.into_par_iter().filter_map(read).collect::<Vec<_>>());
    }
    out
}
fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
/// Sekunden, aus den Köpfen gelesen
fn length(b: &[u8]) -> Option<f32> {
    let (n, rate) = measured(b)?;
    Some(n as f32 / rate as f32)
}
/// Eine Aufnahme, in der nichts mehr zu hören ist: ein paar Bytes, die genauso lang dauern. Für Server, dort zählt nur,
/// wie lange eine Zeile steht. `None`: Diese Datei liest auch sonst niemand
pub fn silent(b: &[u8]) -> Option<Vec<u8>> {
    let (n, rate) = measured(b)?;
    Some([&b"\x01vorbis"[..], &[0; 5], &rate.to_le_bytes(), b"OggS", &[0; 2], &n.to_le_bytes()].concat())
}
/// Wie viele Einheiten, und wie viele davon in eine Sekunde gehen
fn measured(b: &[u8]) -> Option<(u64, u32)> {
    if b.starts_with(b"RIFF") {
        let (mut at, mut rate) = (12, 0);
        while let (Some(id), Some(n)) = (b.get(at..at + 4), word(b, at + 4)) {
            match id {
                b"fmt " => rate = word(b, at + 16)?,
                b"data" => return (rate > 0).then(|| ((n as usize).min(b.len() - at - 8) as u64, rate)),
                _ => {}
            }
            at += 8 + n as usize + (n % 2) as usize;
        }
        return None;
    }
    // Die letzte Seite nennt, das wievielte Sample sie beendet
    let head = b.windows(7).take(200).position(|w| w == b"\x01vorbis")?;
    let rate = word(b, head + 12)?;
    let last = b.windows(4).rposition(|w| w == b"OggS")?;
    let n = u64::from_le_bytes(b.get(last + 6..last + 14)?.try_into().ok()?);
    (rate > 0).then_some((n, rate))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn length_comes_from_the_header() {
        let mut b = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        b.extend(8000u32.to_le_bytes());
        b.extend(16000u32.to_le_bytes());
        b.extend(b"\x02\0\x10\0data");
        b.extend(8000u32.to_le_bytes());
        b.extend(vec![0; 8000]);
        assert_eq!(length(&b), Some(0.5));
        assert_eq!(length(b"RIFFx"), None);
        let s = silent(&b).unwrap();
        assert!(s.len() < 40 && length(&s) == Some(0.5) && silent(&s).as_ref() == Some(&s));
        assert_eq!(silent(b"RIFFx"), None);
    }
}
