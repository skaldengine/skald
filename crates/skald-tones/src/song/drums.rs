//! Schlagzeug und seine Muster.
use crate::{
    buf::{Buf, hit},
    kit::Kit,
};
use skald_sound::dsp::Shape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    Kick,
    Snare,
    Hat,
    Open,
    Tom,
    /// Große Trommel, die im ganzen Raum steht
    Taiko,
    Shaker,
    Stick,
    /// Tamburin
    Bells,
}
/// Ein Takt je Zeile, ein Zeichen je Sechzehntel: `x` kräftig, `o` leise, `.` nichts. Kürzere Zeilen wiederholen sich
pub type Beat = &'static [(Drum, &'static str)];

pub const CALM: Beat = &[(Drum::Shaker, "o.x.o.x.o.x.o.x."), (Drum::Kick, "x.......o.......")];
pub const SOFT: Beat = &[(Drum::Taiko, "x.........o....."), (Drum::Shaker, "..o...x...o...x.")];
pub const MARCH: Beat = &[
    (Drum::Taiko, "x..x..x.x..x..xo"),
    (Drum::Kick, "x.......x......."),
    (Drum::Snare, "....x..o....x.oo"),
    (Drum::Hat, "x.o.x.o.x.o.x.o."),
];
pub const WAR: Beat = &[
    (Drum::Taiko, "x..x..x...x.x.oo"),
    (Drum::Tom, "......o.o......x"),
    (Drum::Kick, "x...x...x...x..."),
    (Drum::Stick, "o.oxo.oxo.oxo.ox"),
];
pub const DRIVE: Beat = &[
    (Drum::Kick, "x...x...x...x..."),
    (Drum::Snare, "....x.......x..."),
    (Drum::Hat, "o.x.o.x.o.x.o.xo"),
    (Drum::Open, "..............o."),
];
pub const BREAK: Beat =
    &[(Drum::Kick, "x..x..x...x....."), (Drum::Snare, "....x..o.o..x..o"), (Drum::Hat, "x.x.x.xxx.x.x.x.")];
pub const DANCE: Beat = &[(Drum::Tom, "x...o.o....."), (Drum::Bells, "..x.x...x.x."), (Drum::Stick, "x..ox.x..ox.")];
pub const DREAD: Beat = &[(Drum::Taiko, "x.o............."), (Drum::Taiko, "x.o.........o...")];

impl Drum {
    pub fn play(self, k: &mut Kit, power: f32) -> Buf {
        let hard = k.hard;
        match self {
            Self::Kick => {
                let b = k.tone(0.5, |t| 47.0 + 110.0 * (-t / 0.022).exp()).env(|t| hit(t, 0.001, 0.11));
                let mut o = b.drive(1.3);
                o.lay(0.0, 0.15 + 0.3 * hard, k.slap(3200.0, 0.6, 0.004));
                o
            }
            Self::Snare => {
                let mut o = k.tone(0.3, |t| 185.0 + 90.0 * (-t / 0.012).exp()).env(|t| hit(t, 0.001, 0.055));
                o.lay(0.0, 0.9, k.noise(0.4).high(1400.0).band(3600.0, 0.4).env(|t| hit(t, 0.001, 0.075)));
                o
            }
            Self::Hat => k.noise(0.12).high(7000.0).env(|t| hit(t, 0.0005, 0.018)),
            Self::Open => k.noise(0.6).high(6500.0).env(|t| hit(t, 0.001, 0.13)),
            Self::Tom => {
                let hz = k.near(112.0, 0.05);
                let mut o = k.tone(0.7, move |t| hz * (1.0 + 0.5 * (-t / 0.03).exp())).env(|t| hit(t, 0.0015, 0.14));
                o.lay(0.0, 0.25, k.slap(900.0, 0.6, 0.010));
                o
            }
            Self::Taiko => {
                let hz = k.near(62.0, 0.03);
                let mut o = k.tone(1.4, move |t| hz * (1.0 + 0.45 * (-t / 0.04).exp())).env(|t| hit(t, 0.002, 0.24));
                o.lay(
                    0.0,
                    0.4,
                    k.tone(0.8, move |t| hz * 1.6 * (1.0 + 0.3 * (-t / 0.03).exp())).env(|t| hit(t, 0.002, 0.10)),
                );
                o.lay(0.0, 0.3 + 0.3 * hard * power, k.slap(700.0, 0.5, 0.018));
                o.lay(0.0, 0.18, k.noise(1.0).low(320.0).env(|t| hit(t, 0.004, 0.2)));
                o
            }
            Self::Shaker => k.noise(0.12).sweep(Shape::Bandpass, 1.4, |_| 6200.0).env(|t| hit(t, 0.018, 0.022)),
            Self::Stick => k.strike("wood", 0.5, 1.9, 0.1, 0.9).env(|t| (-t / 0.03).exp()),
            Self::Bells => {
                let mut o = k.noise(0.2).high(6000.0).env(|t| hit(t, 0.001, 0.03));
                let tick = k.slap(8000.0, 0.6, 0.001);
                o.lay(0.0, 0.4, k.ring(tick, 5200.0, 0.07, 0.3, &[1.0, 1.17, 1.39, 1.71]));
                o
            }
        }
    }
    /// Wie laut im Verhältnis zu den anderen
    pub fn share(self) -> f32 {
        match self {
            Self::Kick | Self::Taiko => 1.0,
            Self::Snare => 0.6,
            Self::Tom => 0.6,
            Self::Stick => 0.22,
            Self::Hat | Self::Shaker | Self::Bells => 0.16,
            Self::Open => 0.18,
        }
    }
    /// Links −1, rechts 1
    pub fn side(self) -> f32 {
        match self {
            Self::Hat | Self::Open => 0.35,
            Self::Shaker => -0.4,
            Self::Stick => 0.3,
            Self::Bells => -0.3,
            Self::Tom => -0.2,
            _ => 0.0,
        }
    }
}
