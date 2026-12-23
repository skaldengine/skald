//! `skald compare`: feste Ansichten aus `pictures.toml` mit den gespeicherten Bildern vergleichen.
use crate::{
    engine::{
        Engine, Eye, Img, idle,
        measure::{measure, total},
    },
    see::judge::judge,
};
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_core::script::Game;
use std::path::Path;

/// `pictures.toml`: feste Ansichten, die sich nicht ungewollt ändern sollen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Pictures {
    pub picture: Vec<Picture>,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Picture {
    pub name: String,
    pub scene: String,
    /// Spielzeit in Sekunden
    #[serde(default)]
    pub at: f32,
    #[serde(default)]
    eval: String,
    pub cam: Option<Vec3>,
    pub target: Option<Vec3>,
    pub fov: Option<f32>,
    /// Auf so viel Prozent der Fläche darf ein Unterschied auffallen
    #[serde(default = "two")]
    limit: f32,
    /// Höchster mittlerer FLIP-Wert
    #[serde(default = "tenth")]
    flip: f32,
    /// Höchste Zeit auf der Grafikkarte in ms, 0 = egal
    #[serde(default)]
    max_ms: f32,
    /// Oberfläche mitvergleichen
    #[serde(default)]
    ui: bool,
}
fn two() -> f32 {
    2.0
}
fn tenth() -> f32 {
    0.1
}
/// Rückgabe: alle Bilder stimmen
pub fn compare(root: &Path, game: &str, accept: bool, only: Option<&str>, validate: bool) -> Result<bool> {
    let mut e = Engine::headless(root, game, None, [1280, 720], validate)?;
    let p: Pictures = e.a.toml("pictures.toml")?;
    if let Some(o) = only {
        let names: Vec<_> = p.picture.iter().map(|p| p.name.as_str()).collect();
        ensure!(names.contains(&o), "pictures.toml has no picture '{o}'. Available: {}", names.join(", "));
    }
    let gold = e.a.game.join("pictures");
    let mut good = true;
    for p in p.picture.iter().filter(|p| only.is_none_or(|o| o == p.name)) {
        let (img, ms) = p.shoot(&mut e)?;
        // Die Prüfschicht bremst, ihre Zeiten sagen nichts
        let slow = !validate && p.max_ms > 0.0 && ms > p.max_ms;
        let note = if slow { format!(", too slow: limit {} ms", p.max_ms) } else { String::new() };
        good &= !slow;
        let f = gold.join(format!("{}.png", p.name));
        if accept || !f.exists() {
            img.save(&f)?;
            println!("NEW     {:<16} {ms:5.1} ms{note}", p.name);
            continue;
        }
        let old = Img::load(&f)?;
        if [old.w, old.h] != [img.w, img.h] {
            println!("FAILED  {:<16} the stored picture has another size. Replace it with --accept", p.name);
            good = false;
            continue;
        }
        let v = judge(&old, &img);
        let bad = v.seen * 100.0 > p.limit || v.flip > p.flip;
        good &= !bad;
        let word = if bad || slow { "FAILED" } else { "OK    " };
        let (flip, seen) = (v.flip, v.seen * 100.0);
        println!("{word}  {:<16} FLIP {flip:.3}, visible on {seen:.2} % of the picture, {ms:5.1} ms{note}", p.name);
        if bad {
            if let Some(c) = &v.cause {
                println!("        {c}");
            }
            for s in &v.spots {
                println!("        {} {:?}, FLIP {:.2}: {}", s.at, s.rect, s.flip, s.cause);
            }
            let o = root.join(format!("cache/compare/{}.png", p.name));
            Img::sheet(&[old, img, v.map], 2).save(&o)?;
            println!("        old, new, difference: {}", o.display());
        }
    }
    Ok(good)
}
impl Picture {
    /// Der Blick des Spiels in einer Szene
    pub(super) fn plain(scene: &str, at: f32) -> Self {
        Self { name: scene.into(), scene: scene.into(), at, ..Self::default() }
    }
    /// Szene bis zum Zeitpunkt laufen lassen. Rückgabe: Bild und Zeit der Grafikkarte in ms.
    pub fn shoot(&self, e: &mut Engine) -> Result<(Img, f32)> {
        let g = Game::new(&e.a, &self.scene, Default::default())?;
        e.replace(g)?;
        if !self.eval.is_empty() {
            e.game.eval(&self.eval)?;
        }
        for _ in 0..((self.at * 60.0) as u32).max(1) {
            e.tick(idle())?;
            let s = std::mem::take(&mut e.game.world.borrow_mut().stamps);
            e.backlog.extend(s);
        }
        let eye = Eye { pos: self.cam, target: self.target, fov: self.fov, debug: 0 };
        if !self.ui {
            e.game.world.borrow_mut().ui.items.clear();
        }
        let img = e.settle(&eye, 40, true)?;
        Ok((img, total(&measure(e, &eye, 20)?)))
    }
}
