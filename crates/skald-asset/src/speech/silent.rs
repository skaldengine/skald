//! Lippen für eine Zeile ohne Aufnahme: die Laute des Textes mit ihrer üblichen Dauer, auf die Länge der Zeile gebracht.
use super::{
    align::Seg,
    dsp::{BANDS, Frame, STEP},
    lips::Lips,
    phones::{Kind, get},
    text::{Lang, guess, parse, silence},
};

/// Vor dem ersten Laut und nach dem letzten bleibt der Mund so lange zu
const REST: f32 = 0.12;
/// Schneller oder langsamer spricht niemand. Ist mehr Zeit da, schweigt die Figur am Ende.
const TEMPO: std::ops::RangeInclusive<f32> = 0.65..=1.25;

pub fn silent(text: &str, lang: Option<Lang>, secs: f32) -> Lips {
    let words = parse(text, lang.unwrap_or_else(|| guess(text)));
    let mut segs: Vec<Seg> = vec![];
    let mut t = 0.0;
    let mut put = |phone: u8, len: f32, stress: f32| {
        segs.push(Seg { phone, from: t, to: t + len, stress });
        t += len;
    };
    for w in &words {
        for (i, p) in w.phones.iter().enumerate() {
            let heavy = i == w.stress && w.heavy;
            let stress = if heavy { 1.0 } else { 0.0 };
            put(*p, get(*p).ms * 0.001 * if heavy { 1.15 } else { 0.95 }, stress);
        }
        if w.pause > 0.0 {
            put(silence(), w.pause, 0.0);
        }
    }
    if segs.is_empty() || !secs.is_finite() || secs < REST * 3.0 {
        return Lips::default();
    }
    // Die Pause hinter dem letzten Satz zählt nicht zum Sprechen
    let end = segs.iter().rev().find(|s| get(s.phone).kind != Kind::Pause).map_or(t, |s| s.to);
    let k = ((secs - REST * 2.0) / end).clamp(*TEMPO.start(), *TEMPO.end());
    for s in &mut segs {
        (s.from, s.to) = (REST + s.from * k, REST + s.to * k);
    }
    Lips::shape(&segs, &frames(&segs, secs))
}
/// Lautstärke und Tonhöhe, wie sie eine Aufnahme hätte: betonte Silben lauter und höher, zum Satzende fällt der Ton.
fn frames(segs: &[Seg], secs: f32) -> Vec<Frame> {
    let mut i = 0;
    (0..(secs / STEP).ceil() as usize)
        .map(|n| {
            let t = n as f32 * STEP;
            while i + 1 < segs.len() && segs[i].to < t {
                i += 1;
            }
            let (s, p) = (segs[i], get(segs[i].phone));
            let on = t >= s.from && t < s.to && p.kind != Kind::Pause;
            let voiced = on && !matches!(p.kind, Kind::Fric(false) | Kind::Stop(false));
            Frame {
                band: [0.0; BANDS],
                level: if on { p.level + s.stress * 3.0 } else { -45.0 },
                voiced: if voiced { 1.0 } else { 0.0 },
                pitch: if voiced { 118.0 * (1.0 + s.stress * 0.12) } else { 0.0 },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::STRESS;

    #[test]
    fn the_mouth_follows_the_words() {
        let l = silent("Mama kam am Abend. Papa blieb.", Some(Lang::De), 3.0);
        assert!((l.len() - 3.0).abs() < 0.05, "{}", l.len());
        let max = |k: usize| (0..300).map(|i| l.at(i as f32 * 0.01)[k]).fold(0.0, f32::max);
        // Offen beim a, zu beim m und p, und mindestens eine Silbe ist betont
        assert!(max(0) > 0.4 && max(3) > 0.8 && max(STRESS) > 0.2, "{} {} {}", max(0), max(3), max(STRESS));
        assert!(l.at(0.0)[0] < 0.2 && l.at(2.98)[0] < 0.2);
    }
    #[test]
    fn a_long_line_ends_in_silence() {
        let l = silent("Nein.", None, 6.0);
        assert!((3..6).all(|t| l.at(t as f32)[0] < 0.1));
        assert!(silent("…", None, 2.0).is_empty());
    }
}
