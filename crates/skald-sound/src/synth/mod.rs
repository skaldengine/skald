//! Gerechnete Klänge: Wind, Feuer, Wasser, Rollen, Gleiten, Stoff, Rüstung, Schläge. Sie wiederholen sich nie und
//! folgen dem Spiel stufenlos. Namen im Spiel: `synth:wind` usw.
mod air;
mod engine;
mod fire;
mod solid;
mod tyre;
mod water;

use crate::dsp::{Biquad, Coef, Shape};

/// Werte: [Kraft oder Tempo 0..1, Tonhöhe (1 = normal), Körnung 0..1, Eigenes]
pub type Values = [f32; 4];
pub const START: Values = [0.5, 1.0, 0.5, 0.5];

pub trait Synth: Send {
    fn set(&mut self, v: Values);
    /// Beide Kanäle gleich. `false`: Der Klang ist zu Ende
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool;
}
type Make = fn(u32, Values) -> Box<dyn Synth>;
const KINDS: [(&str, Make); 29] = [
    ("wind", |s, v| Box::new(air::Wind::new(s, v))),
    ("cloth", |s, v| Box::new(air::Cloth::new(s, v))),
    ("slide", |s, v| Box::new(air::Slide::new(s, v))),
    ("fire", |s, v| Box::new(fire::Fire::new(s, v))),
    ("brook", |s, v| Box::new(water::Brook::new(s, v))),
    ("waterfall", |s, v| Box::new(water::Fall::new(s, v))),
    ("rain", |s, v| Box::new(water::Rain::new(s, v))),
    ("roll", |s, v| Box::new(solid::Roll::new(s, v))),
    ("armour", |s, v| Box::new(solid::Armour::new(s, v))),
    ("wood", |s, v| Box::new(solid::Strike::new(s, v, &solid::WOOD))),
    ("stone", |s, v| Box::new(solid::Strike::new(s, v, &solid::STONE))),
    ("metal", |s, v| Box::new(solid::Strike::new(s, v, &solid::METAL))),
    ("glass", |s, v| Box::new(solid::Strike::new(s, v, &solid::GLASS))),
    ("clap", |s, _| Box::new(solid::Clap::new(s))),
    ("engine_i3", |s, v| Box::new(engine::Engine::new(s, v, &engine::I3))),
    ("engine_i4", |s, v| Box::new(engine::Engine::new(s, v, &engine::I4))),
    ("engine_i5", |s, v| Box::new(engine::Engine::new(s, v, &engine::I5))),
    ("engine_i6", |s, v| Box::new(engine::Engine::new(s, v, &engine::I6))),
    ("engine_f4", |s, v| Box::new(engine::Engine::new(s, v, &engine::F4))),
    ("engine_f6", |s, v| Box::new(engine::Engine::new(s, v, &engine::F6))),
    ("engine_v6", |s, v| Box::new(engine::Engine::new(s, v, &engine::V6))),
    ("engine_v8", |s, v| Box::new(engine::Engine::new(s, v, &engine::V8))),
    ("engine_v8flat", |s, v| Box::new(engine::Engine::new(s, v, &engine::V8FLAT))),
    ("engine_v10", |s, v| Box::new(engine::Engine::new(s, v, &engine::V10))),
    ("engine_v12", |s, v| Box::new(engine::Engine::new(s, v, &engine::V12))),
    ("engine_diesel", |s, v| Box::new(engine::Engine::new(s, v, &engine::DIESEL))),
    ("engine_kart", |s, v| Box::new(engine::Engine::new(s, v, &engine::KART))),
    ("engine_electric", |s, v| Box::new(engine::Electric::new(s, v))),
    ("tyre", |s, v| Box::new(tyre::Tyre::new(s, v))),
];
/// Vorsilbe im Namen
pub const PREFIX: &str = "synth:";

pub fn names() -> impl Iterator<Item = &'static str> {
    KINDS.iter().map(|k| k.0)
}
/// Endet von selbst, gehört also nicht in eine Schleife
pub fn ends(name: &str) -> bool {
    ["wood", "stone", "metal", "glass", "clap"].contains(&name)
}
/// `name` ohne Vorsilbe
pub fn make(name: &str, seed: u32, v: Values) -> Option<Box<dyn Synth>> {
    KINDS.iter().find(|k| k.0 == name).map(|k| k.1(seed, v))
}

/// Filter, dessen Frequenz wandert
struct Moving {
    s: Shape,
    q: f32,
    c: Coef,
    z: Biquad,
}
impl Moving {
    fn new(s: Shape, q: f32) -> Self {
        Self { s, q, c: Coef::OPEN, z: Biquad::default() }
    }
    fn tune(&mut self, hz: f32) {
        self.c = Coef::new(self.s, hz, self.q, 0.0);
    }
    fn tick(&mut self, x: f32) -> f32 {
        self.z.tick(&self.c, x)
    }
}
/// So oft wandern die Filter (Abtastungen)
const PART: usize = 32;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_sound_is_audible_and_in_bounds() {
        let mut bad = vec![];
        for n in names() {
            // Bei Motoren ist der zweite Wert die Drehzahl in Tausend
            let turn = if n.starts_with("engine") { 5.0 } else { 1.0 };
            let mut s = make(n, 5, [0.8, turn, 0.6, 0.5]).unwrap();
            let (mut e, mut most, mut count, mut over) = (0.0, 0.0f32, 0, false);
            // Metall klingt sechs Sekunden
            for _ in 0..if ends(n) { 1400 } else { 400 } {
                let mut x = [[0.0; 2]; 240];
                let go = s.fill(&mut x);
                e += x.iter().map(|x| x[0] * x[0]).sum::<f32>();
                most = x.iter().fold(most, |m, x| m.max(x[0].abs()));
                count += 240;
                if !go {
                    over = true;
                    break;
                }
            }
            assert_eq!(ends(n), over, "{n}");
            let rms = crate::db((e / count as f32).sqrt());
            println!("{n:10} {rms:6.1} dB, peak {:5.1} dB, {:.2} s", crate::db(most), count as f32 / 48000.0);
            if !(-46.0..-10.0).contains(&rms) || most >= 1.5 {
                bad.push(format!("{n}: {rms:.1} dB, peak {most:.2}"));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
    #[test]
    fn same_seed_same_sound() {
        let run = |seed| {
            let mut x = [[0.0; 2]; 2000];
            make("fire", seed, START).unwrap().fill(&mut x);
            x
        };
        assert!(run(3) == run(3) && run(3) != run(4));
    }
}
