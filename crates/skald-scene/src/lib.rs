//! Szenen als Text. Alles, was in der Welt steht, lässt sich in einer `.toml` lesen und ändern.
//! Jede Datei hier beschreibt die Schlüssel eines Themas, `[env]` und `[[water]]` stehen in `skald-render`.
//! Von außen heißt das Crate `skald_core::scene`.
mod accept;
mod boat;
mod camera;
pub mod cars;
mod climb;
mod curve;
mod cutscene;
mod decal;
mod effect;
mod entity;
mod file;
mod flat;
mod hang;
mod height;
mod indoor;
mod key_light;
mod lamp;
mod light;
mod load;
mod mist;
mod mood;
mod nav;
pub mod object;
mod origin;
mod physics;
mod place;
mod plane;
mod prefab;
mod prefab_spot;
mod random;
mod scatter;
mod sound;
mod spot;
mod surface;
pub mod weather;
mod zone;

pub use accept::AcceptDesc;
pub use boat::BoatDesc;
pub use camera::CamDesc;
pub use climb::{LadderDesc, RopeDesc};
pub use curve::{Curve, Named};
pub use cutscene::{CutAnim, CutDesc, CutFace, CutLine, CutSound, Ease, FlyKey, Focus, Point, ShotDesc, TrackDesc};
pub use decal::DecalDesc;
pub use effect::{EffectAt, EffectRef};
pub use entity::{ColliderDesc, EntityDesc, MUD, Scale, quat_deg};
pub use flat::FlatDesc;
pub use hang::Hang;
pub use height::{Height, Soil};
pub use indoor::IndoorDesc;
pub use key_light::{KeyLight, KeyLightDesc};
pub use lamp::{Kind, LightDesc, Unit, bits, channels};
pub use light::FireDesc;
pub use load::HEAD;
pub use mist::{MistDesc, MistShape};
pub use mood::MoodDesc;
pub use nav::{AgentDesc, AirSpace, DoorDesc, HopDesc, NavDesc, PatchDesc};
pub use origin::{Origin, ThingKind};
pub use physics::{ChainDesc, ClothDesc, JointDesc, PhysicsDesc, PinDesc, VehicleDesc, VolumeDesc, WheelDesc};
pub use place::{COLUMNS, Column, FLAT as FLAT_COLUMNS, PlaceDesc, Row};
pub use plane::PlaneDesc;
pub use prefab::PrefabDesc;
pub use random::Rng;
pub use scatter::{Placed, ScatterDesc};
/// Beschreibungen der 2D-Seite
pub use skald_2d as flat2d;
pub use sound::{AmbienceDesc, DetailDesc, EmitterDesc, PortalDesc, SceneSound, When};
pub use spot::SpotDesc;
pub use surface::Surface;
pub use zone::{AUTO, ZoneDesc};

use crate::cars::{Assist, Make};
use crate::weather::{SkyDesc, WeatherDesc};
use glam::Vec2;
pub use skald_drive::street::TrafficDesc;
use skald_render::{ComputeDesc, Env, ScreenDesc, WaterDesc};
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
    pub key_light: KeyLightDesc,
    pub water: Vec<WaterDesc>,
    /// Schritte für Shader des Spiels, siehe docs/en/shaders.md
    pub compute: Vec<ComputeDesc>,
    pub screen: Vec<ScreenDesc>,
    pub mist: Vec<MistDesc>,
    /// Blut, Moos, Risse, Runen: aufgeklebt auf das, was da ist
    pub decal: Vec<DecalDesc>,
    /// Innenräume, in die kein Himmelslicht dringt
    pub indoor: Vec<IndoorDesc>,
    /// Bereiche mit eigener Stimmung
    pub mood: Vec<MoodDesc>,
    /// Teile einer großen Welt, die mit der Kamera kommen und gehen
    pub zone: Vec<ZoneDesc>,
    /// Regeln für lose Körper, Gelenke, Seile und Räume mit eigener Schwerkraft
    pub physics: PhysicsDesc,
    pub joint: Vec<JointDesc>,
    pub rope: Vec<ChainDesc>,
    pub cloth: Vec<ClothDesc>,
    pub vehicle: Vec<VehicleDesc>,
    pub volume: Vec<VolumeDesc>,
    /// Netz für Wege von Figuren
    pub nav: Option<NavDesc>,
    pub sound: SceneSound,
    /// Nur in 2D-Szenen: Leinwand und Ebenen
    pub flat: Option<Box<FlatDesc>>,
    /// Simulation aus `sims/`, die in dieser Szene läuft
    pub sim: Option<String>,
    /// Luau-Datei, die diese Szene steuert
    pub script: Option<String>,
    /// Eigene Höhenkarte statt der aus game.toml
    pub height: Option<String>,
    /// Landschaft aus `lands/`, statt einer Höhenkarte
    pub land: Option<String>,
    /// Modelle, die auf ihr wachsen
    pub grown: Vec<String>,
    /// Die darunter, deren Dreiecke fest sind
    pub firm: Vec<String>,
    /// Modelle, Figuren, Prefabs und Materialien, die nur das Skript dieser Szene benutzt. Zählt bei `load = "scene"`
    pub preload: Vec<String>,
    /// Beim Verlassen behalten, was hier geschah. Vorgabe aus `[save]` in game.toml
    pub remember: Option<bool>,
    /// Befunde von `skald inspect`, die so gewollt sind
    pub accept: Vec<AcceptDesc>,
    /// Rennstrecke aus `tracks/`, und das Modell, das die Engine daraus macht
    pub track: Option<String>,
    pub road: String,
    /// Hilfen für den Fahrer
    pub assist: Option<Assist>,
    /// Verkehr auf den Straßen, siehe docs/en/traffic.md
    pub traffic: Option<TrafficDesc>,
    /// Baupläne aller Autos, die hier stehen oder vorgemerkt sind
    pub fleet: BTreeMap<String, Arc<Make>>,
    /// Alle benutzten und vorgemerkten Prefabs, in ihren eigenen Koordinaten
    pub prefabs: BTreeMap<String, Arc<SceneDesc>>,
    /// Was noch auf den Boden gehoben werden muss
    lift: Vec<Lift>,
    pub warnings: Vec<String>,
}
/// Teile eines Prefabs, die gemeinsam auf dem Boden an der Stelle `at` stehen
#[derive(Clone, Debug)]
struct Lift {
    at: Vec2,
    /// Nummern in `entity`, `place`, `light`, `mist`, `water`, `indoor`, `decal`, `volume`, `cloth`, `rope`, `joint`
    of: [Vec<usize>; 11],
}

