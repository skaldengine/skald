//! `skald text`: Texte zum Übersetzen herausgeben, wieder einlesen und prüfen.
mod check;
mod csv;
mod file;
mod ids;
mod scripts;

pub use check::{Kind, issues};

use super::check::screens;
use anyhow::{Context, Result, bail, ensure};
use file::Entry;
use skald_core::files::Workspace;
use skald_core::{
    assets::Assets,
    scene::CutDesc,
    texts::{Table, line_key, read_table},
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// Write texts/<language>.toml with every text of the game. Finished translations stay
    Export {
        /// Languages, default: all in game.toml
        languages: Vec<String>,
        /// Write a table for spreadsheets to cache/texts/<language>.csv instead
        #[arg(long)]
        csv: bool,
    },
    /// Read translations from a .csv or .toml file into texts/<language>.toml
    Import {
        file: PathBuf,
        /// Language, default: the name of the file
        #[arg(long)]
        language: Option<String>,
    },
    /// Find missing, outdated, broken and too long translations and letters the fonts do not have
    Check {
        languages: Vec<String>,
        /// Missing and outdated translations count as errors too
        #[arg(long)]
        strict: bool,
    },
    /// Give every line in dialogue/ a fixed #id, so that its translation survives when the text is corrected
    Ids,
}

pub fn run(root: &Workspace, game: &str, c: &Cmd) -> Result<()> {
    let a = Assets::open(root, game)?;
    match c {
        Cmd::Export { languages, csv } => export(root, &a, &pick(&a, languages)?, *csv),
        Cmd::Import { file, language } => import(&a, file, language.as_deref()),
        Cmd::Check { languages, strict } => report(&a, &pick(&a, languages)?, *strict),
        Cmd::Ids => ids::pin(&a),
    }
}
/// Ein Text des Spiels, wie er übersetzt wird
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub key: String,
    /// Wer es sagt oder wofür es ist
    pub note: String,
    pub text: String,
}
/// Alle Texte in der Reihenfolge, in der sie in den Dateien stehen
pub fn sources(a: &Assets) -> Result<Vec<Source>> {
    let mut out: Vec<Source> = vec![];
    let mut seen = BTreeSet::new();
    let mut put = |key: String, note: String, text: String| {
        if seen.insert(key.clone()) {
            out.push(Source { key, note, text });
        }
    };
    for (k, t) in a.texts.base() {
        put(k.clone(), "text".into(), t.clone());
    }
    let tables = a.texts.languages.iter().map(|l| table(a, l)).collect::<Result<Vec<_>>>()?;
    for (k, t) in a.texts.brought().iter().filter(|(k, _)| tables.iter().any(|t| t.contains_key(*k))) {
        put(k.clone(), "text".into(), t.clone());
    }
    for (key, note, text) in a.kit.desc.loading.texts() {
        put(key, note, text);
    }
    let story = skald_core::story::Story::load(a)?;
    for (key, note, text) in story.texts() {
        put(key, note, text);
    }
    for n in a.list("cutscenes", "toml") {
        // Fehler darin meldet `skald check`
        let Ok(d) = a.toml::<CutDesc>(&format!("cutscenes/{n}.toml")) else { continue };
        for (who, text, id) in d.lines() {
            let key = id.map_or_else(|| line_key(who, text), String::from);
            put(format!("cutscene.{n}.{key}"), who.into(), text.into());
            if !who.is_empty() {
                put(format!("cutscene.who.{}", line_key("", who)), "name".into(), who.into());
            }
        }
    }
    for f in screens::files(a) {
        let Some(s) = a.text(&f).ok().and_then(|t| skald_screen::read(&f, &t).ok()) else { continue };
        s.phrases().into_iter().for_each(|p| put(p.key, f.clone(), p.text));
    }
    for (key, script, text) in scripts::texts(a) {
        put(key, script, text);
    }
    Ok(out)
}
fn pick(a: &Assets, want: &[String]) -> Result<Vec<String>> {
    let t = &a.texts;
    let all: Vec<_> = t.languages.iter().filter(|l| **l != t.source).cloned().collect();
    ensure!(!all.is_empty(), "game.toml names no other language. Example: languages = [\"{}\", \"de\"]", t.source);
    if let Some(l) = want.iter().find(|l| !all.contains(l)) {
        bail!("'{l}' is not a language to translate into. Available in game.toml: {}", all.join(", "));
    }
    Ok(if want.is_empty() { all } else { want.to_vec() })
}
fn table(a: &Assets, lang: &str) -> Result<Table> {
    let f = a.texts.file(lang);
    if f.exists() { read_table(f) } else { Ok(Table::new()) }
}

fn export(root: &Workspace, a: &Assets, languages: &[String], csv: bool) -> Result<()> {
    let all = sources(a)?;
    for l in languages {
        let path = a.texts.file(l);
        let entries = file::merge(&all, file::read(&path, &table(a, l)?)?);
        let done = entries.iter().filter(|e| e.used && !e.text.is_empty()).count();
        let to = if csv { root.join("cache/texts").join(format!("{l}.csv")) } else { path };
        let body = if csv { csv::write(&entries) } else { file::write(l, &a.texts.source, &entries) };
        skald_edit::write(&to, &body)?;
        println!("{}: {done} of {} texts are translated", to.display(), all.len());
    }
    Ok(())
}
fn import(a: &Assets, from: &Path, language: Option<&str>) -> Result<()> {
    let stem = from.file_stem().unwrap_or_default().to_string_lossy();
    let l = &pick(a, &[language.unwrap_or(&stem).to_string()])?[0];
    let new: Vec<(String, String)> = if from.extension().is_some_and(|x| x == "csv") {
        csv::read(&std::fs::read_to_string(from).with_context(|| from.display().to_string())?)?
    } else {
        read_table(from.into())?.into_iter().collect()
    };
    let all = sources(a)?;
    let path = a.texts.file(l);
    let mut entries = file::merge(&all, file::read(&path, &table(a, l)?)?);
    let (mut changed, mut unknown) = (0, vec![]);
    for (k, t) in new.into_iter().filter(|n| !n.1.is_empty()) {
        skald_core::texts::message::parse(&t).with_context(|| format!("text '{k}'"))?;
        match entries.iter_mut().find(|e| e.used && e.key == k) {
            Some(e) => {
                changed += (e.text != t) as usize;
                // Übersetzt wurde nach dem jetzigen Ausgangstext
                *e = Entry { text: t, from: e.now.clone(), ..e.clone() };
            }
            None => unknown.push(k),
        }
    }
    skald_edit::write(&path, &file::write(l, &a.texts.source, &entries))?;
    println!("{}: {changed} texts changed", path.display());
    for k in unknown {
        println!("  '{k}' is not a text of this game and was skipped");
    }
    Ok(())
}
fn report(a: &Assets, languages: &[String], strict: bool) -> Result<()> {
    let all = sources(a)?;
    let mut bad = 0;
    for l in languages {
        let list = issues(a, &all, l)?;
        let open = list.iter().filter(|i| i.kind == Kind::Missing).count();
        println!("{l}: {} of {} texts are translated", all.len() - open, all.len());
        for i in &list {
            println!("  {i}");
        }
        bad += list.iter().filter(|i| i.is_error() || strict && i.kind != Kind::Unused).count();
    }
    ensure!(bad == 0, "{bad} problem{} found", if bad == 1 { "" } else { "s" });
    Ok(())
}
