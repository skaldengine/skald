use skald_core::files::personal;
use skald_gpu::{Gpu, Menus};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

const TRIES: u32 = 20;
const GUESS: &str = "guess-";

struct Now {
    card: String,
    way: Menus,
    forced: bool,
}
static NOW: Mutex<Option<Now>> = Mutex::new(None);

#[derive(Clone, PartialEq, Debug)]
struct Note {
    way: Menus,
    tries: Option<u32>,
}
impl Note {
    fn is_guess(&self) -> bool {
        self.tries.is_some()
    }
}

pub fn choose(gpu: &Gpu) {
    let (card, forced) = (format!("{} ({})", gpu.limits.name, gpu.limits.driver), Menus::asked().is_some());
    let noted = if forced { None } else { next(&file(), &card) };
    if let Some(n) = noted.filter(|n| n.way > gpu.menus()) {
        log::info!("The menus of games are drawn in a simpler way on this card, see {}", file().display());
        gpu.draw_menus(n.way);
    }
    if let Ok(mut now) = NOW.lock() {
        *now = Some(Now { card, way: gpu.menus(), forced });
    }
}
fn next(file: &Path, card: &str) -> Option<Note> {
    let note = read(file, card)?;
    let Some(n) = note.tries else { return Some(note) };
    let left = n.checked_sub(1).map(|n| Note { way: note.way, tries: Some(n) });
    if left.is_none() {
        super::watch_next();
    }
    write(file, card, left.as_ref());
    left
}
pub fn lost(why: &str) -> Option<String> {
    let now = NOW.lock().ok()?.take().filter(|n| !n.forced)?;
    learn(&file(), &now.card, now.way, why)
}
fn learn(file: &Path, card: &str, way: Menus, why: &str) -> Option<String> {
    let named = why.split_once(" in step ").map(|s| s.1);
    if named.is_some_and(|s| !is_menu(s)) {
        if read(file, card).is_some_and(|n| n.is_guess()) {
            write(file, card, None);
        }
        return None;
    }
    if named.is_none() && way == Menus::Rich {
        return None;
    }
    let note = Note { way: way.simpler()?, tries: named.is_none().then_some(TRIES) };
    let said = if note.is_guess() { "has most likely found" } else { "has found" };
    write(file, card, Some(&note)).then(|| {
        format!(
            "Skald {said} the cause and draws the menus of games in a simpler way on this card from now on: \
             pressing Play or starting the game again is enough."
        )
    })
}
fn names(steps: &str) -> impl Iterator<Item = &str> {
    let steps = steps.split(". Beside").next().unwrap_or_default().split_once(": ").map_or("", |s| s.1);
    steps.rsplit(", ").filter_map(|s| s.split(" (").next())
}
pub(super) fn culprit(steps: &str) -> Option<&str> {
    names(steps).find(|n| !["draw", ""].contains(n))
}
fn is_menu(steps: &str) -> bool {
    let mut names = names(steps);
    match names.next() {
        Some("draw" | Menus::PAINTED) => names.next() == Some(Menus::STEP),
        last => last == Some(Menus::STEP),
    }
}
fn file() -> PathBuf {
    personal::notes().join("menus.txt")
}
fn lines(file: &Path) -> Vec<(String, Note)> {
    let one = |l: &str| {
        let mut parts = l.splitn(3, ' ');
        let way = Menus::from_number(parts.next()?.parse().ok()?)?;
        let tries = match parts.next()? {
            "known" => None,
            word => Some(word.strip_prefix(GUESS).and_then(|n| n.parse().ok()).unwrap_or(TRIES).min(TRIES)),
        };
        Some((parts.next()?.to_string(), Note { way, tries }))
    };
    fs::read_to_string(file).unwrap_or_default().lines().filter_map(one).collect()
}
fn read(file: &Path, card: &str) -> Option<Note> {
    lines(file).into_iter().find(|l| l.0 == card).map(|l| l.1)
}
fn write(file: &Path, card: &str, note: Option<&Note>) -> bool {
    let mut all = lines(file);
    all.retain(|l| l.0 != card);
    all.extend(note.map(|n| (card.to_string(), n.clone())));
    let word = |n: &Note| n.tries.map_or("known".into(), |n| format!("{GUESS}{n}"));
    let line = |(card, n): &(String, Note)| format!("{} {} {card}\n", n.way as u8, word(n));
    let made = file.parent().is_none_or(|d| fs::create_dir_all(d).is_ok());
    made && fs::write(file, all.iter().map(line).collect::<String>()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    const CARD: &str = "Intel(R) UHD Graphics (101.7095)";
    const UI: &str = "The graphics card stopped working in step 5 of 9: finish (2), ui (3), menu (4), draw (5)";
    const SKY: &str = "The graphics card stopped working in step 5 of 9: sky (4), draw (5)";
    const UNKNOWN: &str = "The graphics card stopped working. Start it once more";

    fn at(name: &str) -> PathBuf {
        let f = std::env::temp_dir().join(format!("skald_ways_{name}_{}", std::process::id())).join("menus.txt");
        fs::remove_file(&f).ok();
        f
    }
    #[test]
    fn each_way_is_tried_once_and_the_last_one_stays() {
        let f = at("each");
        let mut way = Menus::Plain;
        for next in [Menus::Bare, Menus::Painted] {
            assert!(learn(&f, CARD, way, UI).is_some());
            way = read(&f, CARD).unwrap().way;
            assert_eq!(way, next);
        }
        assert_eq!(learn(&f, CARD, way, UI), None);
        assert_eq!(read(&f, CARD).unwrap().way, Menus::Painted);
        assert_eq!(read(&f, "Intel(R) UHD Graphics (101.8000)"), None, "a new driver begins again");
        fs::remove_dir_all(f.parent().unwrap()).ok();
    }
    #[test]
    fn a_guess_is_taken_back_when_another_step_is_named() {
        let f = at("guess");
        assert_eq!([learn(&f, CARD, Menus::Rich, UNKNOWN), learn(&f, CARD, Menus::Plain, SKY)], [None, None]);
        assert!(learn(&f, CARD, Menus::Plain, UNKNOWN).unwrap().contains("most likely"));
        assert!(read(&f, CARD).unwrap().is_guess());
        assert_eq!(learn(&f, CARD, Menus::Bare, SKY), None);
        assert_eq!(read(&f, CARD), None);
        assert!(learn(&f, CARD, Menus::Rich, UI).is_some());
        learn(&f, CARD, Menus::Plain, SKY);
        assert_eq!(read(&f, CARD), Some(Note { way: Menus::Plain, tries: None }));
        fs::remove_dir_all(f.parent().unwrap()).ok();
    }
    #[test]
    fn a_guess_ends_after_a_while_and_what_is_known_stays() {
        let f = at("while");
        assert!(learn(&f, CARD, Menus::Plain, UNKNOWN).is_some());
        for left in (0..TRIES).rev() {
            assert_eq!(next(&f, CARD), Some(Note { way: Menus::Bare, tries: Some(left) }));
        }
        assert_eq!([next(&f, CARD), read(&f, CARD)], [None, None]);
        assert!(learn(&f, CARD, Menus::Plain, UI).is_some());
        (0..TRIES * 2).for_each(|_| assert_eq!(next(&f, CARD), Some(Note { way: Menus::Bare, tries: None })));
        fs::remove_dir_all(f.parent().unwrap()).ok();
    }
    #[test]
    fn only_the_step_that_draws_a_menu_is_blamed() {
        let guilty = |s: &str| is_menu(&format!("9 of 20: {s}"));
        assert!(guilty("ui (7), menu (8), draw (9)") && guilty("draw (7), menu (8), lay_over (9)"));
        assert!(guilty("ui (8), menu (9). Beside it ran: light (3)"));
        for other in
            ["ui (8), draw (9)", "menu (6), draw (7), interface (8), draw (9)", "menu (7), draw (8), window (9)"]
        {
            assert!(!guilty(other), "{other}");
        }
        assert!(!guilty("sky (9). Beside it ran: ui (2), menu (3)"));
    }
}
