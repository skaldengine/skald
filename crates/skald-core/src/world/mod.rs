//! Die Welt: alle Dinge, die gerade existieren, und alles, was zwischen zwei Bildern bestehen bleibt.
mod body;
mod build;
mod character;
mod doll;
mod drape;
mod edit;
mod entity;
mod event;
mod flesh;
mod glide;
mod instances;
mod keep;
mod kind;
mod lights;
mod mood;
mod panes;
mod place;
mod plot;
mod query;
mod seam;
mod sight;
mod slide;
mod spawn;
mod speech;
mod stance;
mod view;
mod wet;
mod wreck;
mod yard;
mod zone;

pub use character::{Attack, Char, CharDesc, Look, Mount, WeaponDesc};
pub use doll::{Doll, FallDesc, Fate};
pub use drape::Cloths;
pub use edit::{Follow, Followed};
pub use entity::{Attach, AttachTo, Body, Entity};
pub use event::{AudioCmd, Event, Ring, Tune};
pub use glide::{Moment, Shown};
pub use keep::{Base, Kept};
pub use mood::{Moods, merge};
pub use panes::{Layout, MOST, Panes};
pub use seam::{Goto, Moved, Seam};
pub use sight::Sight;
pub use stance::Stance;
pub use wreck::{Smash, Wrecks};
pub use yard::{Blast, Impacts, Stir, Vehicle, Yard, end_in};
pub use zone::Zone;

use crate::{
    acoustics::Acoustics,
    assets::{Height, Speech},
    audio::{Tape, book::Book},
    basin::Pools,
    fx::{Fx, FxDesc},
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
use skald_render::{Camera, Stamp, WaterSet};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

pub struct World {
    pub entities: Vec<Entity>,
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
    pub cut: bool,
    pub shake: f32,
    pub fade: f32,
    pub rng: Rng,
    pub height: Option<Arc<Height>>,
    pub phys: Phys,
    pub yard: Yard,
    pub wrecks: Wrecks,
    pub cloths: Cloths,
    pub fx: Fx,
    pub ui: Ui,
    pub audio: Vec<AudioCmd>,
    /// Raum um den Hörer, nur mit `[sound] space = true`
    pub acoustics: Option<Box<Acoustics>>,
    pub book: Arc<Book>,
    /// Der letzte Ton, wenn ein Test zuhört
    pub tape: Option<Box<Tape>>,
    pub stamps: Vec<Stamp>,
    pub water: Arc<WaterSet>,
    /// Gezeiten, Dünung und gerechnete Becken dazu
    pub pools: Pools,
    pub zones: Vec<Zone>,
    /// Bewuchs: erste Nummer und die nach der letzten, je `[[scatter]]`
    pub grown: Vec<(u32, u32)>,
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
    /// Wege, Sinne und Pläne der Figuren
    pub ai: crate::ai::Ai,
    /// Lippenbewegungen der Sprachaufnahmen
    pub speech: Speech,
    models: HashMap<String, Arc<skald_asset::MeshInfo>>,
    materials: BTreeSet<String>,
    /// Bilder für Lampen, die es gibt
    pub pictures: BTreeSet<String>,
    chars: HashMap<String, Kind>,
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
        self.height.as_ref().map_or(0.0, |h| h.at(x, z))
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
    /// Teilchen ausstoßen, die auf dem landen, was unter ihnen liegt
    pub fn burst(&mut self, d: &FxDesc, n: u32) {
        let deck = self.deck(d.pos);
        self.fx.burst(d, n, deck);
    }
    /// Uhr für alles, was über einen nahtlosen Szenenwechsel hinweg gleichmäßig weiterläuft
    pub fn clock(&self) -> f32 {
        self.time + self.lead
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
        self.base.iter_mut().for_each(|b| b.touch(id));
        self.index(id).map(|i| &mut self.entities[i])
    }
    pub fn find(&self, name: &str) -> Option<u32> {
        self.entities.iter().find(|e| e.name == name).map(|e| e.id)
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
