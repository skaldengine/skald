//! Feste Ansichten eines Spiels aus `pictures.toml`: für `skald compare` und den Bericht von `skald doctor`.
use crate::engine::{Engine, Eye, Img, idle};
use anyhow::Result;
use glam::Vec3;
use serde::Deserialize;
use skald_core::{assets::Assets, script::Game};

/// `pictures.toml`: feste Ansichten, die sich nicht ungewollt ändern sollen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pictures {
    picture: Vec<Picture>,
}
#[derive(Deserialize)]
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
    /// Erlaubte Abweichung in Prozent der Fläche
    #[serde(default = "two")]
    pub limit: f32,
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

/// Ansichten des Spiels. Hat es keine, jede Szene zu drei Zeitpunkten
pub fn load(a: &Assets) -> Result<Vec<Picture>> {
    if skald_files::exists(a.game.join("pictures.toml")) {
        return Ok(a.toml::<Pictures>("pictures.toml")?.picture);
    }
    let one = |scene: &String, at: f32| Picture {
        name: format!("{scene} {at} s"),
        scene: scene.clone(),
        at,
        eval: String::new(),
        cam: None,
        target: None,
        fov: None,
        limit: two(),
        max_ms: 0.0,
        ui: true,
    };
    Ok(a.list("scenes", "toml").iter().flat_map(|s| [1.0, 4.0, 10.0].map(|t| one(s, t))).collect())
}
impl Picture {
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
