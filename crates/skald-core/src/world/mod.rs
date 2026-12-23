//! Die Welt: alle Dinge, die gerade existieren, und alles, was zwischen zwei Bildern bestehen bleibt.
mod body;
mod build;
mod character;
mod decals;
mod doll;
mod drape;
mod edit;
mod effects;
mod entity;
mod event;
mod flesh;
mod glide;
mod instances;
mod keep;
mod kind;
mod lens;
mod lights;
mod mood;
mod pair;
mod panes;
mod place;
mod plot;
mod query;
mod scape;
mod scatter;
mod seam;
mod shoot;
mod sight;
mod slide;
mod spawn;
mod speech;
mod stance;
mod things;
mod tie;
mod view;
mod wet;
mod wiper;
mod wreck;
mod yard;
mod zone;

pub use character::{Attack, Chair, Char, CharDesc, Look, Mount, WeaponDesc};
pub use doll::{Doll, FallDesc, Fate};
pub use drape::Cloths;
pub use edit::{Follow, Followed};
pub use entity::{Attach, AttachTo, Body, Entity};
pub use event::{AudioCmd, Event, Ring, Tune};
pub use glide::{Moment, Shown};
pub use keep::{Base, Kept};
pub use lens::Held;
pub use mood::{Moods, merge};
pub use pair::{PairHow, Pairs};
pub use panes::{Layout, MOST, Panes};
pub(crate) use scape::{Grove, is_plant};
pub use scape::{Scape, region};
pub use seam::{Goto, Moved, Seam};
pub use shoot::{Shot, Struck};
pub use sight::Sight;
pub use stance::Stance;
pub use things::{CHAR, CLIMB, HANGS, HELD, LOOSE, NAMED, SHINES, Things};
pub use tie::{Tie, Tied};
pub use wreck::{Smash, Wrecks};
pub use yard::{Blast, Cart, Impacts, Stir, Yard, end_in};
pub use zone::Zone;

use crate::{
    acoustics::Acoustics,
    assets::{Height, Speech},
    audio::{Tape, book::Book},
    basin::Pools,
    effects::Library,
    fx::Fx,
    input::{Bits, Input},
    phys::{Ground, Phys},
    scene::Rng,
    scene::SceneDesc,
    settings::Desk,
    ui::Ui,
    weather::Weather,
};
use glam::Vec3;
use kind::Kind;
use skald_render::{Camera, Field, Stamp, WaterSet};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

