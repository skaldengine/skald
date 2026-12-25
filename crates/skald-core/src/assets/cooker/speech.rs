//! Sprachaufnahmen aufbereiten: aus dem Klang und wahlweise dem, was darin gesagt wird, werden Lippenbewegungen.
//! `speech/<name>.wav` hat seinen Text in `speech/<name>.txt`, `voice/<sprache>/<gespräch>/<schlüssel>.ogg` im Gespräch.
use super::{Cooker, stamp};
use crate::files;
use anyhow::{Context, Result, anyhow, ensure};
use skald_asset::speech::{LIPS_VERSION, Lang, Lips, lips};
use skald_sound::{RATE, Source, clip};
use skald_work::Instant;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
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

/// Eine Aufnahme
#[derive(Clone)]
pub struct Take {
    /// `<name>` für `speech/`, sonst `voice/<sprache>/<gespräch>/<schlüssel>`
    pub name: String,
    pub sound: PathBuf,
    /// Aus einem Gespräch: sein Text mit Sprache, falls beides bekannt ist. `None` = der Text liegt neben dem Klang
    pub line: Option<Option<(String, Lang)>>,
}
/// Name einer Aufnahme unter `voice/` aus ihrem Pfad
pub fn voice_name(p: &Path) -> Option<String> {
    let mut up = p.parent()?.iter().rev().filter_map(|n| n.to_str());
    let (talk, lang) = (up.next()?, up.next()?);
    Some(format!("voice/{lang}/{talk}/{}", p.file_stem()?.to_str()?))
}

impl Cooker {
    /// Alle Aufnahmen aus `speech/`: Name → Klangdatei. Im fertigen Spiel liegen sie beim Aufbereiteten.
    pub fn speeches(&self) -> BTreeMap<String, PathBuf> {
        let dirs = [self.cooked.join("speech"), self.game.join("speech")];
        let all = dirs.into_iter().flat_map(files::list).filter(|p| is_sound(p));
        all.filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p))).collect()
    }
    /// Aufnahmen der Gespräche
    pub(in crate::assets) fn voices(&self) -> Vec<PathBuf> {
        files::walk(self.game.join("voice")).into_iter().filter(|p| is_sound(p)).collect()
    }
    /// Wo die Lippen zu dieser Aufnahme liegen
    pub fn lips_file(&self, t: &Take) -> PathBuf {
        self.target(&t.sound).join("speech").join(format!("{}.lips", t.name))
    }
    /// Kennung des Stands, `None` im fertigen Spiel
    pub fn lips_key(&self, t: &Take) -> Option<String> {
        // Im Cache liegt nur Fertiges, in einem Spiel mit losen Dateien auch neben den Texten
        if files::finished() || t.sound.starts_with(&self.cooked) {
            return None;
        }
        let text = match &t.line {
            None => stamp(&t.sound.with_extension("txt")).unwrap_or_default(),
            Some(l) => l.as_ref().map_or(String::new(), |(t, l)| format!("{l:?} {t}")),
        };
        Some(format!("{LIPS_VERSION}-{}-{text}", stamp(&t.sound)?))
    }
    pub fn lips(&self, take: &Take) -> Result<Lips> {
        let (out, sound) = (self.lips_file(take), &take.sound);
        let Some(key) = self.lips_key(take) else { return Lips::load(&out) };
        if self.fresh(&out, &key) {
            return Lips::load(&out);
        }
        let t = Instant::now();
        let at = || sound.display().to_string();
        let all = Source::new(files::read(sound)?).and_then(|s| s.samples()).with_context(at)?;
        let mono: Vec<f32> = all.iter().map(|f| (f[0] + f[1]) * 0.5).collect();
        ensure!(!mono.is_empty(), "{}: the sound is empty", at());
        let text = match &take.line {
            None => script(&sound.with_extension("txt")).with_context(at)?,
            Some(l) => l.clone().map(|(t, l)| (t, Some(l))),
        };
        let l = lips(&mono, RATE as f32, text.as_ref().map(|(t, l)| (t.as_str(), *l)));
        std::fs::create_dir_all(out.parent().unwrap())?;
        l.save(&out)?;
        self.done(&out, &key)?;
        log::info!(
            "Speech {}: {:.1} s, {} sounds{}, {:.1} s",
            take.name,
            l.len(),
            l.phones().len(),
            if text.is_some() { " aligned with the text" } else { "" },
            t.elapsed().as_secs_f32()
        );
        Ok(l)
    }
}
fn is_sound(p: &Path) -> bool {
    p.extension().is_some_and(|x| clip::KINDS.iter().any(|k| x == *k))
}
