//! Rezepte: eine TOML-Datei, die aus vielen Aufnahmen eine Bibliothek macht. So bleibt nachvollziehbar, woher jede
//! Bewegung stammt, und alles lässt sich noch einmal bauen.
use super::{
    Loaded,
    take::{TakeDesc, build, speed},
};
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde::Deserialize;
use skald_asset::motion::{Library, Skeleton, Take};
use skald_core::files::Workspace;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Recipe {
    /// Name der Bibliothek
    library: String,
    /// Ordner der Dateien, vom Projekt aus. Ohne: neben dem Rezept
    folder: Option<PathBuf>,
    /// Für alle Spiele: nach `cache/art/motions` statt in den Ordner des Spiels
    #[serde(default)]
    shared: bool,
    /// Auch `moves/<name>.toml` schreiben, wie beim Einlesen ohne Rezept
    #[serde(default)]
    moves: bool,
    source: BTreeMap<String, SourceDesc>,
    #[serde(default)]
    take: Vec<TakeDesc>,
}
#[derive(Clone, Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct SourceDesc {
    pub file: PathBuf,
    /// Name der Animation in einer glTF-Datei
    pub clip: Option<String>,
    /// Vergleichshaltung: Sekunde in dieser Datei oder in `ref_file`
    #[serde(rename = "ref")]
    pub stand: Option<f32>,
    pub ref_file: Option<PathBuf>,
    /// Die Datei ist für genau diesen Körper gemacht: Ihre Ruhelage gilt, nichts wird aus der Bewegung geschätzt
    #[serde(default)]
    pub exact: bool,
    /// Skald-Knochen → Name in der Datei, wo die Erkennung nicht reicht
    #[serde(default)]
    pub bones: BTreeMap<String, String>,
    /// Knochen der Datei, die ein Ding sind: `weapon`, `sheath`
    #[serde(default)]
    pub things: BTreeMap<String, String>,
    /// Woher und unter welcher Lizenz, steht in der fertigen Datei
    pub credit: String,
}

pub fn run(root: &Workspace, dir: &Path, file: &Path) -> Result<()> {
    let what = || file.display().to_string();
    let r: Recipe = toml::from_str(&std::fs::read_to_string(file).with_context(what)?).with_context(what)?;
    let base = r.folder.map_or(file.parent().unwrap_or(Path::new(".")).to_path_buf(), |f| root.join(f));
    let named = crate::names::name_ok(&r.library);
    ensure!(named, "{}: library = '{}' can only have a–z, digits, _ and -", file.display(), r.library);
    ensure!(!r.take.is_empty(), "{}: there is no [[take]]", file.display());
    for t in &r.take {
        ensure!(
            r.source.contains_key(&t.source),
            "take '{}': the source '{}' is missing. Available: {:?}",
            t.name,
            t.source,
            r.source.keys().collect::<Vec<_>>()
        );
    }
    let used: Vec<(&String, &SourceDesc)> =
        r.source.iter().filter(|s| r.take.iter().any(|t| t.source == *s.0)).collect();
    let made: Vec<Vec<(usize, Take, f32)>> = used
        .par_iter()
        .map(|(name, d)| {
            let l = Loaded::open(&base, d).with_context(|| format!("source '{name}'"))?;
            let mine = r.take.iter().enumerate().filter(|t| t.1.source == **name);
            mine.map(|(i, t)| {
                let raw = build(&l.source, &l.fit, t, &d.credit).with_context(|| format!("take '{}'", t.name))?;
                let v = speed(&raw);
                Ok((i, Take::pack(&raw, &l.fit.skel, t.error * 0.001)?, v))
            })
            .collect()
        })
        .collect::<Result<_>>()?;
    let mut all: Vec<_> = made.into_iter().flatten().collect();
    all.sort_by_key(|t| t.0);
    let mut lib = Library::new(Skeleton::human());
    for (_, t, v) in all {
        ensure!(!lib.takes.contains_key(&t.name), "the take '{}' exists twice", t.name);
        super::report(&t, v);
        lib.add(t);
    }
    super::save(&if r.shared { root.join("cache/art") } else { dir.to_path_buf() }, &r.library, &lib)?;
    if r.moves {
        super::graph::write(dir, &r.library, &lib, &lib.takes.keys().cloned().collect())?;
    }
    Ok(())
}
