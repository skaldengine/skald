//! Sprachaufnahmen aufbereiten: aus `speech/<name>.wav` und wahlweise `speech/<name>.txt` werden Lippenbewegungen.
use super::{Cooker, stamp};
use crate::files;
use anyhow::{Context, Result, anyhow, ensure};
use kira::sound::static_sound::StaticSoundData;
use skald_asset::speech::{LIPS_VERSION, Lang, Lips, lips};
use std::{
    collections::BTreeMap,
    io::Cursor,
    path::{Path, PathBuf},
    time::Instant,
};

/// Text neben dem Klang. Eine erste Zeile `[de]` oder `[en]` legt die Sprache fest, sonst wird sie erkannt.
fn script(p: &Path) -> Result<Option<(String, Option<Lang>)>> {
    let Ok(t) = std::fs::read_to_string(p) else { return Ok(None) };
    let t = t.trim_start_matches('\u{feff}').trim();
    let Some((l, rest)) = t.strip_prefix('[').and_then(|t| t.split_once(']')) else {
        return Ok(Some((t.into(), None)));
    };
    let l = match l {
        "de" => Lang::De,
        "en" => Lang::En,
        l => return Err(anyhow!("{}: unknown language [{l}], use [de] or [en]", p.display())),
    };
    Ok(Some((rest.trim().into(), Some(l))))
}

impl Cooker {
    /// Alle Aufnahmen des Spiels: Name → Klangdatei. Im fertigen Spiel liegen sie beim Aufbereiteten.
    pub fn speeches(&self) -> BTreeMap<String, PathBuf> {
        let dirs = [self.cooked.join("speech"), self.game.join("speech")];
        let sound = |p: &PathBuf| p.extension().is_some_and(|x| x == "wav" || x == "ogg");
        let all = dirs.into_iter().flat_map(files::list).filter(sound);
        all.filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p))).collect()
    }
    /// Wo die Lippen zu dieser Aufnahme liegen
    pub fn lips_file(&self, sound: &Path) -> PathBuf {
        let n = sound.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        self.target(sound).join("speech").join(format!("{n}.lips"))
    }
    /// Kennung des Stands, `None` im fertigen Spiel
    pub fn lips_key(&self, sound: &Path) -> Option<String> {
        // Im Cache liegt nur Fertiges
        if sound.starts_with(&self.cooked) {
            return None;
        }
        let text = stamp(&sound.with_extension("txt")).unwrap_or_default();
        Some(format!("{LIPS_VERSION}-{}-{text}", stamp(sound)?))
    }
    pub fn lips(&self, sound: &Path) -> Result<Lips> {
        let out = self.lips_file(sound);
        let Some(key) = self.lips_key(sound) else { return Lips::load(&out) };
        if self.fresh(&out, &key) {
            return Lips::load(&out);
        }
        let t = Instant::now();
        let at = || sound.display().to_string();
        let data =
            StaticSoundData::from_cursor(Cursor::new(files::read(sound)?)).map_err(|e| anyhow!("{}: {e}", at()))?;
        let mono: Vec<f32> = data.frames.iter().map(|f| (f.left + f.right) * 0.5).collect();
        ensure!(!mono.is_empty(), "{}: the sound is empty", at());
        let text = script(&sound.with_extension("txt")).with_context(at)?;
        let l = lips(&mono, data.sample_rate as f32, text.as_ref().map(|(t, l)| (t.as_str(), *l)));
        std::fs::create_dir_all(out.parent().unwrap())?;
        l.save(&out)?;
        self.done(&out, &key)?;
        log::info!(
            "Speech {}: {:.1} s, {} sounds{}, {:.1} s",
            out.file_stem().unwrap_or_default().display(),
            l.len(),
            l.phones().len(),
            if text.is_some() { " aligned with the text" } else { "" },
            t.elapsed().as_secs_f32()
        );
        Ok(l)
    }
}
