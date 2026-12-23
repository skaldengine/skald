//! Prüft an der eigenen Stimme, deren wahre Zeiten bekannt sind: findet das Ausrichten die Laute wieder?
use super::{
    dsp::{RATE, frames, resample},
    phones::{Kind, get},
    *,
};

const DE: &str = "Hör mir zu, Wanderer. Der Berg schläft nicht, er wartet nur. Mach die Augen auf!";
const EN: &str = "Listen to me, traveller. The mountain is not asleep, it only waits. Open your eyes!";

/// Mittlerer Fehler der Lautgrenzen in Sekunden
fn error(text: &str, lang: Lang, v: &Voice) -> f32 {
    let (x, want) = speak(text, lang, v);
    let f = frames(&resample(&x, voice::RATE, RATE));
    let got = segments(&f, Some((text, Some(lang))));
    let sound = |s: &&Seg| get(s.phone).kind != Kind::Pause;
    let (a, b): (Vec<_>, Vec<_>) = (want.iter().filter(sound).collect(), got.iter().filter(sound).collect());
    assert_eq!(a.iter().map(|s| s.phone).collect::<Vec<_>>(), b.iter().map(|s| s.phone).collect::<Vec<_>>());
    for (a, b) in a.iter().zip(&b).filter(|(a, b)| (a.from - b.from).abs() > 0.05) {
        println!("  {} at {:.2} s: {:+.0} ms", get(a.phone).sym, a.from, (b.from - a.from) * 1000.0);
    }
    a.iter().zip(&b).map(|(a, b)| (a.from - b.from).abs()).sum::<f32>() / a.len() as f32
}

#[test]
fn text_finds_its_place_in_the_sound() {
    let old = Voice { pitch: 92.0, speed: 0.85, size: 0.97, breath: 0.5, rough: 0.6, tune: 0.9 };
    let small = Voice { pitch: 210.0, speed: 1.2, size: 1.16, ..Voice::default() };
    let mut bad = false;
    for (t, l) in [(DE, Lang::De), (EN, Lang::En)] {
        for v in [Voice::default(), old, small] {
            let e = error(t, l, &v);
            println!("{l:?} {:.0} Hz: {:.0} ms", v.pitch, e * 1000.0);
            // Die heisere alte Stimme rauscht so stark, dass Laute ineinanderlaufen
            bad |= e > if v.rough > 0.5 { 0.035 } else { 0.022 };
        }
    }
    assert!(!bad, "boundaries are too far off on average, see above");
}

#[test]
fn german_words_stress_a_vowel() {
    for w in ["berg", "nicht", "der", "stadt", "wanderer", "geschlagen"] {
        let (p, at) = super::german::word(w);
        assert!(get(p[at]).kind == Kind::Vowel, "{w}");
    }
}
/// Ohne Text zählt, ob der Mund zur rechten Zeit offen, rund und geschlossen ist
#[test]
fn sound_alone_moves_the_mouth() {
    let (x, _) = speak(DE, Lang::De, &Voice::default());
    let (with, without) = (lips(&x, voice::RATE, Some((DE, None))), lips(&x, voice::RATE, None));
    for (k, name, least) in [(0, "jaw", 0.6), (2, "round", 0.4)] {
        let (a, b): (Vec<f32>, Vec<f32>) = (0..(with.len() * 50.0) as usize)
            .map(|i| i as f32 * 0.02)
            .map(|t| (with.at(t)[k], without.at(t)[k]))
            .unzip();
        let r = similar(&a, &b);
        println!("{name}: {r:.2}");
        assert!(r > least, "{name}: only {r:.2} alike");
    }
}
/// Korrelation
fn similar(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len() as f32;
    let (ma, mb) = (a.iter().sum::<f32>() / n, b.iter().sum::<f32>() / n);
    let (mut ab, mut aa, mut bb) = (0.0, 1e-9, 1e-9);
    for (x, y) in a.iter().zip(b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma).powi(2);
        bb += (y - mb).powi(2);
    }
    ab / (aa * bb).sqrt()
}

#[test]
fn lips_close_and_survive_saving() {
    let (x, segs) = speak("Mama bebt.", Lang::De, &Voice::default());
    let l = lips(&x, voice::RATE, Some(("Mama bebt.", Some(Lang::De))));
    // Beide m schließen den Mund ganz, das a dazwischen öffnet ihn
    let mid = |i: usize| (segs[i].from + segs[i].to) * 0.5;
    assert!(l.at(mid(1))[3] > 0.9 && l.at(mid(3))[3] > 0.9, "{:?}", l.phones());
    assert!(l.at(mid(2))[0] > 0.45 && l.at(mid(2))[3] < 0.3, "{:?}", l.at(mid(2)));
    assert!(l.at(-1.0).iter().chain(&l.at(99.0)).all(|v| *v == 0.0));
    let p = std::env::temp_dir().join(format!("skald_lips_{}.lips", std::process::id()));
    l.save(&p).unwrap();
    let k = Lips::load(&p).unwrap();
    let _ = std::fs::remove_file(p);
    assert_eq!((k.at(0.3), k.phones().len()), (l.at(0.3), l.phones().len()));
}
#[test]
fn silence_and_noise_do_not_crash() {
    assert!(lips(&[0.0; 100], 44_100.0, None).is_empty());
    let l = lips(&vec![0.0; 44_100], 44_100.0, Some(("Hallo", None)));
    assert!((l.len() - 1.0).abs() < 0.05);
}
