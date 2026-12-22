//! `skald compare`: feste Ansichten aus `pictures.toml` mit den gespeicherten Bildern vergleichen.
use crate::engine::{
    Engine, Eye, Img, idle,
    measure::{measure, total},
};
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_core::script::Game;
use std::path::Path;

/// `pictures.toml`: feste Ansichten, die sich nicht ungewollt ändern sollen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pictures {
    picture: Vec<Picture>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Picture {
    name: String,
    scene: String,
    /// Spielzeit in Sekunden
    #[serde(default)]
    at: f32,
    #[serde(default)]
    eval: String,
    cam: Option<Vec3>,
    target: Option<Vec3>,
    fov: Option<f32>,
    /// Erlaubte Abweichung in Prozent der Fläche
    #[serde(default = "two")]
    limit: f32,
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
        let (d, _, map) = old.diff(&img);
        let bad = d * 100.0 > p.limit;
        good &= !bad;
        let verdict = if bad || slow { "FAILED" } else { "OK    " };
        println!("{verdict}  {:<16} {:5.2} % different, {ms:5.1} ms{note}", p.name, d * 100.0);
        if bad {
            let o = root.join(format!("cache/compare/{}.png", p.name));
            Img::sheet(&[old, img, map], 2).save(&o)?;
            println!("        old, new, difference: {}", o.display());
        }
    }
    Ok(good)
}
impl Picture {
    /// Szene bis zum Zeitpunkt laufen lassen. Rückgabe: Bild und Zeit der Grafikkarte in ms.
    fn shoot(&self, e: &mut Engine) -> Result<(Img, f32)> {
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
