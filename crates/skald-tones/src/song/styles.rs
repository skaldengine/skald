//! Die Stücke: Tempo, Tonart, Akkorde und wer in Ruhe und Kampf spielt.
use super::{
    drums::{self, Beat},
    theory::{DORIAN, LYDIAN, MAJOR, MINOR, PHRYGIAN, Scale},
    voices::Voice,
};

/// Was ein Instrument spielt
#[derive(Clone, Copy, Debug)]
pub enum Role {
    /// Ganze Akkorde
    Pad,
    /// Akkordtöne nacheinander, so viele je Schlag
    Arp(u32),
    /// Ein tiefer Ton je Takt
    Root,
    /// Bass, so viele Töne je Schlag
    Pulse(u32),
    /// Kurze Akkorde auf den Schlägen
    Stabs,
    Melody,
    Drums(Beat),
}
/// Eine Spur. `[ab, ganz da]` der Stärke, mit der sie kommt, `None` = immer
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    /// Ende des Dateinamens
    pub name: &'static str,
    pub role: Role,
    pub voice: Voice,
    /// Lautstärke in dB und Oktaven über der Mitte
    pub volume: f32,
    pub octave: i32,
    pub rise: Option<[f32; 2]>,
}
const fn on(name: &'static str, role: Role, voice: Voice, volume: f32, octave: i32) -> Layer {
    Layer { name, role, voice, volume, octave, rise: None }
}
const fn from(at: f32, l: Layer) -> Layer {
    Layer { rise: Some([at, at + 0.15]), ..l }
}
const fn beat(name: &'static str, b: Beat, volume: f32) -> Layer {
    on(name, Role::Drums(b), Voice::Bass, volume, 0)
}
pub struct Style {
    pub name: &'static str,
    pub about: &'static str,
    pub bpm: f32,
    pub beats: u32,
    /// Grundton als MIDI-Nummer, 57 = A
    pub root: i32,
    pub scale: Scale,
    /// Stufen der Akkorde, einer je Takt, die Saat wählt eine Reihe
    pub calm: &'static [[i32; 4]],
    pub fight: &'static [[i32; 4]],
    pub quiet: &'static [Layer],
    pub loud: &'static [Layer],
}
use Role::{Arp, Melody, Pad, Pulse, Root, Stabs};
use Voice::{Bass, Bell, Blip, Brass, Choir, Drone, Flute, Growl, Keys, Pluck, Strings};

