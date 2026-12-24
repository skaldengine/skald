//! Autos im Spielstand: Reifen, Benzin, Runden, Schäden und was davon abgegangen ist. Wo es steht, sagt sein Ding.
//! Wie alles nach dem Laden steht es erst einmal still.
use super::{Scars, Vehicle, Wounds, cabin::Broken, parts::Hold};
use crate::world::World;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use skald_drive::{car::State, desc::Tune, track::Lap};

const KEY: &str = "car";

#[derive(Serialize, Deserialize)]
struct Note {
    state: State,
    lap: Lap,
    damage: f32,
    scars: Scars,
    tyres: [String; 2],
    broken: Broken,
    lights: f32,
    #[serde(default)]
    tunes: Vec<Tune>,
    #[serde(default)]
    wounds: Wounds,
    /// Je Teil der Karosserie, wie es hält, und wo es liegt, wenn es ab ist
    parts: Vec<(Hold, Option<(Vec3, Quat)>)>,
}
impl Vehicle {
    /// Noch wie aus der Fabrik: Dann genügt, wo es steht
    fn is_new(&self) -> bool {
        let (s, d) = (&self.car.s, &self.make.desc);
        let worn = s.wheels.iter().any(|w| w.heat.wear > 0.0 || w.flat > 0.0 || w.leak > 0.0);
        let whole = self.parts.iter().all(|p| p.hold == Hold::Fast) && self.cabin.broken == Broken::default();
        let stock = self.tyres[0] == d.front.tyre && self.tyres[1] == d.rear.tyre && s.fuel == d.tank;
        let clean = self.damage == 0.0 && self.scars == Scars::default() && self.cabin.lights == 0.0;
        !worn && !s.down && whole && stock && clean && self.tunes.is_empty() && self.lap == Lap::default()
    }
    fn recall(&mut self, id: u32, n: Note, w: &mut World) {
        if let Err(e) = self.rebuild(id, &mut w.phys, n.tunes) {
            log::warn!("the saved parts of a car do not fit this version of the game: {e:#}");
        }
        for (a, name) in n.tyres.into_iter().enumerate().filter(|t| !t.1.is_empty()) {
            if self.tyres[a] == name {
                continue;
            }
            match self.make.tyre(&name) {
                Ok(d) => {
                    self.car.fit(a, &d);
                    self.tyres[a] = name;
                }
                Err(e) => log::warn!("the saved tyres do not fit this version of the game: {e:#}"),
            }
        }
        let was = (self.car.origin(), self.car.s.rot);
        let down = n.state.down;
        (self.car.s, self.lap, self.damage, self.scars) = (n.state, n.lap, n.damage, n.scars);
        self.wounds = n.wounds;
        let top = self.make.desc.gearbox.gears.len() as i32;
        (self.car.s.gear, self.car.s.next) = (self.car.s.gear.min(top), self.car.s.next.min(top));
        self.car.mend();
        let (pos, rot) = w.get(id).map_or(was, |e| (e.pos, e.rot));
        self.car.place(pos, rot, 0.0);
        // Ein Motorrad, das lag, liegt weiter, und niemand fällt noch einmal herunter
        (self.car.s.down, self.lies) = (down, down);
        self.lap.moved();
        for (p, (hold, at)) in self.parts.iter_mut().zip(n.parts) {
            p.hold = hold;
            if hold == Hold::Off {
                p.lay(w, at);
            }
        }
        self.cabin.broken = Broken { swept: n.broken.glass, ..n.broken };
        self.cabin.lights = n.lights;
    }
}
impl World {
    /// Zu den Unterschieden eines Dings dazuschreiben, was es als Auto erlebt hat
    pub(crate) fn note_car(&self, id: u32, m: &mut Map<String, Value>) {
        let Some(v) = self.car(id).filter(|v| !v.is_new()) else { return };
        let lies = |thing: u32| self.get(thing).map(|e| (e.pos, e.rot));
        let n = Note {
            state: v.car.s.clone(),
            lap: v.lap.clone(),
            damage: v.damage,
            scars: v.scars,
            tyres: v.tyres.clone(),
            broken: v.cabin.broken,
            lights: v.cabin.lights,
            tunes: v.tunes.clone(),
            wounds: v.wounds,
            parts: v.parts.iter().map(|p| (p.hold, if p.hold == Hold::Off { lies(p.thing) } else { None })).collect(),
        };
        if let Ok(n) = serde_json::to_value(n) {
            m.insert(KEY.into(), n);
        }
    }
    /// Nach dem Laden, wenn das Ding schon an seinem Platz ist
    pub(crate) fn drive_again(&mut self, id: u32, m: &Map<String, Value>) {
        let Some(n) = m.get(KEY) else { return };
        let n = match Note::deserialize(n) {
            Ok(n) => n,
            Err(e) => return log::warn!("a saved car does not fit this version of the game: {e}"),
        };
        let Some(mut g) = self.garage.take() else { return };
        if let Some(v) = g.cars.get_mut(&id) {
            v.recall(id, n, self);
        }
        self.garage = Some(g);
    }
}
