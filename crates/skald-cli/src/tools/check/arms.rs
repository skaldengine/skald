//! Waffen, Fähigkeiten und Partien: falsche Schlüssel, fehlende Modelle und Klänge.
use super::{Errors, sounds::Sounds};
use crate::engine::idle;
use anyhow::{Context, Result};
use skald_core::{
    assets::Assets,
    audio::book::Book,
    effects::Library,
    script::{Findings, Game, check_of},
};

pub fn arms(a: &Assets, sounds: &Sounds, err: &mut Errors) -> Result<()> {
    if ["weapons", "abilities", "matches", "rides"].iter().all(|d| a.list(d, "toml").is_empty()) {
        return Ok(());
    }
    let mut game = Game::new(a, &a.info.start, Default::default())?;
    game.tick(a, idle(), [1920, 1080])?;
    let v = game.script.json("return require('skald/arms/check').all()")?;
    let mut f = Findings::read(v).context("skald/arms/check")?;
    f.effects.iter_mut().for_each(|(_, at)| at.push_str(": [flash] shell"));
    if !a.list("matches", "toml").is_empty() {
        let v = game.script.json("return { wrong = require('skald/match/desc').check() }")?;
        err.extend(v["wrong"].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(String::from)));
    }
    needed(a, sounds, f, err)
}
pub fn packages(a: &Assets, sounds: &Sounds, err: &mut Errors) {
    for p in a.packs.list.iter() {
        let found = check_of(a, p).and_then(|f| f.map_or(Ok(()), |f| needed(a, sounds, f, err)));
        if let Err(e) = found {
            err.insert(format!("{e:#}"));
        }
    }
}
fn needed(a: &Assets, sounds: &Sounds, f: Findings, err: &mut Errors) -> Result<()> {
    err.extend(f.wrong);
    for (m, at) in f.models {
        if !a.cook.has_mesh(&m) {
            err.insert(format!("{at}: there is no model '{m}' in models/"));
        }
    }
    let fx = Library::load(a)?;
    for (n, at) in f.effects {
        if let Err(e) = fx.get(&n) {
            err.insert(format!("{at}: {e:#}"));
        }
    }
    let book = Book::load(a)?;
    for (s, at) in f.sounds {
        if book.sound.get(&s).is_none_or(|r| r.files.is_empty()) {
            sounds.check(&s, &at, err);
        }
    }
    Ok(())
}
