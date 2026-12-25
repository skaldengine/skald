//! Ein Bild Spielzeit: Bewegung, Animation, Physik, Treffer, Teilchen.
mod attach;
mod attack;
mod blow;
mod fly;
mod matter;
mod stage;
mod traces;
mod walk;

pub use blow::SmashDesc;
pub use stage::{Act, Hang, Stage, Staged, Steps};
pub use walk::Led;

use crate::{
    input::Input,
    world::{CHAR, Entity, Event, World},
};
use glam::Vec3;
use skald_work::part;

impl World {
    /// Anfang eines Bildes: Zeit und Eingabe festlegen.
    pub fn begin(&mut self, i: Input) {
        // Scheiterte das letzte Bild mitten in einer Vorführung, steht hier noch die Aufnahme statt der Gegenwart
        self.reel_out();
        // Noch mit dem Blick des letzten Bildes
        self.entities.begin();
        self.remember_held();
        let dt = i.dt;
        self.last_down = self.input.down;
        if let Some(s) = &self.input.seats {
            self.seat_last = std::array::from_fn(|k| s[k].down);
        }
        self.input = i;
        self.steps.hear(&self.input.cells);
        self.desk.seized = false;
        self.muted = 0;
        let real = dt.clamp(0.0, 0.05);
        let k = if self.hitstop > 0.0 {
            self.hitstop -= real;
            0.04
        } else {
            1.0
        };
        self.dt = real * self.time_scale * k;
        self.time += self.dt;
        // Was zwischen zwei Bildern geschah, hat das Skript noch nicht gemeldet bekommen
        self.events.retain(|e| matches!(e, Event::Zone { .. } | Event::Setting { .. } | Event::Language { .. }));
        self.listen();
        self.stamps.clear();
        self.drops.clear();
        self.cut_all(false);
        self.calm(real);
        self.moods.step(real);
        self.step_sight(real);
    }

    /// Bewegung, Animation, Physik und Treffer für ein Bild.
    pub fn step(&mut self) {
        self.named("tree", Self::settle);
        if self.is_flat() {
            self.named("2D", Self::step_flat);
            self.named("tree", Self::settle);
            self.named("particles", Self::move_fx);
            return self.named("replay", Self::turn_reel);
        }
        self.tend_regions();
        let wind = {
            part!("weather");
            self.weather_step();
            self.wind()
        };
        let here = |i: &usize| self.tree.is_active(self.entities[*i].id);
        let chars: Vec<usize> = self.entities.places(CHAR).filter(here).collect();
        self.named("ways", Self::walk_ai);
        self.named("characters", |w| {
            w.ride();
            w.move_chars(&chars, wind);
            w.ropes(&chars, wind);
        });
        self.named("cars", Self::drive_cars);
        self.named("physics", Self::move_bodies);
        self.named("cars", Self::driven);
        self.named("characters", |w| w.seat_riders(&chars, wind, true));
        self.named("attached", |w| {
            w.follow();
            w.settle();
            w.hold_up();
        });
        self.named("hits", |w| w.attacks(&chars));
        self.named("cloth", Self::drape);
        self.named("sprites", Self::play_sprites);
        self.named("fire", Self::tend_fires);
        self.named("particles", Self::move_fx);
        self.named("decals", Self::tend_decals);
        self.sketch();
        self.named("senses", Self::sense_ai);
        self.named("simulation", Self::step_sim);
        self.named("acoustics", Self::step_acoustics);
        self.named("replay", Self::turn_reel);
    }
    fn named(&mut self, name: &'static str, f: impl FnOnce(&mut Self)) {
        part!(name);
        f(self);
    }
    /// Figuren einer stehenden Welt: Wer neu ist oder versetzt wurde, nimmt seine Haltung ein. Dabei rührt sich niemand
    pub(crate) fn hold_still(&mut self) {
        let stale = |e: &Entity| e.char.as_ref().is_some_and(|c| c.anim.is_fresh() || e.prev != e.xform());
        if !self.entities.of(CHAR).any(stale) {
            return;
        }
        let chars: Vec<usize> = self.entities.places(CHAR).collect();
        let was: Vec<_> = chars.iter().map(|i| (self.entities[*i].pos, self.entities[*i].rot)).collect();
        for i in &chars {
            if stale(&self.entities[*i]) {
                self.entities[*i].char.iter_mut().for_each(|c| c.anim.reset());
            }
        }
        let (dt, wind) = (std::mem::replace(&mut self.dt, 1.0 / 60.0), self.wind());
        self.move_chars(&chars, wind);
        self.ropes(&chars, wind);
        self.seat_riders(&chars, wind, true);
        self.follow();
        self.settle();
        self.dt = dt;
        for (i, (pos, rot)) in chars.into_iter().zip(was) {
            let e = &mut self.entities[i];
            (e.pos, e.rot) = (pos, rot);
            e.char.iter_mut().for_each(|c| c.vel = Vec3::ZERO);
        }
    }
    /// Feste Körper ziehen mit ihrem Ding um, lose Teile bewegen sich.
    fn move_bodies(&mut self) {
        self.place_colliders();
        self.tend_water_level();
        self.tend_trunks(false);
        self.tiles();
        self.push_matter();
        self.sink_in();
        let ents = &mut self.entities;
        self.phys.step(self.dt.max(1e-4), |id, p, q| {
            let Some(i) = ents.at(id) else { return };
            let e = &ents[i];
            // Was schläft, liegt noch genauso da und gilt nicht als angefasst
            if (e.pos, e.rot) == (p, q) && e.body.as_ref().is_none_or(|b| (b.at.0, b.at.1) == (p, q)) {
                return;
            }
            let e = &mut ents[i];
            (e.pos, e.rot) = (p, q);
            // Das Deck eines Boots ist ein fester Körper, der seinem Rumpf erst noch nachziehen muss
            if let Some(b) = e.body.as_mut().filter(|b| b.mass > 0.0) {
                (b.at.0, b.at.1) = (p, q);
            }
        });
        self.hear_matter();
    }
    /// Teilchen, dazu Quellen und Klingenspuren, die ihrem Ding folgen
    fn move_fx(&mut self) {
        self.follow_effects();
        if self.fx.muted {
            return self.step_fx();
        }
        for (id, who) in self.fx.trails() {
            let b = self.blade(who);
            self.fx.sweep(id, b);
        }
        self.step_fx();
    }
    /// Was schon leuchtet und was neu entsteht, einen Schritt weiter. Geflogen wird auf der Karte
    pub(crate) fn step_fx(&mut self) {
        self.tend_flows();
        self.fx.step(&self.effects, self.dt);
        if !self.fx.muted {
            self.fly_pieces();
        }
    }
}