impl SceneDesc {
    pub fn models(&self) -> impl Iterator<Item = &String> {
        let own = self.entity.iter().map(|e| &e.model).chain(self.place.iter().flat_map(|p| &p.models));
        let all = own
            .chain(self.scatter.iter().flat_map(|s| &s.models))
            .chain(self.zone.iter().filter(|z| !z.is_auto()).map(|z| &z.stand_in));
        let kept: Vec<&String> = self.prefabs.values().flat_map(|p| p.models()).collect();
        let yard = self.rope.iter().map(|r| &r.model).chain(self.cloth.iter().map(|c| &c.model));
        let wheels = self.vehicle.iter().flat_map(|v| &v.wheel).map(|w| &w.model);
        let cars = self.fleet.values().flat_map(|c| c.models());
        let all = all.chain(&self.grown).chain(yard).chain(wheels).chain(kept);
        let street = self.traffic.iter().flat_map(|t| t.models());
        all.chain(cars).chain(street).chain([&self.road]).filter(|m| !m.is_empty())
    }
    /// Beschreibungen aller Dinge, auch der nur vorgemerkten: was ihnen gemeinsam ist, nicht wo sie stehen
    pub fn descs(&self) -> impl Iterator<Item = &EntityDesc> {
        let kept: Vec<&EntityDesc> = self.prefabs.values().flat_map(|p| p.descs()).collect();
        self.entity.iter().chain(self.place.iter().map(|p| &p.base)).chain(kept)
    }
    /// Materialien, die Dinge, Stoffe und Aufkleber selbst nennen, auch in den nur vorgemerkten Prefabs
    pub fn paints(&self) -> impl Iterator<Item = &String> {
        let kept: Vec<&ClothDesc> = self.prefabs.values().flat_map(|p| &p.cloth).collect();
        let cloth = self.cloth.iter().chain(kept).flat_map(|c| c.paint.values());
        let own = self.descs().flat_map(|e| e.paint.values());
        own.chain(cloth).chain(self.decal.iter().map(|d| &d.material))
    }
    /// Modelle, deren Dreiecke selbst fest sind
    pub fn walls(&self) -> impl Iterator<Item = &String> {
        self.solids("mesh")
    }
    /// Modelle, deren Form selbst der Festkörper `shape` ist
    pub fn solids(&self, shape: &'static str) -> impl Iterator<Item = &String> {
        let mesh = move |e: &EntityDesc| e.collider.as_ref().is_some_and(|c| c.shape == shape);
        let kept: Vec<&String> = self.prefabs.values().flat_map(|p| p.solids(shape)).collect();
        let rows = self.place.iter().filter(move |p| mesh(&p.base)).flat_map(|p| &p.models);
        self.entity.iter().filter(move |e| mesh(e)).map(|e| &e.model).chain(rows).chain(kept).chain(&self.firm)
    }
}
