//! Szenen als Text. Alles, was in der Welt steht, lässt sich in einer `.toml` lesen und ändern.
//! Jede Datei hier beschreibt die Schlüssel eines Themas, `[env]` und `[[water]]` stehen in `skald-render`.
mod accept;
mod camera;
mod curve;
mod cutscene;
mod entity;
mod file;
mod lamp;
mod light;
mod load;
mod mist;
mod mood;
mod nav;
mod origin;
mod place;
mod prefab;
mod random;
mod scatter;
mod sound;
mod surface;
mod zone;

pub use accept::AcceptDesc;
pub use camera::CamDesc;
pub use curve::{Curve, Named};
pub use cutscene::{CutAnim, CutDesc, CutFace, CutLine, CutSound, FlyKey, Point, ShotDesc, TrackDesc};
pub use entity::{ColliderDesc, EntityDesc, Scale, quat_deg};
pub use lamp::{Kind, LightDesc, Unit, bits, channels};
pub use light::FireDesc;
pub use load::HEAD;
pub use mist::{MistDesc, MistShape};
pub use mood::MoodDesc;
pub use nav::{AgentDesc, AirSpace, DoorDesc, HopDesc, NavDesc, PatchDesc, SpotDesc};
pub use origin::{Origin, ThingKind};
pub use place::{COLUMNS, Column, PlaceDesc, Row};
pub use prefab::PrefabDesc;
pub use random::Rng;
pub use scatter::{Placed, ScatterDesc};
pub use sound::{AmbienceDesc, DetailDesc, EmitterDesc, PortalDesc, SceneSound, When};
pub use surface::Surface;
pub use zone::ZoneDesc;

use crate::weather::{SkyDesc, WeatherDesc};
use anyhow::Context;
use glam::Vec2;
use skald_render::{Env, WaterDesc};
use std::{collections::BTreeMap, sync::Arc};

/// Eine ganze Szene, aus allen ihren Dateien und mit aufgelösten Prefabs. Die Dinge entstehen in dieser Reihenfolge:
/// `entity`, `place`, `scatter`.
#[derive(Clone, Debug, Default)]
pub struct SceneDesc {
    pub env: Env,
    /// Berechneter Himmel mit Tageszeit, siehe `weather/desc.rs`
    pub sky: Option<SkyDesc>,
    pub weather: Option<WeatherDesc>,
    pub camera: CamDesc,
    pub entity: Vec<EntityDesc>,
    pub place: Vec<PlaceDesc>,
    pub scatter: Vec<ScatterDesc>,
    pub light: Vec<LightDesc>,
    pub fire: Option<FireDesc>,
    pub water: Vec<WaterDesc>,
    pub mist: Vec<MistDesc>,
    /// Bereiche mit eigener Stimmung
    pub mood: Vec<MoodDesc>,
    /// Teile einer großen Welt, die mit der Kamera kommen und gehen
    pub zone: Vec<ZoneDesc>,
    /// Netz für Wege von Figuren
    pub nav: Option<NavDesc>,
    pub sound: SceneSound,
    /// Luau-Datei, die diese Szene steuert
    pub script: Option<String>,
    /// Eigene Höhenkarte statt der aus game.toml
    pub height: Option<String>,
    /// Landschaft aus `lands/`, statt einer Höhenkarte
    pub land: Option<String>,
    /// Modelle, die auf ihr wachsen
    pub grown: Vec<String>,
    /// Die darunter, deren Dreiecke fest sind
    #[serde(skip)]
    pub firm: Vec<String>,
    /// Modelle, Figuren, Prefabs und Materialien, die nur das Skript dieser Szene benutzt. Zählt bei `load = "scene"`
    pub preload: Vec<String>,
    /// Beim Verlassen behalten, was hier geschah. Vorgabe aus `[save]` in game.toml
    pub remember: Option<bool>,
    /// Befunde von `skald inspect`, die so gewollt sind
    pub accept: Vec<AcceptDesc>,
    /// Alle benutzten und vorgemerkten Prefabs, in ihren eigenen Koordinaten
    pub prefabs: BTreeMap<String, Arc<SceneDesc>>,
    /// Was noch auf den Boden gehoben werden muss
    lift: Vec<Lift>,
}
/// Teile eines Prefabs, die gemeinsam auf dem Boden an der Stelle `at` stehen
#[derive(Clone, Debug)]
struct Lift {
    at: Vec2,
    /// Nummern in `entity`, `place`, `light`, `mist`, `water`
    of: [Vec<usize>; 5],
}

impl SceneDesc {
    /// Das Land dieser Szene ausbreiten: Straßen, Brücken und was an ihnen steht
    fn spread(&mut self, a: &crate::assets::Assets, name: &str) -> anyhow::Result<()> {
        let Some(n) = self.land.clone() else { return Ok(()) };
        let at = || format!("scenes/{name}.toml, land");
        anyhow::ensure!(self.height.is_none(), "{}: a scene has either land or height, not both", at());
        a.land(&n).and_then(|c| c.furnish(a, self)).with_context(at)
    }
    pub fn models(&self) -> impl Iterator<Item = &String> {
        let own = self.entity.iter().map(|e| &e.model).chain(self.place.iter().flat_map(|p| &p.models));
        let all = own.chain(self.scatter.iter().flat_map(|s| &s.models)).chain(self.zone.iter().map(|z| &z.stand_in));
        let kept: Vec<&String> = self.prefabs.values().flat_map(|p| p.models()).collect();
        all.chain(&self.grown).chain(kept).filter(|m| !m.is_empty())
    }
    /// Beschreibungen aller Dinge, auch der nur vorgemerkten: was ihnen gemeinsam ist, nicht wo sie stehen
    pub fn descs(&self) -> impl Iterator<Item = &EntityDesc> {
        let kept: Vec<&EntityDesc> = self.prefabs.values().flat_map(|p| p.descs()).collect();
        self.entity.iter().chain(self.place.iter().map(|p| &p.base)).chain(kept)
    }
    /// Modelle, deren Dreiecke selbst fest sind
    pub fn walls(&self) -> impl Iterator<Item = &String> {
        let mesh = |e: &EntityDesc| e.collider.as_ref().is_some_and(|c| c.shape == "mesh");
        let kept: Vec<&String> = self.prefabs.values().flat_map(|p| p.walls()).collect();
        let rows = self.place.iter().filter(move |p| mesh(&p.base)).flat_map(|p| &p.models);
        self.entity.iter().filter(move |e| mesh(e)).map(|e| &e.model).chain(rows).chain(kept).chain(&self.firm)
    }
}
