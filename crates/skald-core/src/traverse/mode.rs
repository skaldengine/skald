//! In welchem Zustand die Figur gerade ist und womit es weitergeht.
use super::{Ctx, Lip, Me, hang::Hang, rope::Swing, rungs::Rungs, squeeze::Squeeze, swim::Swim, wall::Wall, way::Way};
use crate::anim::Rock;
use glam::Vec3;

/// Womit es weitergeht
pub enum Go {
    /// Auf eigenen Füßen, mit dieser Geschwindigkeit
    Walk(Vec3),
    Fall(Vec3),
    /// Abspringen: wie Fallen, aber mit Absicht
    Jump(Vec3),
    Way(Box<Way>),
    Hang(Lip),
    Wall(Wall),
    Ladder(Rungs),
    Rope(Swing),
    Swim(Swim),
    Squeeze(Squeeze),
}
impl Go {
    /// Haken an den Anfang des Seils `rope` werfen
    pub fn grapple(me: &Me, rope: u32, cx: &Ctx) -> Option<Self> {
        Swing::grapple(me, rope, cx).map(Go::Rope)
    }
}
pub enum Mode {
    Foot,
    Way(Box<Way>),
    Hang(Hang),
    Wall(Wall),
    Ladder(Rungs),
    Rope(Swing),
    Swim(Swim),
    Squeeze(Squeeze),
}
impl Mode {
    pub fn floor(&self) -> f32 {
        if let Mode::Way(w) = self { w.floor } else { f32::MIN }
    }
    /// Fels vor der Figur, in dem Knie und Ellenbogen nicht stecken dürfen
    pub fn rock(&self) -> [Option<Rock>; 2] {
        let one = match self {
            Mode::Way(w) => w.rock,
            // An einer Ecke hat jede Hand ihre eigene Wand
            Mode::Hang(h) => return h.side.map(|l| Some(l.rock(9.0))),
            Mode::Wall(w) => Some(Rock { p: w.plane.p, n: w.plane.n, top: 1e9, deep: 9.0 }),
            Mode::Rope(r) => r.rock(),
            _ => None,
        };
        [one; 2]
    }
    pub fn name(&self) -> &'static str {
        match self {
            Mode::Foot => "foot",
            Mode::Way(w) => w.name,
            Mode::Hang(_) => "hang",
            Mode::Wall(_) => "climb",
            Mode::Ladder(_) => "ladder",
            Mode::Rope(r) if r.braced() => "rappel",
            Mode::Rope(_) => "rope",
            Mode::Swim(s) if s.under => "dive",
            Mode::Swim(_) => "swim",
            Mode::Squeeze(_) => "squeeze",
        }
    }
}