pub const ALL: &[Style] = &[
    Style {
        name: "adventure",
        about: "Setting out: strings, flute, plucked strings. Fight with drums and brass",
        bpm: 92.0,
        beats: 4,
        root: 50,
        scale: DORIAN,
        calm: &[[0, 6, 3, 0], [0, 3, 6, 4], [0, 2, 6, 3]],
        fight: &[[0, 0, 6, 3], [0, 5, 6, 4]],
        quiet: &[
            on("pad", Pad, Strings, -7.0, 0),
            on("arp", Arp(2), Pluck, -9.0, 0),
            from(0.15, on("melody", Melody, Flute, -6.0, 1)),
            from(0.35, on("bass", Root, Bass, -8.0, -1)),
            from(0.5, beat("drums", drums::CALM, -12.0)),
        ],
        loud: &[
            on("drums", Role::Drums(drums::MARCH), Bass, -2.0, 0),
            on("bass", Pulse(2), Growl, -9.0, -1),
            on("pad", Pad, Strings, -8.0, 0),
            from(0.5, on("stabs", Stabs, Brass, -9.0, 0)),
            from(0.65, on("melody", Melody, Brass, -6.0, 0)),
        ],
    },
    Style {
        name: "calm",
        about: "Peace: piano, soft strings, a bell. For villages, menus, gardens",
        bpm: 72.0,
        beats: 4,
        root: 53,
        scale: MAJOR,
        calm: &[[0, 5, 3, 4], [0, 4, 5, 3], [3, 0, 4, 5]],
        fight: &[[5, 3, 0, 4], [5, 3, 1, 4]],
        quiet: &[
            on("keys", Arp(1), Keys, -7.0, 0),
            on("pad", Pad, Strings, -10.0, 0),
            from(0.2, on("melody", Melody, Keys, -5.0, 1)),
            from(0.5, on("bells", Arp(2), Bell, -14.0, 1)),
        ],
        loud: &[
            on("keys", Arp(2), Keys, -7.0, 0),
            on("pad", Pad, Strings, -8.0, 0),
            on("bass", Root, Bass, -7.0, -1),
            from(0.4, beat("drums", drums::DRIVE, -9.0)),
            from(0.6, on("melody", Melody, Strings, -6.0, 1)),
        ],
    },
    Style {
        name: "dark",
        about: "Caves, crypts, horror: drones, a choir, single bells. Fight with war drums",
        bpm: 66.0,
        beats: 4,
        root: 48,
        scale: PHRYGIAN,
        calm: &[[0, 0, 1, 0], [0, 5, 1, 0]],
        fight: &[[0, 1, 0, 6], [0, 0, 5, 1]],
        quiet: &[
            on("drone", Root, Drone, -5.0, -1),
            from(0.15, on("choir", Pad, Choir, -11.0, 0)),
            from(0.3, on("bells", Melody, Bell, -12.0, 1)),
            from(0.5, beat("drums", drums::DREAD, -8.0)),
        ],
        loud: &[
            on("drums", Role::Drums(drums::WAR), Bass, -2.0, 0),
            on("bass", Pulse(2), Growl, -8.0, -1),
            on("choir", Pad, Choir, -8.0, 0),
            from(0.5, on("stabs", Stabs, Brass, -8.0, 0)),
        ],
    },
    Style {
        name: "battle",
        about: "A fight from the first bar: war drums, driving strings, brass",
        bpm: 138.0,
        beats: 4,
        root: 50,
        scale: MINOR,
        calm: &[[0, 0, 5, 6], [0, 5, 3, 4]],
        fight: &[[0, 5, 6, 4], [0, 6, 5, 4]],
        quiet: &[
            on("bass", Pulse(2), Bass, -7.0, -1),
            on("pad", Pad, Strings, -10.0, 0),
            from(0.2, beat("drums", drums::SOFT, -6.0)),
            from(0.5, on("arp", Arp(4), Pluck, -11.0, 0)),
        ],
        loud: &[
            on("drums", Role::Drums(drums::WAR), Bass, -2.0, 0),
            on("bass", Pulse(4), Growl, -10.0, -1),
            on("arp", Arp(4), Strings, -10.0, 0),
            from(0.3, on("stabs", Stabs, Brass, -8.0, 0)),
            from(0.6, on("melody", Melody, Brass, -5.0, 0)),
        ],
    },
    Style {
        name: "space",
        about: "Space and science: wide pads, blips, a slow bass",
        bpm: 84.0,
        beats: 4,
        root: 48,
        scale: LYDIAN,
        calm: &[[0, 1, 0, 4], [0, 4, 1, 5]],
        fight: &[[5, 3, 0, 1], [5, 5, 3, 4]],
        quiet: &[
            on("drone", Root, Drone, -8.0, -1),
            on("pad", Pad, Choir, -10.0, 0),
            from(0.2, on("arp", Arp(4), Blip, -13.0, 1)),
            from(0.4, on("melody", Melody, Bell, -9.0, 1)),
        ],
        loud: &[
            on("bass", Pulse(4), Growl, -8.0, -1),
            on("arp", Arp(4), Blip, -9.0, 0),
            on("pad", Pad, Strings, -11.0, 0),
            on("drums", Role::Drums(drums::BREAK), Bass, -5.0, 0),
            from(0.6, on("melody", Melody, Blip, -6.0, 1)),
        ],
    },
    Style {
        name: "village",
        about: "A dance in three: plucked strings, flute, tambourine",
        bpm: 116.0,
        beats: 3,
        root: 55,
        scale: DORIAN,
        calm: &[[0, 6, 0, 4], [0, 3, 6, 0]],
        fight: &[[0, 6, 3, 6], [0, 3, 0, 6]],
        quiet: &[
            on("pluck", Arp(2), Pluck, -7.0, 0),
            on("bass", Root, Pluck, -8.0, -1),
            from(0.15, on("melody", Melody, Flute, -6.0, 1)),
            from(0.4, beat("drums", drums::DANCE, -10.0)),
        ],
        loud: &[
            on("drums", Role::Drums(drums::DANCE), Bass, -5.0, 0),
            on("pluck", Arp(4), Pluck, -8.0, 0),
            on("bass", Pulse(1), Bass, -7.0, -1),
            on("pad", Pad, Strings, -11.0, 0),
            from(0.4, on("melody", Melody, Strings, -6.0, 1)),
        ],
    },
    Style {
        name: "puzzle",
        about: "Thinking: bells and plucked strings that do not get in the way",
        bpm: 96.0,
        beats: 4,
        root: 52,
        scale: LYDIAN,
        calm: &[[0, 1, 5, 4], [0, 5, 1, 4]],
        fight: &[[5, 1, 0, 4], [5, 4, 1, 4]],
        quiet: &[
            on("bells", Arp(2), Bell, -9.0, 1),
            on("pad", Pad, Strings, -12.0, 0),
            from(0.3, on("bass", Root, Bass, -9.0, -1)),
            from(0.5, on("melody", Melody, Keys, -8.0, 1)),
        ],
        loud: &[
            on("bells", Arp(4), Bell, -11.0, 1),
            on("bass", Pulse(2), Bass, -7.0, -1),
            on("pluck", Arp(2), Pluck, -9.0, 0),
            on("drums", Role::Drums(drums::CALM), Bass, -9.0, 0),
        ],
    },
    Style {
        name: "chase",
        about: "Racing, flight, a clock that runs: synthesizers over a straight beat",
        bpm: 144.0,
        beats: 4,
        root: 52,
        scale: MINOR,
        calm: &[[0, 5, 2, 6], [0, 3, 5, 6]],
        fight: &[[0, 5, 2, 6], [0, 6, 5, 6]],
        quiet: &[
            on("bass", Pulse(2), Growl, -7.0, -1),
            on("pad", Pad, Strings, -12.0, 0),
            from(0.2, on("arp", Arp(4), Blip, -10.0, 1)),
            from(0.4, beat("drums", drums::DRIVE, -6.0)),
        ],
        loud: &[
            on("drums", Role::Drums(drums::DRIVE), Bass, -2.0, 0),
            on("bass", Pulse(4), Growl, -7.0, -1),
            on("arp", Arp(4), Blip, -9.0, 1),
            on("pad", Pad, Strings, -12.0, 0),
            from(0.5, on("melody", Melody, Blip, -5.0, 1)),
        ],
    },
];
pub fn find(name: &str) -> Option<&'static Style> {
    ALL.iter().find(|s| s.name == name)
}
