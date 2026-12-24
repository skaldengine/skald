//! Figuren der Spieler bewegen: für jede Eingabe ruft das Skript seine Funktion aus `net.move` auf, dann geht die Figur
//! ihr Stück.
mod plan;

use super::{Deed, Net, mates::own_of};
use crate::{
    flat::Sprite,
    input::Bits,
    scene::Rng,
    world::{AudioCmd, MOST, Thrown, World},
};
use glam::{Quat, Vec3};
use skald_net::share::{Press, Value};

/// Ein Aufruf von `net.move`
#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub player: usize,
    pub ent: u32,
    pub dt: f32,
    pub(super) press: Press,
    pub(super) again: bool,
}
pub enum Todo {
    Walk(Job),
    /// Alle alten Eingaben dieses Spielers sind neu gegangen
    Settled(usize, Settled),
}
/// Wie es vor einer Berichtigung war
pub struct Settled {
    /// Von hier gleitet das Bild zur neuen Lage
    pub from: Option<(Vec3, Quat)>,
    pub own: Vec<Value>,
    /// Nur in 2D: Dieselbe Bewegung läuft danach weiter, wo sie war
    pub sprite: Option<Box<Sprite>>,
}
/// Was ein Schritt an Klang und Funken auslöste, zählt beim zweiten Mal nicht
pub struct Hush {
    audio: usize,
    events: usize,
    stamps: usize,
    drops: usize,
    sources: usize,
    decals: Thrown,
    rumble: usize,
    shake: (f32, [f32; MOST]),
    rng: Rng,
    pub deeds: usize,
    /// Wessen Schritte das sind und was er in diesem Bild schon gedrückt hatte
    player: usize,
    pub fresh: Bits,
}
impl Hush {
    pub fn begin(w: &mut World) -> Self {
        w.fx.muted = true;
        Self {
            audio: w.audio.len(),
            events: w.events.len(),
            stamps: w.stamps.len(),
            drops: w.drops.len(),
            sources: w.fx.sources.len(),
            decals: w.decals.keep(),
            rumble: w.desk.rumble.len(),
            shake: (w.shake, w.panes.shake),
            rng: Rng(w.rng.0),
            deeds: 0,
            player: 0,
            fresh: 0,
        }
    }
    pub fn end(self, w: &mut World) {
        self.silence(w);
        w.events.truncate(self.events);
        w.fx.sources.truncate(self.sources);
        w.decals.go_back(&self.decals);
        ((w.shake, w.panes.shake), w.rng) = (self.shake, self.rng);
    }
    /// Nur Klang und Spuren vergessen. Das Übrige soll gelten
    pub fn silence(&self, w: &mut World) {
        w.fx.muted = false;
        w.audio.truncate(self.audio);
        w.stamps.truncate(self.stamps);
        w.drops.truncate(self.drops);
        w.desk.rumble.truncate(self.rumble);
    }
    pub fn new_sounds<'a>(&self, w: &'a World) -> impl Iterator<Item = &'a AudioCmd> {
        w.audio[self.audio..].iter()
    }
}
impl Net {
    /// Läuft gerade eine Wiederholung?
    pub fn repeats(&self) -> bool {
        self.hush.is_some()
    }
    /// Der nächste Aufruf. Danach gehört [`Net::moved`] gerufen
    pub fn job(&mut self, w: &mut World) -> Option<Job> {
        loop {
            match self.todo.pop_front() {
                Some(Todo::Walk(j)) => {
                    if j.again && self.hush.is_none() {
                        let fresh = self.players[j.player].as_ref().map_or(0, |p| p.fresh);
                        let player = j.player;
                        self.hush = Some(Hush { deeds: self.deeds.len(), player, fresh, ..Hush::begin(w) });
                    } else if !j.again {
                        self.speak(w);
                    }
                    let Some(e) = w.get_mut(j.ent) else { continue };
                    // Lenkt sie das Skript gleich, klettert sie auch je Eingabe
                    if let Some(t) = e.char.as_mut().and_then(|c| c.travel.as_mut()) {
                        t.heard = false;
                    }
                    self.players[j.player].iter_mut().for_each(|p| p.turn(j.press));
                    self.moving = Some(j.ent);
                    return Some(j);
                }
                Some(Todo::Settled(k, was)) => {
                    self.speak(w);
                    let Some(ent) = self.players[k].as_ref().and_then(|p| p.figure) else { continue };
                    if let (Some(e), Some(from)) = (w.get_mut(ent), was.from) {
                        let d = from.0 - e.pos;
                        if let Some(c) = &mut e.char {
                            c.slip = if d.length() < 3.0 { d } else { Vec3::ZERO };
                        }
                        e.body2.iter_mut().for_each(|b| b.glide(d.truncate()));
                        if let (Some(s), Some(old)) = (&mut e.sprite, was.sprite) {
                            s.resume(*old);
                        }
                    }
                    if let (Some(v), Some(from)) = (w.car_mut(ent), was.from) {
                        v.glide(from);
                    }
                    let own = self.stage.live.get(&ent).map_or(&[][..], |l| &l.own);
                    let new = was.own.into_iter().zip(own).enumerate().filter(|(_, (a, b))| a != *b);
                    let deed = |(field, (old, new)): (usize, (Value, &Value))| Deed::Field {
                        ent,
                        field,
                        new: new.clone(),
                        old,
                    };
                    self.deeds.extend(new.map(deed));
                }
                None => {
                    self.speak(w);
                    return None;
                }
            }
        }
    }
    fn speak(&mut self, w: &mut World) {
        if let Some(h) = self.hush.take() {
            self.deeds.truncate(h.deeds);
            if let Some(p) = self.players.get_mut(h.player).and_then(Option::as_mut) {
                p.fresh = h.fresh;
            }
            h.end(w);
        }
    }
    /// Ein Auto fährt je Eingabe, sobald das Skript für jede sagt, wohin: beim Server das eines Gastes, beim Gast das
    /// eigene. Wer selbst der Server ist, fährt wie immer mit allen anderen
    fn drive_car(&self, j: Job, w: &mut World) {
        if self.leads() {
            let robot = w.car(j.ent).is_none_or(|v| v.driver.is_some());
            if !self.moves || self.is_local(j.player) || robot {
                return;
            }
            w.car_ahead(j.ent, false);
        }
        // Lose Teile stehen beim Gast fest, beim Server weichen sie aus
        let loose = |id: u32| self.stage.live.get(&id).is_some_and(|l| l.heft.mass > 0.0);
        w.drive_car(j.ent, j.dt, j.again, &loose);
    }
    /// Ein Läufer in 2D geht je Eingabe wie ein Auto
    fn drive_flat(&self, j: Job, w: &mut World) {
        if self.leads() {
            if !self.moves || self.is_local(j.player) {
                return;
            }
            w.ahead2(j.ent, false);
        }
        w.drive2(j.ent, j.dt);
    }
    /// Das Skript hat gesagt, wohin. Jetzt geht die Figur
    pub fn moved(&mut self, j: Job, w: &mut World) {
        self.moving = None;
        if w.car(j.ent).is_some() {
            self.drive_car(j, w);
        } else if w.is_flat() {
            self.drive_flat(j, w);
        } else {
            w.drive(j.ent, j.dt, j.again);
        }
        if let Some(own) = own_of(&mut self.role, &mut self.mates, self.me, j.player)
            && own.ent == Some(j.ent)
        {
            own.stepped(j.press, w, &self.stage, j.ent);
        }
        if j.again {
            // Der Weg der Wiederholung ist nicht der Weg dieses Bildes
            if let Some(c) = w.get_mut(j.ent).and_then(|e| e.char.as_mut()) {
                c.led = None;
            }
        }
    }
}
