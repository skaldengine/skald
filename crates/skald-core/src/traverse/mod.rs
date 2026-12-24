//! Fortbewegung über alles, was keine Treppe ist: Mauern, Kanten, Fels, Leitern, Seile, Wasser. Eine Figur bekommt sie
//! mit `hero:traverse()`. Ohne das gibt es keinen `Travel` und nichts hiervon läuft.
mod apply;
mod ask;
mod beam;
mod check;
mod clips;
mod cord;
mod ctx;
mod foot;
mod hang;
mod holds;
mod jump;
mod ledge;
mod limb;
mod mode;
mod pick;
mod plan;
#[cfg(test)]
mod probe;
mod rope;
mod rungs;
mod scale;
mod squeeze;
mod swim;
#[cfg(test)]
mod tests;
mod wall;
mod way;

pub use apply::Marks;
pub(crate) use apply::{afar, pivot};
pub use ask::{Ask, Free, Opts};
pub use check::Report;
pub use clips::find as pose;
pub use cord::Cord;
pub use ctx::{Ctx, Me};
pub use ledge::Lip;
pub use mode::{Go, Mode};
pub use skald_scene::{LadderDesc, RopeDesc};

use crate::anim::{Acts, Clip, ClipSet, Hold};
use glam::{Quat, Vec3};
use limb::Limbs;
use std::sync::Arc;

/// Meldung an das Skript
#[derive(Clone, Copy, Debug)]
pub struct Told {
    pub what: &'static str,
    pub value: f32,
    pub speed: f32,
}
/// Zustand der Fortbewegung einer Figur
#[derive(Clone)]
pub struct Travel {
    pub opts: Opts,
    pub ask: Ask,
    pub mode: Mode,
    limbs: Limbs,
    /// Setzt die Füße voreinander, 0..1
    pub narrow: f32,
    /// Waagrechter Schwung eines Sprungs, bis sie landet
    flight: Option<Vec3>,
    /// Höchster Punkt, seit sie den Boden verließ
    top: Option<f32>,
    speed_down: f32,
    /// So lange greift sie nicht wieder zu
    cool: f32,
    /// So lange drückt sie schon gegen eine Wand
    push: f32,
    told: Vec<Told>,
    clips: Arc<ClipSet>,
    choice: pick::Choice,
    clip: String,
    /// Richtung zur Kamera hin frei von Fels, für die Prüfung
    out: Vec3,
    /// Wo jedes Körperteil zuletzt frei war
    seen: [Option<Vec3>; 9],
    /// Körperteile, die seit dem Boden schon einmal frei waren, und Sekunden seitdem
    free: [bool; 9],
    held: f32,
    /// Im letzten Bild kam ein neuer Zustand, seine Haltung ist erst in diesem zu sehen
    fresh: bool,
}
/// Was `run` für dieses Bild will
pub struct Frame {
    /// Hält sich fest: Haltung und Lage des Leibs. `None`: läuft auf eigenen Füßen
    pub hold: Option<Hold>,
    pub clip: &'static str,
    /// Stattdessen diese Aufnahme an dieser Stelle
    pub take: Option<(Arc<Clip>, f32)>,
    pub pace: f32,
    pub afloat: f32,
    /// Ohne Halt, aber der Ort steht schon fest (Spalten)
    pub placed: bool,
    /// Sprung in diesem Bild
    pub launch: Option<Vec3>,
    /// Seil und wo es gehalten wird
    pub pull: Option<(u32, cord::Load)>,
    /// Die Haltung springt in diesem Bild
    pub cut: bool,
}

