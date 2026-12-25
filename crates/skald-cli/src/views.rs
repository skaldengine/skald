//! Feste Ansichten eines Spiels aus `pictures.toml`: für `skald compare` und den Bericht von `skald doctor`.
use crate::engine::{Engine, Eye, Img, idle};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_core::{assets::Assets, script::Game};

/// `pictures.toml`: feste Ansichten, die sich nicht ungewollt ändern sollen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pictures {
    picture: Vec<Picture>,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    pub name: String,
    pub scene: String,
    /// Spielzeit in Sekunden
    #[serde(default)]
    pub at: f32,
    #[serde(default)]
    pub eval: String,
    pub cam: Option<Vec3>,
    pub target: Option<Vec3>,
    pub fov: Option<f32>,
    /// Auf so viel Prozent der Fläche darf ein Unterschied auffallen
    #[serde(default = "two")]
    pub limit: f32,
    /// Höchster mittlerer FLIP-Wert
    #[serde(default = "tenth")]
    pub flip: f32,
    /// Höchste Zeit auf der Grafikkarte in ms, 0 = egal
    #[serde(default)]
    pub max_ms: f32,
    /// Oberfläche mitvergleichen
    #[serde(default)]
    pub ui: bool,
}
fn two() -> f32 {
    2.0
}
fn tenth() -> f32 {
    0.1
}

/// Ansichten des Spiels. Hat es keine, jede Szene zu drei Zeitpunkten
pub fn load(a: &Assets) -> Result<Vec<Picture>> {
    if skald_files::exists(a.game.join("pictures.toml")) {
        let all = a.toml::<Pictures>("pictures.toml")?.picture;
        all.iter().try_for_each(|p| skald_files::check_name(&p.name)).context("pictures.toml")?;
        return Ok(all);
    }
    let one =
        |scene: &String, at: f32| Picture { name: format!("{scene} {at} s"), ui: true, ..Picture::plain(scene, at) };
    Ok(a.list("scenes", "toml").iter().flat_map(|s| [1.0, 4.0, 10.0].map(|t| one(s, t))).collect())
}
pub fn some(a: &Assets, only: Option<&str>) -> Result<Vec<Picture>> {
    let mut all = load(a)?;
    let Some(only) = only else { return Ok(all) };
    let only: Vec<&str> = only.split(',').map(str::trim).collect();
    for o in &only {
        let names: Vec<_> = all.iter().map(|p| p.name.as_str()).collect();
        ensure!(names.contains(o), "pictures.toml has no picture '{o}'. Available: {}", names.join(", "));
    }
    all.retain(|p| only.contains(&p.name.as_str()));
    Ok(all)
}
impl Picture {
    /// Der Blick des Spiels in einer Szene
    pub fn plain(scene: &str, at: f32) -> Self {
        Self { name: scene.into(), scene: scene.into(), at, limit: two(), flip: tenth(), ..Self::default() }
    }
    /// Szene bis zum Zeitpunkt laufen lassen. Rückgabe: Bild und Blick darauf, zum Messen.
    pub fn shoot(&self, e: &mut Engine) -> Result<(Img, Eye)> {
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
        Ok((e.settle(&eye, 40, true)?, eye))
    }
}