/// Zeit für alle Figuren, seit Beginn der Szene
#[derive(Clone, Copy, Debug, Default)]
pub struct FigureCost {
    /// Was dabei gemessen wird: wirkliche Zeit oder Rechenzeit
    pub clock: skald_work::Clock,
    pub frames: u32,
    /// Sekunden für Wege und Stöße, und für Haltungen samt Stoff
    pub walk: f64,
    pub pose: f64,
    /// Neue Haltungen, und wie viele es ohne Entfernung gewesen wären
    pub posed: u32,
    pub all: u32,
}
pub struct World {
    pub entities: Things,
    /// Kopien ohne Festkörper aus `[[scatter]]`, auch die der Zonen
    pub fields: Vec<Arc<Field>>,
    pub scene: SceneDesc,
    pub scene_name: String,
    pub weather: Weather,
    pub time: f32,
    pub dt: f32,
    pub cam: Camera,
    /// Geteilter Bildschirm: weitere Kameras neben `cam`
    pub panes: Panes,
    /// Schärfe auf einem Ding, geht vor `cam.focus`
    pub sight: Option<Sight>,
    pub moods: Moods,
    pub pairs: Pairs,
    pub cut: bool,
    pub shake: f32,
    pub fade: f32,
    pub rng: Rng,
    pub height: Option<Arc<Height>>,
    /// Nur in 2D-Szenen: Leinwand, Ebenen und ihre Kamera
    pub flat: Option<Box<crate::flat::Plane>>,
    pub phys: Phys,
    pub yard: Yard,
    pub wrecks: Wrecks,
    pub cloths: Cloths,
    pub fx: Fx,
    pub effects: Library,
    pub ui: Ui,
    pub audio: Vec<AudioCmd>,
    /// Raum um den Hörer, nur mit `[sound] space = true`
    pub acoustics: Option<Box<Acoustics>>,
    pub book: Arc<Book>,
    /// Der letzte Ton, wenn ein Test zuhört
    pub tape: Option<Box<Tape>>,
    /// Die letzten Sekunden als Haltungen, `tape` im Skript
    pub reel: Option<Box<crate::reel::Reel>>,
    pub stamps: Vec<Stamp>,
    pub decals: decals::Decals,
    pub water: Arc<WaterSet>,
    /// Gezeiten, Dünung und gerechnete Becken dazu
    pub pools: Pools,
    pub zones: Vec<Zone>,
    /// Nur in einer Szene mit `land`
    pub scape: Option<Box<scape::Scape>>,
    /// Bewuchs je `[[scatter]]`: erste Nummer und die nach der letzten, und das Feld, wenn es keine Dinge sind
    pub grown: Vec<(u32, u32, Option<u64>)>,
    flood: Option<zone::Flood>,
    /// Wo die Kamera war, als zuletzt nach den Zonen gesehen wurde
    eye: glam::Vec3,
    /// Eine Aufnahme zeigt die Welt von hier statt von der Kamera des Spiels
    pub seen_from: Option<glam::Vec3>,
    /// Störungen des Wassers: x, z, Radius, Stärke
    pub drops: Vec<[f32; 4]>,
    pub events: Vec<Event>,
    /// Für Testspieler: alles, was geschah, auch nachdem die Skripte es abgeholt haben. `None` = niemand sieht zu
    pub witness: Option<Vec<Event>>,
    pub input: Input,
    pub last_down: Bits,
    /// Dasselbe je Gerät, siehe `Input::seats`. `Bits::MAX`: verbraucht
    pub seat_last: [Bits; crate::input::SEATS.len()],
    /// Einstellungen des Spielers und was Skripte vom Fenster wollen
    pub desk: Desk,
    heard: Option<speech::Heard>,
    pub story: Arc<crate::story::Story>,
    pub texts: Arc<crate::texts::Texts>,
    /// Anfang der Dinge, um Änderungen in den Spielstand zu schreiben
    pub memory: crate::save::Memory,
    pub saves: Arc<crate::save::Saves>,
    pub save_info: crate::save::SaveInfo,
    /// Dieser Spielstand möchte ein Bild vom nächsten Augenblick
    pub snap: Option<String>,
    /// Tasten, die `input:down` in diesem Bild verschweigt
    pub muted: Bits,
    pub time_scale: f32,
    pub hitstop: f32,
    /// Szenenwechsel, den ein Skript angefordert hat
    pub goto: Option<Goto>,
    /// Diese Szene soll schon einmal vorbereitet werden
    pub prepare: Option<String>,
    /// Mitgebrachtes nach einem nahtlosen Wechsel, `world.arrival` im Skript
    pub arrival: Option<serde_json::Value>,
    /// Nahtlos gewechselt, der Renderer weiß es noch nicht
    pub moved: Option<Moved>,
    /// Was die Uhr für Wind, Wolken und Wellen der Spielzeit dieser Szene voraus ist
    pub lead: f32,
    pub quit: bool,
    pub store: serde_json::Map<String, serde_json::Value>,
    pub store_dirty: bool,
    pub log: Vec<String>,
    /// Was Gehen und Haltungen der Figuren gekostet haben, nur zum Ansehen
    pub figures: FigureCost,
    /// Wege, Sinne und Pläne der Figuren
    pub ai: crate::ai::Ai,
    /// Städte, Herden, Fabriken: siehe `sim/mod.rs`
    pub sim: Option<Box<crate::sim::Living>>,
    /// Lippenbewegungen der Sprachaufnahmen
    pub speech: Speech,
    /// Autos und Rennstrecke, nur wenn die Szene welche hat
    pub garage: Option<Box<crate::cars::Garage>>,
    models: HashMap<String, Arc<skald_asset::MeshInfo>>,
    materials: BTreeSet<String>,
    /// Die davon, die sich aufkleben lassen
    decal_materials: BTreeSet<String>,
    /// Klares Glas: Man sieht hindurch
    clear_materials: BTreeSet<String>,
    /// Bilder für Lampen, die es gibt
    pub pictures: BTreeSet<String>,
    chars: HashMap<String, Kind>,
    /// Gezeichnete Listen, für das nächste Bild
    pub spare: skald_work::Spare<skald_render::Instance>,
    next: u32,
    /// Dinge mit Bauteilen, von denen das Skript noch nichts weiß
    pub unwired: Vec<u32>,
    /// Was seit dem letzten Abholen entstand. Nur, wenn das Netz es wissen will
    pub births: Option<Vec<(u32, Box<crate::scene::EntityDesc>)>>,
    /// Nur in einer Runde, die zurückspulen kann: womit sie begann
    pub base: Option<Box<Base>>,
    /// Ein Server ohne Bild: Niemand sieht hier hin, alles genügt grob
    pub blind: bool,
    /// Im Editor sieht doch jemand hin: Die Bühne wird fein gerechnet, die Oberfläche bleibt weg
    pub seen: bool,
}

