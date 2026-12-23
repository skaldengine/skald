//! Ein Bild Spielzeit: Bewegung, Animation, Physik, Treffer, Teilchen.
mod attach;
mod attack;
mod traces;
mod walk;

use crate::{
    input::Input,
    world::{Event, World},
};

impl World {
    /// Anfang eines Bildes: Zeit und Eingabe festlegen.
    pub fn begin(&mut self, i: Input) {
        self.last_down = self.input.down;
        self.input = i;
        self.desk.seized = false;
        self.muted = 0;
        let real = i.dt.clamp(0.0, 0.05);
        let k = if self.hitstop > 0.0 {
            self.hitstop -= real;
            0.04
        } else {
            1.0
        };
        self.dt = real * self.time_scale * k;
        self.time += self.dt;
        // Zonen, die mit der Szene kamen, hat das Skript noch nicht gemeldet bekommen
        self.events.retain(|e| matches!(e, Event::Zone { .. }));
        self.stamps.clear();
        self.drops.clear();
        self.cut = false;
        self.shake = (self.shake - real * 1.9).max(0.0);
        self.moods.step(real);
        self.step_sight(real);
        for e in &mut self.entities {
            e.prev = e.xform();
        }
    }

    /// Bewegung, Animation, Physik und Treffer für ein Bild.
    pub fn step(&mut self) {
        self.weather_step();
        let wind = self.wind();
        let chars: Vec<usize> = (0..self.entities.len()).filter(|i| self.entities[*i].char.is_some()).collect();
        self.ride();
        self.move_chars(&chars, wind);
        self.ropes(&chars, wind);
        self.move_bodies();
        self.follow();
        self.attacks(&chars);
        self.move_fx();
    }
    /// Feste Körper ziehen mit ihrem Ding um, lose Teile bewegen sich.
    fn move_bodies(&mut self) {
        self.place_colliders();
        let water = self.water.clone();
        if !water.list.is_empty() {
            self.phys.float(self.dt, &|x, z| water.at(x, z), self.lead + self.time, &mut self.drops);
        }
        self.tiles();
        let ents = &mut self.entities;
        self.phys.step(self.dt.max(1e-4), |id, p, q| {
            if let Ok(i) = ents.binary_search_by_key(&id, |e| e.id) {
                (ents[i].pos, ents[i].rot) = (p, q);
            }
        });
    }
    /// Teilchen, dazu Quellen und Klingenspuren, die ihrem Ding folgen
    fn move_fx(&mut self) {
        self.follow_effects();
        for (id, who) in self.fx.trails() {
            let b = self.blade(who);
            self.fx.sweep(id, b);
        }
        self.fx.step(&self.effects, self.dt);
    }
}
