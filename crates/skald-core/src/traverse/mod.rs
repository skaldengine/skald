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
mod pull;
mod rope;
mod run;
mod rungs;
mod scale;
mod seed;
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
pub(crate) use seed::Seed;
pub use skald_scene::{LadderDesc, RopeDesc};

use crate::{
    anim::{Acts, Clip, ClipSet, Hold},
    phys::Moved,
};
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
    /// Geht je Eingabe ihres Spielers, nicht einmal je Bild: Ein Skript lenkt sie in `net.move`
    pub(crate) strides: bool,
    /// Für die Eingabe, die gerade an der Reihe ist, ist schon gesagt, was sie will
    pub(crate) heard: bool,
    /// Lage des Leibs nach dem letzten Schritt
    body: Quat,
    /// Umzug des Dings, an dem sie hängt, seit ihrer letzten Eingabe
    pub(crate) owed: Option<Moved>,
    /// So oft sprang sie schon ab oder zum nächsten Halt
    pub leaps: u32,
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
            strides: false,
            heard: false,
            body: Quat::IDENTITY,
            owed: None,
            leaps: 0,
        }
    }
    pub fn attached(&self) -> bool {
        !matches!(self.mode, Mode::Foot)
    }
    /// Schwimmt oder taucht
    pub fn afloat(&self) -> bool {
        matches!(self.mode, Mode::Swim(_))
    }
    /// Das Seil, an dem sie hängt
    pub fn rope(&self) -> Option<u32> {
        if let Mode::Rope(r) = &self.mode { Some(r.id) } else { None }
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
        self.leaps += u32::from(matches!(what, "leap" | "jump"));
        self.told.push(Told { what, value, speed });
    }
}