impl World {
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        let road = self.garage.as_ref().and_then(|_| self.on_road(x, z, 1e4));
        road.unwrap_or_else(|| self.height.as_ref().map_or(0.0, |h| h.at(x, z)))
    }
    /// Was in Höhe `y` oder darunter trägt: Gelände oder ein fester Körper
    pub fn below(&self, x: f32, z: f32, y: f32) -> Ground {
        self.phys.footing(self.height.as_deref(), 0).top(x, z, y + 0.01, 1e4)
    }
    /// Stelle auf einem festen Körper bis 3 m unter `p`, `None` über dem Gelände
    pub fn deck(&self, p: Vec3) -> Option<Vec3> {
        let g = self.phys.footing(self.height.as_deref(), 0).top(p.x, p.z, p.y + 0.3, 3.3);
        (g.entity != 0).then_some(Vec3::new(p.x, g.y, p.z))
    }
    /// Uhr für alles, was über einen nahtlosen Szenenwechsel hinweg gleichmäßig weiterläuft
    pub fn clock(&self) -> f32 {
        self.time + self.lead
    }
    /// Hat dieses Modell ausgeschnittene Blätter?
    pub fn has_cards(&self, model: &str) -> bool {
        self.models.get(model).is_some_and(|m| m.cards)
    }
    pub fn materials_of(&self, model: &str) -> &[String] {
        self.models.get(model).map_or(&[], |m| &m.materials)
    }
    /// Die nächste Nummer. Alle kleineren gehören der Szene, solange noch kein Skript lief
    pub fn edge(&self) -> u32 {
        self.next
    }
    pub fn new_id(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }
    pub(crate) fn next_id(&self) -> u32 {
        self.next
    }
    pub(crate) fn set_next_id(&mut self, n: u32) {
        self.next = n;
    }
    #[inline]
    pub fn index(&self, id: u32) -> Option<usize> {
        self.entities.binary_search_by_key(&id, |e| e.id).ok()
    }
    #[inline]
    pub fn get(&self, id: u32) -> Option<&Entity> {
        self.index(id).map(|i| &self.entities[i])
    }
    #[inline]
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Entity> {
        self.index(id).map(|i| &mut self.entities[i])
    }
    pub fn find(&self, name: &str) -> Option<u32> {
        self.entities.of(NAMED).find(|e| e.name == name).map(|e| e.id)
    }
    /// Nummern der Dinge in dieser Entfernung, das nächste zuerst. Ohne `what` Figuren und lose Körper
    pub fn near(&self, p: Vec3, far: f32, what: Option<&str>) -> Vec<u32> {
        let moves = |e: &Entity| e.char.is_some() || e.body.as_ref().is_some_and(|b| b.mass > 0.0);
        let meant = |e: &Entity| match what {
            None => moves(e),
            Some(t) => e.name == t || e.model == t || e.tags.iter().any(|x| x == t),
        };
        let close = self.entities.iter().map(|e| (e.pos.distance_squared(p), e)).filter(|d| d.0 <= far * far);
        let mut all: Vec<(f32, u32)> = close.filter(|d| meant(d.1)).map(|d| (d.0, d.1.id)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|d| d.1).collect()
    }
    pub fn shake(&mut self, a: f32) {
        self.shake = (self.shake + a).min(1.4);
    }
    pub fn pressed(&self, bit: Bits) -> bool {
        self.input.down & bit != 0 && self.last_down & bit == 0
    }
}
