//! Wer spielt wann welche Note: Aus einer Spur wird Klang.
use super::{
    drums::Beat,
    styles::{Layer, Role, Style},
    theory::{Note, chord, hz, melody, pick, semis},
    voices::Voice,
};
use crate::{buf::HZ, kit::Kit, level::Sides};

pub struct Song {
    pub style: &'static Style,
    pub root: i32,
    /// Stufe des Akkords je Takt
    pub chords: Vec<i32>,
    pub hard: f32,
}
/// Mitte der Akkorde (MIDI), Oktaven zählen von hier
const MIDDLE: i32 = 60;

impl Song {
    /// Länge eines Achtels (s)
    fn eighth(&self) -> f32 {
        30.0 / self.style.bpm
    }
    /// Genau so lang wie der Teil, danach nur noch, was ausklingt
    pub fn play(&self, l: &Layer, seed: u32) -> Sides {
        let mut k = Kit::new(seed, 0.0, self.hard, 1.0, 1.0);
        let bar = self.style.beats as f32 * 2.0;
        let secs = self.chords.len() as f32 * bar * self.eighth();
        let mut out: Sides = vec![vec![0.0; (secs * HZ).round() as usize]; 2];
        if let Role::Drums(b) = l.role {
            self.drums(b, &mut k, &mut out);
            return out;
        }
        for n in self.notes(l, &mut k) {
            // Niemand spielt auf die Tausendstel genau
            let at = (n.at * self.eighth() + k.rnd(0.0, 0.012)).max(0.0);
            let two = l.voice.play(&mut k, hz(n.midi as f32), n.long * self.eighth(), n.power, self.hard);
            two.iter().zip(&mut out).for_each(|(b, o)| lay(o, at, 1.0, &b.x));
        }
        out
    }
    fn notes(&self, l: &Layer, k: &mut Kit) -> Vec<Note> {
        let (s, bar) = (self.style, self.style.beats as f32 * 2.0);
        let mut v = vec![];
        if matches!(l.role, Role::Melody) {
            v = melody(&s.scale, self.root, &self.chords, s.beats, &mut k.r);
            // In die Lage des Instruments
            let shift = 12 * ((MIDDLE + 12 * l.octave - self.root) as f32 / 12.0).round() as i32;
            v.iter_mut().for_each(|n| n.midi += shift);
            return v;
        }
        // Tiefster Ton des Akkords in der Lage des Basses: nicht unter dem, was Lautsprecher können
        let low = |step: i32| {
            let n = self.root + semis(&s.scale, step);
            let from = MIDDLE + 12 * l.octave - 14;
            from + (n - from).rem_euclid(12)
        };
        for (i, c) in self.chords.iter().enumerate() {
            let from = i as f32 * bar;
            let tones = chord(&s.scale, self.root, *c, MIDDLE + 12 * l.octave);
            match l.role {
                Role::Pad => {
                    v.extend(tones.iter().map(|m| Note { at: from, long: bar, midi: *m, power: 0.8 }));
                    v.push(Note { at: from, long: bar, midi: low(*c), power: 0.6 });
                }
                Role::Root => v.push(Note { at: from, long: bar * 0.95, midi: low(*c), power: 0.9 }),
                Role::Pulse(per) => {
                    let gap = 2.0 / per as f32;
                    for j in 0..s.beats * per {
                        let on = j % per == 0;
                        // Vor dem Taktwechsel die Quinte, sonst der Grundton
                        let last = j + 1 == s.beats * per && per > 1;
                        let midi = if last { low(*c + 4) } else { low(*c) };
                        let power = if on { 0.95 } else { 0.65 };
                        v.push(Note { at: from + j as f32 * gap, long: gap * 0.8, midi, power });
                    }
                }
                Role::Arp(per) => {
                    let gap = 2.0 / per as f32;
                    let ladder: Vec<i32> = tones.iter().copied().chain(tones.iter().map(|t| t + 12)).collect();
                    for j in 0..(s.beats * per) as usize {
                        // Hinauf und wieder herunter
                        let round = ladder.len() * 2 - 2;
                        let u = j % round;
                        let midi = ladder[if u < ladder.len() { u } else { round - u }];
                        let power = if j % per as usize == 0 { 0.9 } else { 0.62 };
                        v.push(Note { at: from + j as f32 * gap, long: gap * 1.4, midi, power });
                    }
                }
                Role::Stabs => {
                    let hits: &[f32] =
                        if s.beats == 3 { &[0.0, 3.0] } else { [&[0.0, 3.0, 6.0][..], &[0.0, 5.0]][i % 2] };
                    for at in hits {
                        let one = |m: &i32| Note { at: from + at, long: 0.9, midi: *m, power: 0.9 };
                        v.extend(tones.iter().map(one));
                    }
                }
                Role::Melody | Role::Drums(_) => {}
            }
        }
        v
    }
    fn drums(&self, b: Beat, k: &mut Kit, out: &mut Sides) {
        let (step, per) = (self.eighth() * 0.5, self.style.beats as usize * 4);
        for bar in 0..self.chords.len() {
            // Jeder vierte Takt füllt die Lücke am Ende
            let fill = bar % 4 == 3;
            for (d, row) in b {
                let row = row.as_bytes();
                for j in 0..per {
                    let mut power = match row[j % row.len()] {
                        b'x' => 1.0,
                        b'o' => 0.5,
                        _ => 0.0,
                    };
                    if fill && j + 4 >= per && power == 0.0 && pick(&mut k.r, 3) == 0 {
                        power = 0.45;
                    }
                    if power == 0.0 {
                        continue;
                    }
                    let power = power * k.rnd(0.85, 1.0);
                    let x = d.play(k, power);
                    let g = power * d.share() / x.top().max(1e-9);
                    let at = (bar * per + j) as f32 * step + k.rnd(0.0, 0.005);
                    for (o, side) in out.iter_mut().zip([1.0 - d.side(), 1.0 + d.side()]) {
                        lay(o, at, g * side, &x.x);
                    }
                }
            }
        }
    }
}
/// Legt `x` ab `at` Sekunden darüber, `o` wächst, wenn es nicht reicht
fn lay(o: &mut Vec<f32>, at: f32, g: f32, x: &[f32]) {
    let from = (at * HZ) as usize;
    if o.len() < from + x.len() {
        o.resize(from + x.len(), 0.0);
    }
    o[from..].iter_mut().zip(x).for_each(|(o, x)| *o += x * g);
}
/// Vier Töne hinauf oder hinab, dann ein Akkord
pub fn sting(s: &'static Style, root: i32, good: bool, hard: f32, seed: u32) -> Sides {
    let mut k = Kit::new(seed, 0.0, hard, 1.0, 1.0);
    let lead = s.quiet.iter().chain(s.loud).find(|l| matches!(l.role, Role::Melody)).map_or(Voice::Bell, |l| l.voice);
    let e = 30.0 / s.bpm.max(100.0);
    let steps: [i32; 4] = if good { [0, 2, 4, 7] } else { [4, 3, 1, 0] };
    let base = root + 12 * ((MIDDLE - root) as f32 / 12.0).round() as i32;
    let mut out: Sides = vec![vec![], vec![]];
    let mut play = |v: Voice, at: f32, long: f32, midi: i32, power: f32| {
        let two = v.play(&mut k, hz(midi as f32), long, power, hard);
        two.iter().zip(&mut out).for_each(|(b, o)| lay(o, at, 1.0, &b.x));
    };
    for (i, d) in steps.iter().enumerate() {
        let long = if i == 3 { 6.0 * e } else { e * 0.9 };
        play(lead, i as f32 * e, long, base + semis(&s.scale, *d), 0.9);
    }
    // Gewonnen klingt hell, auch in einer dunklen Tonart: Dur auf dem Grundton. Verloren: Moll
    for t in [0, if good { 4 } else { 3 }, 7] {
        play(Voice::Strings, 3.0 * e, 6.0 * e, base + t, 0.35);
    }
    play(Voice::Bass, 3.0 * e, 5.0 * e, base - 24, 0.5);
    out
}
