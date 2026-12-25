//! Waffen, Fähigkeiten und Partien: falsche Schlüssel, fehlende Modelle und Klänge.
use super::{Errors, sounds::Sounds};
use crate::engine::idle;
use anyhow::{Context, Result};
use serde::Deserialize;
use skald_core::{assets::Assets, audio::book::Book, effects::Library, script::Game};

/// Was `skald/arms/check` findet. Zu jedem Namen, wo er steht
#[derive(Deserialize, Default)]
#[serde(default)]
struct Found {
    wrong: Vec<String>,
    models: Vec<(String, String)>,
    sounds: Vec<(String, String)>,
    effects: Vec<(String, String)>,
}

pub fn arms(a: &Assets, sounds: &Sounds, err: &mut Errors) -> Result<()> {
    if ["weapons", "abilities", "matches", "rides"].iter().all(|d| a.list(d, "toml").is_empty()) {
        return Ok(());
    }
    let mut game = Game::new(a, &a.info.start, Default::default())?;
    game.tick(a, idle(), [1920, 1080])?;
    let mut v = game.script.json("return require('skald/arms/check').all()")?;
    // Eine leere Luau-Tabelle kommt als Objekt an
    if let Some(o) = v.as_object_mut() {
        o.retain(|_, v| v.is_array());
    }
    let f: Found = serde_json::from_value(v).context("skald/arms/check")?;
    err.extend(f.wrong);
    if !a.list("matches", "toml").is_empty() {
        let v = game.script.json("return { wrong = require('skald/match/desc').check() }")?;
        err.extend(v["wrong"].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(String::from)));
    }
    for (m, at) in f.models {
        if !a.cook.has_mesh(&m) {
            err.insert(format!("{at}: there is no model '{m}' in models/"));
        }
    }
    let fx = Library::load(a)?;
    for (n, at) in f.effects {
        if let Err(e) = fx.get(&n) {
            err.insert(format!("{at}: [flash] shell: {e:#}"));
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
