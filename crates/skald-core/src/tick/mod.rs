//! Ein Bild Spielzeit: Bewegung, Animation, Physik, Treffer, Teilchen.
mod attach;
mod attack;
mod matter;
mod traces;
mod walk;

pub use walk::Led;

use crate::{
    input::Input,
    world::{Entity, Event, World},
};
use glam::Vec3;
use skald_work::part;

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
        // Was zwischen zwei Bildern geschah, hat das Skript noch nicht gemeldet bekommen
        self.events.retain(|e| matches!(e, Event::Zone { .. } | Event::Setting { .. } | Event::Language { .. }));
        self.listen();
        self.stamps.clear();
        self.drops.clear();
        self.cut = false;
        self.shake = (self.shake - real * 1.9).max(0.0);
        self.moods.step(real);
        self.step_sight(real);
        skald_work::each_with(&mut self.entities, 2048, |_, e| e.prev = e.xform());
    }

    /// Bewegung, Animation, Physik und Treffer für ein Bild.
    pub fn step(&mut self) {
        let wind = {
            part!("weather");
            self.weather_step();
            self.wind()
        };
        let chars: Vec<usize> = (0..self.entities.len()).filter(|i| self.entities[*i].char.is_some()).collect();
        self.named("ways", Self::walk_ai);
        self.named("characters", |w| {
            w.ride();
            w.move_chars(&chars, wind);
            w.ropes(&chars, wind);
        });
        self.named("physics", Self::move_bodies);
        self.named("attached", Self::follow);
        self.named("hits", |w| w.attacks(&chars));
        self.named("cloth", Self::drape);
        self.named("particles", |w| w.move_fx(wind));
        self.sketch();
        self.named("senses", Self::sense_ai);
        self.named("acoustics", Self::step_acoustics);
    }
    fn named(&mut self, name: &'static str, f: impl FnOnce(&mut Self)) {
        part!(name);
        f(self);
    }
    /// Figuren einer stehenden Welt: Wer neu ist oder versetzt wurde, nimmt seine Haltung ein. Dabei rührt sich niemand
    pub(crate) fn hold_still(&mut self) {
        let stale = |e: &Entity| e.char.as_ref().is_some_and(|c| c.anim.is_fresh() || e.prev != e.xform());
        if !self.entities.iter().any(stale) {
            return;
        }
        let chars: Vec<usize> = (0..self.entities.len()).filter(|i| self.entities[*i].char.is_some()).collect();
        let was: Vec<_> = chars.iter().map(|i| (self.entities[*i].pos, self.entities[*i].rot)).collect();
        for e in self.entities.iter_mut().filter(|e| stale(e)) {
            e.char.iter_mut().for_each(|c| c.anim.reset());
        }
        let (dt, wind) = (std::mem::replace(&mut self.dt, 1.0 / 60.0), self.wind());
        self.move_chars(&chars, wind);
        self.ropes(&chars, wind);
        self.follow();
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
        self.tiles();
        self.push_matter();
        let ents = &mut self.entities;
        self.phys.step(self.dt.max(1e-4), |id, p, q| {
            if let Ok(i) = ents.binary_search_by_key(&id, |e| e.id) {
                (ents[i].pos, ents[i].rot) = (p, q);
                if let Some(b) = &mut ents[i].body {
                    b.at = (p, q, b.at.2);
                }
            }
        });
        self.hear_matter();
    }
    /// Teilchen, dazu Quellen und Klingenspuren, die ihrem Ding folgen
    fn move_fx(&mut self, wind: Vec3) {
        for k in 0..self.fx.emitters.len() {
            if let Some(f) = self.fx.emitters[k].follow
                && let Some(p) = self.get(f).map(|e| e.pos)
            {
                self.fx.emitters[k].desc.pos = p;
            }
            if self.fx.emitters[k].desc.rate > 0.0 {
                self.fx.emitters[k].floor = self.deck(self.fx.emitters[k].desc.pos);
            }
        }
        if self.fx.muted {
            // Diese Funken flogen schon
            return;
        }
        for (id, who) in self.fx.trails() {
            let b = self.blade(who);
            self.fx.sweep(id, b);
        }
        let (h, water, pools) = (self.height.as_deref(), &self.water, &self.pools);
        self.fx.step(self.dt, wind, &|x, z| h.map_or(0.0, |h| h.at(x, z)), &|x, z| {
            // Ohne bewegtes Wasser genügt die Karte
            if pools.any() {
                pools.at(water, Vec3::new(x, 0.0, z)).map_or(f32::MIN, |w| w.1.y)
            } else {
                water.at(x, z).map_or(f32::MIN, |w| w.y)
            }
        });
    }
}
