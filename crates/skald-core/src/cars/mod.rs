//! Autos und Rennstrecken in der Welt. Gerechnet wird in `skald-drive`, hier bekommen sie Boden, Wände, Räder zum
//! Ansehen, Klang und Spuren. Eine Szene ohne Autos und ohne Strecke hat keine Garage und zahlt nichts.
mod ahead;
mod back;
mod belts;
mod build;
mod cabin;
mod crash;
mod damp;
mod floor;
mod guide;
mod keep;
mod load;
mod marks;
mod noise;
mod note;
mod pace;
mod park;
mod parts;
mod rest;
mod roll;
mod ruts;
mod scars;
mod soil;
mod spawn;
mod spill;
mod streets;
mod tape;
mod tick;
mod wipers;
mod wounds;

pub use back::put_back;
pub use guide::Guide;
pub use keep::Kept;
pub use load::Track;
pub use parts::Part;
pub use scars::Scars;
pub use skald_scene::cars::{Assist, Make, model_of};
pub(crate) use soil::snow;
pub use streets::Streets;
pub use wounds::Wounds;

use crate::world::World;
use glam::Vec3;
use skald_drive::{
    Car, Surfaces,
    desc::Tune,
    pilot::Pilot,
    track::{Lap, Line, Pace, Place, Road},
};
use std::{collections::BTreeMap, sync::Arc};

/// Eine Strecke mit den Ideallinien für verschieden breite Autos
pub struct Garage {
    pub surfaces: Arc<Surfaces>,
    pub track: Option<Arc<Track>>,
    /// Ding, das die Straße zeigt
    pub road: u32,
    /// Geordnet, damit jeder Lauf gleich rechnet
    pub cars: BTreeMap<u32, Vehicle>,
    parked: BTreeMap<u32, Vehicle>,
    pub help: f32,
    pub marks: marks::Marks,
    /// Wo die nasse Straße schon trocken gefahren ist
    pub damp: Option<Box<damp::Drier>>,
    /// Beläge fester Dinge, sobald ein Rad sie berührt hat
    known: BTreeMap<u32, u8>,
    /// Böden eines Landes, über die schon ein Rad gerollt ist
    beds: soil::Beds,
    /// Mitschnitt für die Wiederholung, nur wenn ein Skript einen will
    tape: Option<Box<tape::Tape>>,
    /// Verkehr, nur in Szenen mit `[traffic]`
    pub streets: Option<Box<Streets>>,
    seed: u64,
}
#[derive(Clone)]
pub struct Vehicle {
    /// So, wie es jetzt gebaut ist, und so, wie es aus der Fabrik kam
    pub make: Arc<Make>,
    pub stock: Arc<Make>,
    /// Teile und Abstimmung aus der Werkstatt
    pub tunes: Vec<Tune>,
    pub car: Car,
    pub lap: Lap,
    pub place: Option<Place>,
    pub line: Option<Arc<Line>>,
    pub driver: Option<Driver>,
    /// Ideallinie, die ein Mensch auf der Straße sehen will
    pub guide: Option<Guide>,
    /// Dinge, die Räder und Bremssättel zeigen, 0 = keins
    pub wheels: [u32; 4],
    pub calipers: [u32; 4],
    pub parts: Vec<Part>,
    pub cabin: cabin::Cabin,
    pub belts: belts::Belts,
    /// Reifen, die gerade darauf sind, vorn und hinten
    pub tyres: [String; 2],
    /// 0 bis 1
    pub damage: f32,
    pub scars: Scars,
    /// Was unter dem Blech verbogen ist, und wie sehr man es beim Fahren spürt: 0 = gar nicht, 1 = wie in Wirklichkeit
    pub wounds: Wounds,
    pub frail: f32,
    /// Festgehalten bis zum Start
    pub held: bool,
    /// Gefahren wird es auf dem Server oder auf dem Band, hier sieht man es nur
    pub led: bool,
    /// Ein Mitspieler im Netz fährt es, je Eingabe ein Stück
    pub ahead: Option<Box<ahead::Ahead>>,
    pub draft: f32,
    /// Zeit, in der es nach einem Zurücksetzen durch andere hindurchfährt
    pub ghost: f32,
    /// Ein Zweirad liegt, und das ist schon gemeldet
    lies: bool,
    /// So steht es gerade in der Physik
    through: bool,
    /// Vor dem Schritt der Engine: Ort, Drehung und Tempo, das sie bekommen hat
    sent: (Vec3, glam::Quat, Vec3, Vec3),
    rest: rest::Rest,
    since_crash: f32,
    /// So lange schon liegt es mit dem Bauch auf etwas Losem und kommt nicht weg, s
    aground: f32,
    /// Letzter Aufprall, für Rütteln und Klang
    pub bang: f32,
    noise: noise::Noise,
    /// Wo jedes Rad zuletzt eine Spur in weichen Boden gedrückt hat
    ruts: [glam::Vec2; 4],
}
#[derive(Clone)]
pub struct Driver {
    pub pilot: Pilot,
    pub pace: Arc<Pace>,
    /// Womit `pace` gerechnet ist: Können, Nässe, Schnee und wie gut die Reifen noch sind
    basis: [f32; 4],
    /// Wo er zuletzt zurück auf die Straße musste, und zum wievielten Mal dort
    back: (f32, u32),
}

impl Vehicle {
    /// So weit ist das Lenkrad nach rechts gedreht, Bogenmaß
    pub fn wheel_turn(&self) -> f32 {
        cabin::turned(&self.make.desc, &self.car)
    }
    /// Alle Dinge, die am Auto hängen
    pub fn things(&self) -> impl Iterator<Item = u32> {
        let fixed = self.wheels.into_iter().chain(self.calipers).chain(self.cabin.things());
        let fixed = fixed.chain(self.belts.things());
        fixed.chain(self.parts.iter().map(|p| p.thing)).filter(|t| *t > 0)
    }
}
impl Garage {
    pub fn road(&self) -> Option<&Road> {
        self.track.as_ref().map(|t| &t.road)
    }
    /// Die Straße, wenn sie sich selbst trägt und malt. Auf einem Land tut das der Boden
    pub fn own_road(&self) -> Option<&Road> {
        self.road().filter(|r| !r.desc.on_land())
    }
}
impl World {
    pub fn car(&self, id: u32) -> Option<&Vehicle> {
        self.garage.as_ref()?.one(id)
    }
    pub fn car_mut(&mut self, id: u32) -> Option<&mut Vehicle> {
        self.garage.as_mut()?.one_mut(id)
    }
    /// Oberfläche der Straße, wo es eine gibt
    pub fn on_road(&self, x: f32, z: f32, from: f32) -> Option<f32> {
        let r = self.garage.as_ref()?.own_road()?;
        r.surface(Vec3::new(x, from, z)).map(|s| s.0)
    }
    /// Auto oder Ding, das zu einem gehört
    pub fn car_of(&self, id: u32) -> Option<u32> {
        let g = self.garage.as_ref()?;
        if g.one(id).is_some() {
            return Some(id);
        }
        g.cars.iter().chain(&g.parked).find(|(_, v)| v.things().any(|t| t == id)).map(|(k, _)| *k)
    }
}
