//! Lippen ohne Aufnahme: Laute und Betonung kommen aus dem Text, die Dauern aus der Tabelle der Laute.
use super::{
    align::Seg,
    dsp::{BANDS, Frame, STEP},
    lips::Lips,
    phones::{Kind, get},
    text::{Lang, parse},
    voice::{Voice, timeline},
};

/// `secs`: so lange steht die Zeile. Gesprochen wird im eigenen Tempo und nur so viel schneller oder langsamer, dass
/// es passt; davon bleibt am Ende etwas Ruhe.
pub fn lips_of(text: &str, lang: &str, secs: Option<f32>) -> Lips {
    let words = match lang {
        "en" => parse(text, Lang::En),
        // Deutsche Regeln lesen fast, wie es dasteht: gut genug für alle anderen Sprachen
        _ => parse(&latin(text), Lang::De),
    };
    if words.is_empty() {
        return Lips::default();
    }
    let mut segs = timeline(&words, &Voice::default());
    let own = segs.last().unwrap().to;
    let k = secs.map_or(1.0, |s| ((s - 0.2).max(0.3) / own).clamp(0.0, 1.2));
    segs.iter_mut().for_each(|s| (s.from, s.to) = (s.from * k, s.to * k));
    Lips::shape(&segs, &frames(&segs, own * k))
}
/// Lautstärke, wie eine Aufnahme sie hätte
fn frames(segs: &[Seg], len: f32) -> Vec<Frame> {
    let mut at = 0;
    (0..(len / STEP).ceil() as usize)
        .map(|i| {
            while at + 1 < segs.len() && segs[at].to <= i as f32 * STEP {
                at += 1;
            }
            let level = match get(segs[at].phone).kind {
                Kind::Vowel => -3.0 + 3.0 * segs[at].stress,
                Kind::Glide => -7.0,
                Kind::Pause => -45.0,
                _ => -16.0,
            };
            Frame { band: [0.0; BANDS], level, voiced: 0.0, pitch: 0.0 }
        })
        .collect()
}

const CYRILLIC: [&str; 32] = [
    "a", "b", "w", "g", "d", "je", "sch", "s", "i", "j", "k", "l", "m", "n", "o", "p", "r", "s", "t", "u", "f", "ch",
    "z", "tsch", "sch", "sch", "", "i", "", "e", "ju", "ja",
];
/// Fremde Buchstaben in solche, die sich lesen lassen. Schriften aus ganzen Silben bekommen erfundene, aber immer
/// dieselben: Der Mund bewegt sich im richtigen Takt.
fn latin(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut odd = false;
    for c in text.to_lowercase().chars() {
        let n = c as u32;
        match c {
            'à'..='å' if c != 'ä' => out.push('a'),
            'è'..='ë' => out.push('e'),
            'ì'..='ï' | 'ı' => out.push('i'),
            'ò'..='õ' | 'ø' | 'ő' => out.push('o'),
            'ù'..='û' | 'ů' | 'ű' => out.push('u'),
            'ç' | 'ś' | 'ć' => out.push('s'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'š' | 'ş' | 'č' | 'ž' => out.push_str("sch"),
            '。' | '؟' | '？' | '！' | '।' => out.push('.'),
            '，' | '、' | '،' | '；' | '：' => out.push(','),
            'а'..='я' => out.push_str(CYRILLIC[(n - 'а' as u32) as usize]),
            _ if n < 0x250 || !c.is_alphabetic() => out.push(c),
            _ => {
                let h = n.wrapping_mul(0x9e37_79b1) >> 16;
                let (v, k) = (b"aeiou"[h as usize % 5] as char, b"bdfgklmnpstw"[(h >> 5) as usize % 12] as char);
                // Ab hier schreiben Zeichen ganze Silben: Kana, Chinesisch, Hangul
                if n >= 0x3040 {
                    out.extend([k, v, ' ']);
                } else {
                    out.push(if odd { v } else { k });
                    odd = !odd;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_alone_moves_the_mouth_for_as_long_as_the_line() {
        let l = lips_of("With this knee? I got as far as the first bend.", "en", Some(3.0));
        assert!((1.8..2.95).contains(&l.len()), "{}", l.len());
        let open = |a: f32, b: f32| (0..60).map(|i| l.at(a + (b - a) * i as f32 / 60.0)[0]).fold(0.0, f32::max);
        assert!(open(0.0, l.len()) > 0.3);
        // Zwischen den Sätzen geht der Mund zu
        let gap = l.phones().iter().skip(1).find(|p| p.0 == "_").unwrap();
        assert!(l.at((gap.1 + gap.2) * 0.5)[0] < 0.12);
        assert_eq!(
            l.phones().len(),
            lips_of("With this knee? I got as far as the first bend.", "en", None).phones().len()
        );
    }
    #[test]
    fn every_language_has_syllables() {
        for (lang, t) in [
            ("ru", "Подойди ближе."),
            ("zh", "靠近一点。你把冷气放进来了。"),
            ("ar", "اقترب. أنت تدخل البرد."),
            ("fr", "Ça va, élève ?"),
        ] {
            let l = lips_of(t, lang, None);
            assert!(l.phones().len() > 8 && l.len() > 0.7, "{lang}: {:?}", l.phones());
        }
        assert!(lips_of("…", "en", Some(2.0)).is_empty());
    }
}
