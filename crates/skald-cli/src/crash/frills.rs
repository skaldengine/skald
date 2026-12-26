use skald_core::files::personal;
use skald_gpu::Gpu;
use skald_render::Frill;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

const TRIES: u32 = 20;
const KNOWN: &str = "known";
static LOW: AtomicBool = AtomicBool::new(false);
static NOW: Mutex<Now> = Mutex::new(Now { card: None, out: vec![] });

struct Now {
    card: Option<String>,
    out: Vec<Frill>,
}
#[derive(Clone, PartialEq, Debug)]
struct Note {
    frill: Frill,
    left: Option<u32>,
    card: String,
}

pub fn choose(gpu: &Gpu, window: bool) {
    let Ok(mut now) = NOW.lock() else { return };
    if let Ok(asked) = std::env::var("SKALD_LEAVE_OUT") {
        *now = Now { card: None, out: words(&asked) };
        return;
    }
    if !window {
        return;
    }
    let card = format!("{} ({})", gpu.limits.name, gpu.limits.driver);
    let out = next(&file(), &card);
    for f in &out {
        log::info!("Skald {} on this card, see {}", f.said().trim_end_matches(','), file().display());
    }
    *now = Now { card: Some(card), out };
}
pub fn left_out() -> Vec<Frill> {
    NOW.lock().map(|n| n.out.clone()).unwrap_or_default()
}
pub fn drawn_with(preset: &str) {
    LOW.store(preset == "low", Relaxed);
}
pub fn lost(why: &str) -> Option<String> {
    let now = NOW.lock().ok()?;
    learn(&file(), now.card.as_ref()?, (&now.out, LOW.load(Relaxed)), why)
}

fn words(text: &str) -> Vec<Frill> {
    text.split(',').filter_map(|w| Frill::from_word(w.trim())).collect()
}
fn next(file: &Path, card: &str) -> Vec<Frill> {
    let mut all = notes(file);
    let mut out = vec![];
    for n in all.iter_mut().filter(|n| n.card == card && n.left != Some(0)) {
        out.push(n.frill);
        n.left = n.left.map(|l| l - 1);
        if n.left == Some(0) {
            super::watch_next();
        }
    }
    if !out.is_empty() {
        write(file, &all);
    }
    out
}
fn learn(file: &Path, card: &str, (out, low): (&[Frill], bool), why: &str) -> Option<String> {
    let mut frill = Frill::of_step(super::ways::culprit(why.split_once(" in step ")?.1)?)?;
    if out.contains(&frill) {
        frill = Frill::Quality;
    }
    if frill == Frill::Quality && (low || out.contains(&frill)) {
        return None;
    }
    let mut all = notes(file);
    let again = all.iter().any(|n| n.card == card && n.frill == frill);
    all.retain(|n| n.card != card || n.frill != frill);
    all.push(Note { frill, left: (!again).then_some(TRIES), card: card.into() });
    let how = if again { "from now on" } else { "for now" };
    write(file, &all).then(|| {
        let said = frill.said();
        format!("Skald {said} on this card {how}: pressing Play or starting the game again is enough.")
    })
}
fn file() -> PathBuf {
    personal::notes().join("left-out.txt")
}
fn notes(file: &Path) -> Vec<Note> {
    let one = |l: &str| {
        let mut parts = l.splitn(3, ' ');
        let frill = Frill::from_word(parts.next()?)?;
        let left = Some(parts.next()?).filter(|w| *w != KNOWN).map(|w| w.parse().unwrap_or(0).min(TRIES));
        Some(Note { frill, left, card: parts.next()?.into() })
    };
    fs::read_to_string(file).unwrap_or_default().lines().filter_map(one).collect()
}
fn write(file: &Path, all: &[Note]) -> bool {
    let left = |n: &Note| n.left.map_or(KNOWN.into(), |l| l.to_string());
    let line = |n: &Note| format!("{} {} {}\n", n.frill.word(), left(n), n.card);
    let made = file.parent().is_none_or(|d| fs::create_dir_all(d).is_ok());
    made && fs::write(file, all.iter().map(line).collect::<String>()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    const CARD: &str = "Intel(R) UHD Graphics (101.7095)";

    fn at(name: &str) -> PathBuf {
        let f = std::env::temp_dir().join(format!("skald_frills_{name}_{}", std::process::id())).join("left-out.txt");
        fs::remove_file(&f).ok();
        f
    }
    fn lost_in(steps: &str) -> String {
        format!("The graphics card stopped working in step 5 of 9: {steps}")
    }
    #[test]
    fn what_lost_the_card_is_left_out_and_then_the_quality_goes_down() {
        let f = at("steps");
        let clouds = lost_in("fog (3), clouds (4), dome_part (5)");
        assert!(learn(&f, CARD, (&[], false), &clouds).unwrap().contains("clouds on this card for now"));
        let mut out = next(&f, CARD);
        assert_eq!(out, [Frill::Clouds]);
        assert!(learn(&f, CARD, (&out, false), &clouds).unwrap().contains("quality low"));
        out = next(&f, CARD);
        assert_eq!(out, [Frill::Clouds, Frill::Quality]);
        assert_eq!(learn(&f, CARD, (&out, true), &clouds), None);
        assert_eq!(learn(&f, CARD, (&out, true), &lost_in("materials (4), shade_plain (5)")), None);
        assert!(learn(&f, CARD, (&out, true), &lost_in("water (3), draw (4), draw (5)")).is_some());
        assert!(next(&f, "Intel(R) UHD Graphics (101.8000)").is_empty(), "a new driver begins again");
        fs::remove_dir_all(f.parent().unwrap()).ok();
    }
    #[test]
    fn it_comes_back_after_a_while_and_a_second_loss_is_final() {
        let f = at("back");
        let glow = lost_in("glow (3), draw (4), cascade (5)");
        assert!(learn(&f, CARD, (&[], false), &glow).is_some());
        assert!((0..TRIES).all(|_| next(&f, CARD) == [Frill::Glow]));
        assert!((0..2).all(|_| next(&f, CARD).is_empty()));
        assert!(learn(&f, CARD, (&[], false), &glow).unwrap().contains("from now on"));
        assert!((0..TRIES * 2).all(|_| next(&f, CARD) == [Frill::Glow]));
        fs::remove_dir_all(f.parent().unwrap()).ok();
    }
    #[test]
    fn menus_the_editor_and_an_unknown_step_change_nothing_here() {
        let f = at("others");
        let steps = ["ui (3), menu (4), draw (5)", "editor (4), pick (5)", "sky (4), upload (5)"];
        let mut all = steps.map(lost_in).to_vec();
        all.push("The graphics card stopped working. Start it once more".into());
        assert!(all.iter().all(|why| learn(&f, CARD, (&[], false), why).is_none()));
        assert!(!f.exists());
        assert_eq!(words("clouds, water,nothing"), [Frill::Clouds, Frill::Water]);
    }
}
