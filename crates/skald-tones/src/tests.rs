use super::*;
use crate::level::{loudness, peak_db, seam};
use rayon::prelude::*;
use skald_sound::look::facts;

fn make(name: &str, w: &Want) -> Clip {
    find(name).unwrap().make(w, 0).unwrap()
}
fn centre(c: &Clip) -> f32 {
    facts(&c.sides[0], 1).centre
}
/// Alle Fehler auf einmal, nicht nur der erste
fn all(check: impl Fn(&'static Kind) -> Vec<String> + Sync) {
    let bad: Vec<String> = ALL.par_iter().flat_map_iter(&check).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}
#[test]
fn every_sound_has_the_same_loudness_and_never_clips() {
    all(|k| {
        let c = k.make(&Want::default(), 0).unwrap();
        let (loud, top) = (loudness(&c.sides, c.looped), peak_db(&c.sides));
        println!("{:16} {:6.2} s {loud:6.1} LUFS {top:6.1} dB", k.name, c.secs());
        let mut bad = vec![];
        if c.sides.iter().flatten().any(|x| !x.is_finite()) || top > PEAK + 0.05 {
            bad.push(format!("{}: peak {top:.2} dB", k.name));
        }
        // Ganz Kurzes stößt vorher an die Grenze
        if (loud - LOUD).abs() > 1.5 && !(loud < LOUD && top > PEAK - 0.5) {
            bad.push(format!("{}: {loud:.1} LUFS, peak {top:.1} dB", k.name));
        }
        if c.sides.len() != 1 + k.wide as usize {
            bad.push(format!("{}: {} channels", k.name, c.sides.len()));
        }
        if c.looped && (c.secs() - k.secs).abs() > 0.001
            || !c.looped && !(k.secs * 0.1..k.secs * 3.5).contains(&c.secs())
        {
            bad.push(format!("{}: {:.2} s instead of {}", k.name, c.secs(), k.secs));
        }
        bad
    });
}
#[test]
fn loops_have_no_seam() {
    all(|k| {
        let room = if k.wide { 0.0 } else { 0.4 };
        let c = k.make(&Want { room, seed: 5, ..Want::default() }, 0).unwrap();
        let joint = |c: &Vec<f32>| seam(c);
        let worst = c.sides.iter().map(joint).fold(0.0, f32::max);
        if k.looped && worst > 0.9 { vec![format!("{}: jumps by {worst:.2} at the seam", k.name)] } else { vec![] }
    });
}
#[test]
fn one_shots_begin_and_end_in_silence() {
    all(|k| {
        let c = k.make(&Want::default(), 0).unwrap();
        let ends = |s: &Vec<f32>| s[0].abs().max(s[s.len() - 1].abs());
        let most = c.sides.iter().map(ends).fold(0.0, f32::max);
        if !k.looped && most > 0.12 { vec![format!("{}: starts or ends at {most:.2}", k.name)] } else { vec![] }
    });
}
#[test]
fn same_seed_same_file() {
    for n in ["step_gravel", "explosion", "bird", "crickets", "click", "wind"] {
        let (k, w) = (find(n).unwrap(), Want { seed: 7, ..Want::default() });
        let a = k.make(&w, 1).unwrap().wav();
        assert!(a == k.make(&w, 1).unwrap().wav(), "{n}: two files from one seed");
        assert!(a != k.make(&w, 2).unwrap().wav(), "{n}: two versions are the same");
        assert!(a != k.make(&Want { seed: 8, ..w }, 1).unwrap().wav(), "{n}: the seed changes nothing");
    }
}
#[test]
fn hard_is_brighter_and_large_is_deeper_and_longer() {
    for n in ["step_stone", "hit_wood", "swing", "rain", "explosion"] {
        let at = |hard| centre(&make(n, &Want { hard, ..Want::default() }));
        assert!(at(1.0) > at(0.0) * 1.15, "{n}: {} Hz soft, {} Hz hard", at(0.0), at(1.0));
    }
    for n in ["break_stone", "explosion", "roar"] {
        let at = |size| make(n, &Want { size, ..Want::default() });
        let (small, large) = (at(0.5), at(2.0));
        assert!(large.secs() > small.secs() * 1.1, "{n}: {} s small, {} s large", small.secs(), large.secs());
        assert!(centre(&large) < centre(&small) * 0.9, "{n}: {} Hz, {} Hz", centre(&small), centre(&large));
    }
}
#[test]
fn length_and_room_are_kept() {
    assert_eq!(make("rain", &Want { secs: Some(5.0), ..Want::default() }).secs(), 5.0);
    assert_eq!(make("brook", &Want { room: 0.8, ..Want::default() }).secs(), 12.0);
    let long = |room| make("clash", &Want { room, ..Want::default() }).secs();
    assert!(long(0.8) > long(0.0) + 0.3, "{} s dry, {} s in a cave", long(0.0), long(0.8));
    for w in [
        Want { hard: 1.5, ..Want::default() },
        Want { size: 9.0, ..Want::default() },
        Want { room: -1.0, ..Want::default() },
        Want { secs: Some(500.0), ..Want::default() },
    ] {
        assert!(find("rain").unwrap().make(&w, 0).is_err(), "{w:?} was accepted");
    }
}
#[test]
fn names_are_clear() {
    let songs = song::ALL.iter().map(|s| (s.name, s.about));
    let mut names: Vec<_> = ALL.iter().map(|k| (k.name, k.about)).chain(songs).collect();
    names.extend(SETS.iter().map(|s| (s.0, s.2)));
    for (n, about) in &names {
        assert!(n.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{n}");
        assert!(!about.is_empty() && !about.ends_with('.'), "{n}: {about}");
    }
    let n = names.len();
    names.sort_unstable();
    names.dedup_by_key(|x| x.0);
    assert_eq!(n, names.len(), "a name stands twice");
    assert!(SETS.iter().all(|s| set(s.0).unwrap().len() > 5));
}
#[test]
fn a_piece_keeps_time_and_does_not_clip() {
    song::ALL.par_iter().for_each(|s| {
        let p = s.make(&Want { secs: Some(6.0), ..Want::default() }).unwrap();
        assert_eq!(p.parts.iter().map(|p| p.name).collect::<Vec<_>>(), ["calm", "fight"], "{}", s.name);
        for part in &p.parts {
            let n = (part.bars as f32 * p.beats as f32 * 60.0 / p.bpm * HZ) as usize;
            let mut sum = vec![vec![0.0f32; n]; 2];
            for t in &part.tracks {
                let long = t.clip.sides[0].len();
                // Kürzer als der Teil hieße: am Ende Stille
                assert!(t.clip.sides.len() == 2 && long >= n && long < n + 6 * 48000, "{} {}: {long}", s.name, t.name);
                assert!(peak_db(&t.clip.sides) <= PEAK + 0.05, "{} {} clips", s.name, t.name);
                let g = skald_sound::gain(t.volume + p.volume);
                for (o, x) in sum.iter_mut().zip(&t.clip.sides) {
                    x.iter().enumerate().for_each(|(i, x)| o[i % n] += x * g);
                }
            }
            let (loud, top) = (loudness(&sum, true), peak_db(&sum));
            println!("{:10} {:6} {loud:6.1} LUFS {top:6.1} dB", s.name, part.name);
            assert!(top <= PEAK + 0.1 && loud > LOUD - 8.0, "{} {}: {loud:.1} LUFS, {top:.1} dB", s.name, part.name);
        }
        assert!(p.stings.iter().all(|t| (0.8..8.0).contains(&t.clip.secs())), "{}", s.name);
    });
}
#[test]
fn a_piece_depends_only_on_its_seed() {
    let make = |seed| song::find("village").unwrap().make(&Want { seed, secs: Some(6.0), ..Want::default() }).unwrap();
    let same = |a: &song::Piece, b: &song::Piece| {
        a.parts.iter().zip(&b.parts).all(|(a, b)| a.tracks.iter().zip(&b.tracks).all(|(a, b)| a.clip == b.clip))
    };
    assert!(same(&make(3), &make(3)) && !same(&make(3), &make(4)));
}