impl Travel {
    pub fn new(opts: Opts, clips: Arc<ClipSet>, acts: Arc<Acts>) -> Self {
        Self {
            opts,
            ask: Ask::default(),
            mode: Mode::Foot,
            limbs: Limbs::default(),
            narrow: 0.0,
            flight: None,
            top: None,
            speed_down: 0.0,
            cool: 0.0,
            push: 0.0,
            told: vec![],
            clips,
            choice: pick::Choice::new(acts),
            clip: String::new(),
            out: Vec3::Z,
            seen: [None; 9],
            free: [false; 9],
            held: 0.0,
            fresh: false,
        }
    }
    pub fn attached(&self) -> bool {
        !matches!(self.mode, Mode::Foot)
    }
    /// Schwimmt oder taucht
    pub fn afloat(&self) -> bool {
        matches!(self.mode, Mode::Swim(_))
    }
    /// Loslassen, aus welcher Lage auch immer. `false`: Sie ging schon auf eigenen Füßen
    pub fn release(&mut self) -> bool {
        let on = self.attached();
        if on {
            (self.mode, self.cool, self.push) = (Mode::Foot, 0.4, 0.0);
            self.bare();
            self.tell("foot", 0.0, 0.0);
        }
        on
    }
    /// An einen anderen Ort versetzt: Weder ihr Schwung noch ihr Sturz kommen mit
    pub fn moved_away(&mut self) {
        (self.flight, self.top, self.speed_down) = (None, None, 0.0);
    }
    /// Nahtlos in eine andere Szene: Ein Sturz geht dort weiter, seine Höhe zählt am neuen Ort
    pub fn shift(&mut self, by: Vec3) {
        self.release();
        self.top = self.top.map(|y| y + by.y);
    }
    /// Kein Glied hält mehr etwas
    fn bare(&mut self) {
        self.limbs = Limbs::default();
        (self.seen, self.free, self.held) = ([None; 9], [false; 9], 0.0);
    }
    /// Von außen gesetzt, etwa vom Wurf eines Hakens
    pub fn take(&mut self, go: Go) {
        self.follow(go);
        self.tell(self.mode.name(), 0.0, 0.0);
    }
    fn tell(&mut self, what: &'static str, value: f32, speed: f32) {
        self.told.push(Told { what, value, speed });
    }
    /// Ein Bild. `me` geht hinein und kommt am neuen Ort heraus
    fn run(&mut self, me: &mut Me, cx: &Ctx) -> Frame {
        self.cool -= cx.dt;
        self.held += cx.dt;
        self.limbs.run(cx);
        let walked = !self.attached();
        if walked {
            self.held = 0.0;
        }
        let f = self.step(me, cx);
        if walked && self.attached() {
            // Vom Boden weg: der neue Zustand bewegt sie schon in diesem Bild
            return Frame { cut: true, ..self.step(me, &Ctx { new: true, ..*cx }) };
        }
        f
    }
    fn step(&mut self, me: &mut Me, cx: &Ctx) -> Frame {
        let ask = self.ask;
        let was = self.mode.name();
        let mut f = Frame {
            hold: None,
            clip: "",
            take: None,
            pace: 1.0,
            afloat: 0.0,
            placed: false,
            launch: None,
            pull: None,
            cut: std::mem::take(&mut self.fresh),
        };
        let before = me.vel;
        let (body, mut go) = match &mut self.mode {
            Mode::Foot => (None, self.on_foot(me, cx, &mut f)),
            Mode::Way(w) => {
                f.clip = w.clip;
                f.pace = clips::find(&self.clips, w.clip).map_or(1.0, |c| c.len / w.len());
                let (b, then) = w.run(me, &mut self.limbs, cx);
                if let Some(t) = &w.take {
                    let (at, pace) = t.now(w.t, w.len(), cx.dt);
                    (f.take, f.pace) = (Some((t.clip.clone(), at)), pace);
                }
                (Some((b, 25.0)), then.map(|t| t.go(me, cx)))
            }
            Mode::Hang(h) => {
                let (b, go) = h.run(me, &mut self.limbs, &ask, cx);
                f.clip = if h.braced { "tr_hang" } else { "tr_dangle" };
                (Some((b, 38.0)), go)
            }
            Mode::Wall(w) => {
                f.clip = "tr_climb";
                let (b, go) = w.run(me, &mut self.limbs, &ask, cx);
                (Some((b, 25.0)), go)
            }
            Mode::Ladder(r) => {
                f.clip = "tr_climb";
                let (b, go) = r.run(me, &mut self.limbs, &ask, cx);
                (Some((b, 10.0)), go)
            }
            Mode::Rope(r) => {
                f.clip = r.clip();
                let (b, go) = r.run(me, &mut self.limbs, &ask, cx);
                f.pull = r.load();
                (Some((b, 40.0)), go)
            }
            Mode::Swim(s) => {
                let (b, go) = s.run(me, &ask, cx);
                (f.clip, f.pace) = s.look();
                f.afloat = clips::afloat(f.clip);
                if self.limbs.0.iter().any(|l| l.goal().w > 0.0) {
                    self.limbs.free(0.2);
                }
                (Some((b, 62.0)), go)
            }
            Mode::Squeeze(q) => {
                (f.clip, f.placed) = ("tr_squeeze", true);
                self.out = q.dir();
                (None, q.run(me, &mut self.limbs, &ask, cx))
            }
        };
        f.hold = match body {
            Some((b, point)) => {
                let (rock, floor) = (self.mode.rock().near(me, cx), self.mode.floor());
                Some(Hold { rock, floor, ..self.limbs.hold(b, point) })
            }
            None if self.attached() => {
                let rock = self.mode.rock().near(me, cx);
                Some(Hold { walks: true, rock, ..self.limbs.hold(Quat::IDENTITY, 0.0) })
            }
            None => None,
        };
        if let Some(Go::Jump(v) | Go::Fall(v)) = &mut go {
            *v += self.mode.ride(me.pos, cx);
        }
        if let Some(b) = f.hold.filter(|h| !h.walks) {
            self.out = b.body * Vec3::Z;
        }
        if let Some(go) = go {
            f.launch = self.follow(go);
            (f.hold, f.placed) = (f.hold.filter(|_| self.attached()), f.placed && self.attached());
        }
        let now = self.mode.name();
        if now != was {
            (self.fresh, f.cut) = (self.attached(), f.cut || !self.attached());
            self.tell(now, 0.0, before.length());
        }
        f
    }
    /// Neuen Zustand annehmen. Gibt die Geschwindigkeit zurück, wenn sie jetzt frei ist.
    fn follow(&mut self, go: Go) -> Option<Vec3> {
        let (mode, out) = match go {
            Go::Walk(v) => (Mode::Foot, Some(v)),
            Go::Fall(v) | Go::Jump(v) => {
                (self.flight, self.cool) = (Some(ctx::level(v)), 0.32);
                (Mode::Foot, Some(v + Vec3::Y * 1e-3))
            }
            Go::Way(w) => (Mode::Way(self.choice.dress(w, &self.clips)), None),
            Go::Hang(l) => (Mode::Hang(hang::Hang::new(l)), None),
            Go::Wall(w) => (Mode::Wall(w), None),
            Go::Ladder(r) => (Mode::Ladder(r), None),
            Go::Rope(r) => (Mode::Rope(r), None),
            Go::Swim(s) => (Mode::Swim(s), None),
            Go::Squeeze(q) => (Mode::Squeeze(q), None),
        };
        self.mode = mode;
        self.push = 0.0;
        if self.attached() {
            (self.flight, self.top) = (None, None);
        } else {
            self.bare();
        }
        out
    }
}
