use skald_core::files::personal;
use skald_gpu::{Gpu, Menus};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

struct Now {
    card: String,
    way: Menus,
    forced: bool,
}
static NOW: Mutex<Option<Now>> = Mutex::new(None);

#[derive(Clone, PartialEq, Debug)]
struct Note {
    way: Menus,
    guess: bool,
}

pub fn choose(gpu: &Gpu) {
    let (card, forced) = (format!("{} ({})", gpu.limits.name, gpu.limits.driver), Menus::asked().is_some());
    if let Some(n) = read(&file(), &card).filter(|n| !forced && n.way > gpu.menus()) {
        log::info!("The menus of games are drawn in a simpler way on this card, see {}", file().display());
        gpu.draw_menus(n.way);
    }
    if let Ok(mut now) = NOW.lock() {
        *now = Some(Now { card, way: gpu.menus(), forced });
    }
}
pub fn lost(why: &str) -> Option<String> {
    let now = NOW.lock().ok()?.take().filter(|n| !n.forced)?;
    learn(&file(), &now.card, now.way, why)
}
fn learn(file: &Path, card: &str, way: Menus, why: &str) -> Option<String> {
    let named = why.split_once(" in step ").map(|s| s.1);
    if named.is_some_and(|s| !s.contains("ui (")) {
        if read(file, card).is_some_and(|n| n.guess) {
            write(file, card, None);
        }
        return None;
    }
    if named.is_none() && way == Menus::Rich {
        return None;
    }
    let note = Note { way: way.simpler()?, guess: named.is_none() };
    let said = if note.guess { "has most likely found" } else { "has found" };
    write(file, card, Some(&note)).then(|| {
        format!(
            "Skald {said} the cause and draws the menus of games in a simpler way on this card from now on: \
             pressing Play or starting the game again is enough."
        )
    })
}
fn file() -> PathBuf {
    personal::notes().join("menus.txt")
}
fn lines(file: &Path) -> Vec<(String, Note)> {
    let one = |l: &str| {
        let mut parts = l.splitn(3, ' ');
        let way = Menus::from_number(parts.next()?.parse().ok()?)?;
        let guess = parts.next()? == "guess";
        Some((parts.next()?.to_string(), Note { way, guess }))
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
    let line =
        |(card, n): &(String, Note)| format!("{} {} {card}\n", n.way as u8, if n.guess { "guess" } else { "known" });
    let made = file.parent().is_none_or(|d| fs::create_dir_all(d).is_ok());
    made && fs::write(file, all.iter().map(line).collect::<String>()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    const CARD: &str = "Intel(R) UHD Graphics (101.7095)";
    const UI: &str = "The graphics card stopped working in step 5 of 9: up (2), finish (3), ui (4), draw (5)";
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
        assert!(read(&f, CARD).unwrap().guess);
        assert_eq!(learn(&f, CARD, Menus::Bare, SKY), None);
        assert_eq!(read(&f, CARD), None);
        assert!(learn(&f, CARD, Menus::Rich, UI).is_some());
        learn(&f, CARD, Menus::Plain, SKY);
        assert_eq!(read(&f, CARD), Some(Note { way: Menus::Plain, guess: false }));
        fs::remove_dir_all(f.parent().unwrap()).ok();
    }
}
