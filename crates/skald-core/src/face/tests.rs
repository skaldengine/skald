//! Prüft das Verhalten über Zeit: Ausdrücke blenden, Augen treffen ihr Ziel, Lider schlagen, Lippen folgen dem Klang.
use super::*;
use skald_asset::speech::{Lang, Voice, lips, speak};

const DT: f32 = 1.0 / 60.0;

fn face(own: &str) -> Face {
    let kind = FaceKind::new(FaceDesc::parse(own).unwrap(), Controls::new(["jawOpen", "browDown_L"].into_iter()));
    let mut f = Face::new(Arc::new(kind.unwrap()), |_| None);
    f.seed(7);
    f
}
fn see(target: Option<Vec3>) -> See {
    let eyes = [Vec3::new(-0.032, 1.6, -0.08), Vec3::new(0.032, 1.6, -0.08)];
    See { dt: DT, head: (Quat::IDENTITY, Vec3::new(0.0, 1.5, 0.0)), eyes, body: Quat::IDENTITY, target }
}
fn run(f: &mut Face, secs: f32, target: Option<Vec3>, mut each: impl FnMut(&Face)) {
    for _ in 0..(secs / DT) as usize {
        f.step(&see(target));
        each(f);
    }
}
/// Ohne Zutun regt sich nichts
const STILL: &str = "[life]\nblink = 0.0\nsaccades = 0.0\nmicro = 0.0\nbreath = 0.0";

#[test]
fn expressions_fade_mix_and_end() {
    let mut f = face(STILL);
    f.express("angry", 0.5, 0.4).unwrap();
    run(&mut f, 0.1, None, |_| {});
    let early = f.get("AU4").unwrap();
    run(&mut f, 1.0, None, |_| {});
    let full = f.get("AU4").unwrap();
    assert!(early < full * 0.7 && (full - 0.475).abs() < 0.02, "{early} {full}");
    // Nur die linke Braue hat ein Formziel, der Kiefer bleibt zu
    assert!(f.morphs[1] > 0.4 && f.morphs[0].abs() < 0.05, "{:?}", f.morphs);
    assert!(f.folds[8] > 0.4 && f.skin.flush > 0.1);
    f.express("sad", 0.5, 0.4).unwrap();
    run(&mut f, 1.0, None, |_| {});
    assert!(f.get("AU1").unwrap() > 0.3 && f.get("AU4").unwrap() > full);
    f.relax(0.3);
    run(&mut f, 1.0, None, |_| {});
    assert!(f.get("AU4").unwrap() < 0.01 && f.moods.is_empty());
    // Ein Skript, das durch 0 teilt, beendet nicht das Spiel
    assert!(f.express("angry", f32::NAN, 0.4).is_err());
    run(&mut f, 0.1, None, |_| {});
    let e = f.express("furious", 1.0, 0.1).unwrap_err().to_string();
    assert!(e.contains("Available") && e.contains("angry"), "{e}");
}

#[test]
fn an_expression_steps_back_while_the_figure_speaks() {
    let own = format!("{STILL}\n[expressions.grin]\nshape = {{ browDown = 1 }}\ntalk = 0.25");
    let (mut f, secs) = (face(&own), 2.0);
    f.express("grin", 1.0, 0.1).unwrap();
    run(&mut f, 1.0, None, |_| {});
    let alone = f.get("browDown").unwrap();
    let (x, _) = speak("Halt den Mund.", Lang::De, &Voice::default());
    f.talk = Some(Talk::new("a", Arc::new(lips(&x, 32_000.0, None)), 1.0));
    let mut least = f32::MAX;
    run(&mut f, secs, None, |f| least = least.min(f.get("browDown").unwrap()));
    assert!(alone > 0.95 && (least - 0.25).abs() < 0.05, "{alone} {least}");
}

#[test]
fn eyes_aim_at_the_target_and_converge() {
    let mut f = face(STILL);
    let far = |f: &Face, to: Vec3| {
        let s = see(None);
        [0, 1].map(|k| (f.eyes[k] * crate::anim::FWD).angle_between(to - s.eyes[k]).to_degrees())
    };
    for to in [Vec3::new(0.8, 1.8, -2.0), Vec3::new(-0.1, 1.5, -0.4)] {
        run(&mut f, 1.0, Some(to), |_| {});
        let off = far(&f, to);
        assert!(off.iter().all(|a| *a < 2.0), "{off:?} degrees beside {to}");
    }
    // Nah vor dem Gesicht schielen beide nach innen
    let turn = |q: Quat| (q * crate::anim::FWD).x;
    run(&mut f, 1.0, Some(Vec3::new(0.0, 1.6, -0.35)), |_| {});
    assert!(turn(f.eyes[0]) > 0.05 && turn(f.eyes[1]) < -0.05);
    // Hinter dem Rücken: nur bis zur Grenze
    run(&mut f, 1.0, Some(Vec3::new(3.0, 1.6, 2.0)), |_| {});
    assert!(turn(f.eyes[0]) < 40f32.to_radians().sin() && turn(f.eyes[0]) > 0.4);
}

#[test]
fn a_face_never_rests_but_repeats_itself() {
    let mut runs = [0, 1].map(|_| {
        let mut f = face("");
        let (mut blinks, mut shut, mut looks, mut all) = (0, false, vec![], vec![]);
        run(&mut f, 60.0, None, |f| {
            let v = f.get("eyeBlink").unwrap();
            blinks += (v > 0.6 && !shut) as usize;
            shut = v > 0.6 || shut && v > 0.2;
            looks.push((f.eyes[0] * crate::anim::FWD).x);
            all.extend(f.morphs.iter().map(|v| v.to_bits()));
        });
        let wide = looks.iter().copied().fold(f32::MIN, f32::max) - looks.iter().copied().fold(f32::MAX, f32::min);
        (blinks, wide, all)
    });
    let (blinks, wide, _) = &runs[0];
    assert!((8..=35).contains(blinks), "{blinks} blinks in a minute");
    assert!(*wide > 0.2, "the eyes stay within {wide}");
    // Gleiche Quelle, gleiches Ergebnis: Aufnahmen bleiben gültig
    assert!(runs[0].2 == runs[1].2);
    runs[0].2.clear();
}

#[test]
fn speech_opens_the_jaw_and_ends() {
    let text = "Der alte Mann sah lange auf das Wasser.";
    let (x, _) = speak(text, Lang::De, &Voice::default());
    let l = lips(&x, 32_000.0, Some((text, None)));
    let secs = l.len();
    let mut f = face(STILL);
    f.talk = Some(Talk::new("a", Arc::new(l), 1.0));
    let (mut open, mut brow) = (vec![], 0.0f32);
    run(&mut f, secs, None, |f| {
        open.push(f.get("jawOpen").unwrap());
        brow = brow.max(f.get("browInnerUp").unwrap());
    });
    let swings = open.windows(2).filter(|w| (w[0] < 0.25) != (w[1] < 0.25)).count();
    let top = open.iter().copied().fold(0.0, f32::max);
    assert!(swings >= 6 && top > 0.35 && top < 0.9, "{swings} swings up to {top}");
    assert!(brow > 0.08, "no stressed syllable moves the brows: {brow}");
    run(&mut f, 1.0, None, |_| {});
    assert!(f.talk.is_none() && f.get("jawOpen").unwrap() < 0.02);
}
