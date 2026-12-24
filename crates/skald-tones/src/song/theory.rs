//! Tonarten, Akkorde, Melodien. Stufen zählen ab 0 (Grundton) und dürfen über die Oktave hinaus oder darunter gehen.
use skald_sound::dsp::Noise;

pub type Scale = [i32; 7];
pub const MAJOR: Scale = [0, 2, 4, 5, 7, 9, 11];
pub const MINOR: Scale = [0, 2, 3, 5, 7, 8, 10];
/// Heller als Moll: Mittelalter, Dörfer, Abenteuer
pub const DORIAN: Scale = [0, 2, 3, 5, 7, 9, 10];
/// Düster: Der zweite Ton liegt gleich über dem ersten
pub const PHRYGIAN: Scale = [0, 1, 3, 5, 7, 8, 10];
/// Schwebend: Weltraum, Rätsel
pub const LYDIAN: Scale = [0, 2, 4, 6, 7, 9, 11];

pub fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}
/// Halbtöne über dem Grundton
pub fn semis(s: &Scale, step: i32) -> i32 {
    s[step.rem_euclid(7) as usize] + 12 * step.div_euclid(7)
}
/// Dreiklang auf `step`, jeder Ton in der Oktave um `centre`: So wandern die Stimmen kaum
pub fn chord(s: &Scale, root: i32, step: i32, centre: i32) -> Vec<i32> {
    let mut v: Vec<i32> = [0, 2, 4]
        .iter()
        .map(|t| {
            let n = root + semis(s, step + t);
            centre - 6 + (n - centre + 6).rem_euclid(12)
        })
        .collect();
    v.sort_unstable();
    v
}
/// Eine Note: Beginn und Länge in Achteln seit Anfang des Teils, Tonhöhe, Stärke 0..1
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub at: f32,
    pub long: f32,
    pub midi: i32,
    pub power: f32,
}
const FOUR: &[&[i32]] = &[&[3, 1, 2, 2], &[2, 2, 4], &[4, 2, 2], &[2, 1, 1, 4], &[6, 2], &[3, 3, 2], &[2, 2, 2, 2]];
const THREE: &[&[i32]] = &[&[2, 2, 2], &[4, 2], &[3, 1, 2], &[2, 1, 1, 2], &[2, 4]];

/// Ein Gedanke von einem Takt: Längen in Achteln und Schritte von Note zu Note
struct Motif {
    long: &'static [i32],
    steps: Vec<i32>,
}
impl Motif {
    fn new(beats: u32, r: &mut Noise) -> Self {
        let all = if beats == 3 { THREE } else { FOUR };
        let long = all[pick(r, all.len())];
        // Meist kleine Schritte, selten ein Sprung
        let steps = long.iter().map(|_| [-1, 1, -1, 1, 2, -2, 1, -1, 0, 4, -3][pick(r, 11)]).collect();
        Self { long, steps }
    }
}
pub fn pick(r: &mut Noise, n: usize) -> usize {
    ((r.unit() * n as f32) as usize).min(n - 1)
}
/// Melodie über den Akkorden, ein Akkord je Takt. Sie wiederholt ihre Gedanken, betont Töne des Akkords und kommt am
/// Ende zur Ruhe
pub fn melody(s: &Scale, root: i32, chords: &[i32], beats: u32, r: &mut Noise) -> Vec<Note> {
    let motifs: Vec<Motif> = (0..3).map(|_| Motif::new(beats, r)).collect();
    let order = [0, 1, 0, 2, 0, 1, 0, 2];
    let bar = beats as i32 * 2;
    let mut out = vec![];
    let mut step = [0, 2, 4][pick(r, 3)];
    for (i, c) in chords.iter().enumerate() {
        let from = (i as i32 * bar) as f32;
        if i + 1 == chords.len() || i % 8 == 7 {
            // Letzter Takt der Zeile: ein langer Ton, dann Luft
            step = near(step, *c);
            out.push(Note { at: from, long: bar as f32 * 0.7, midi: root + semis(s, step), power: 0.8 });
            continue;
        }
        let m = &motifs[order[i % 8]];
        let mut at = 0;
        for (long, d) in m.long.iter().zip(&m.steps) {
            // Zurück, wenn es zu hoch oder zu tief wird
            step += if step + d > 9 || step + d < -3 { -d } else { *d };
            let strong = at % 4 == 0;
            if strong {
                step = near(step, *c);
            }
            let power = if strong { 0.95 } else { 0.7 };
            let note = Note { at: from + at as f32, long: *long as f32 * 0.92, midi: root + semis(s, step), power };
            out.push(note);
            at += long;
        }
    }
    out
}
/// Nächste Stufe, die zum Akkord auf `c` gehört
fn near(step: i32, c: i32) -> i32 {
    let fits = |x: i32| [0, 2, 4].contains(&(x - c).rem_euclid(7));
    (0..4).flat_map(|d| [step - d, step + d]).find(|x| fits(*x)).unwrap_or(step)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chords_stay_close_and_belong_to_the_key() {
        for s in [MAJOR, MINOR, DORIAN, PHRYGIAN, LYDIAN] {
            for step in 0..7 {
                let v = chord(&s, 50, step, 60);
                assert!(v.iter().all(|n| (54..66).contains(n) && s.contains(&(n - 50).rem_euclid(12))), "{v:?}");
            }
        }
    }
    #[test]
    fn a_melody_fills_its_bars_and_stays_in_the_key() {
        for beats in [3, 4] {
            let v = melody(&MINOR, 57, &[0, 5, 3, 4, 0, 5, 3, 0], beats, &mut Noise::new(3));
            let end = v.iter().fold(0.0f32, |m, n| m.max(n.at + n.long));
            assert!(end <= (8 * beats * 2) as f32 && end > (7 * beats * 2) as f32, "{end}");
            assert!(v.iter().all(|n| MINOR.contains(&(n.midi - 57).rem_euclid(12)) && (48..80).contains(&n.midi)));
            assert!(v.windows(2).all(|w| w[1].at >= w[0].at + w[0].long - 1e-3), "notes of one voice overlap");
        }
    }
}
