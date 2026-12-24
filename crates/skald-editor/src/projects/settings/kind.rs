//! Was für ein Spiel das ist. Die Engine kennt keine Spielart, `skald new --kind` ist nur ein Anfang. Hier steht, was
//! aus den Dateien folgt, und welche Teile dazukommen können.
use super::{note, scenes};
use crate::{
    data::row,
    editor::Cx,
    theme::{self, icons},
};
use egui::{Label, RichText, Ui};

/// Wohin ein Klick auf einen Teil führt, den das Spiel hat
enum To {
    Panel(&'static str),
    /// Keys and options, `true`: die Optionen
    Player(bool),
    /// Der Bereich „Files“ mit der ersten Datei
    File,
}
struct Block {
    icon: &'static str,
    title: &'static str,
    /// Eine davon reicht. Ein `/` am Ende: ein Ordner
    files: &'static [&'static str],
    to: To,
    /// Seite der Anleitung für den, der ihn noch nicht hat
    page: &'static str,
}
const BLOCKS: [Block; 6] = [
    Block {
        icon: icons::USERS_THREE,
        title: "Several players",
        files: &["net.toml"],
        to: To::File,
        page: "networking#two-of-you-in-five-minutes",
    },
    Block {
        icon: icons::BOOK_OPEN_TEXT,
        title: "Story",
        files: &["quests/", "dialogue/", "facts.toml"],
        to: To::Panel("story"),
        page: "quests",
    },
    Block {
        icon: icons::FILM_STRIP,
        title: "Cutscenes",
        files: &["cutscenes/"],
        to: To::Panel("sequence"),
        page: "cutscenes",
    },
    Block {
        icon: icons::KEYBOARD,
        title: "Keys of its own",
        files: &["input.toml"],
        to: To::Player(false),
        page: "settings",
    },
    Block {
        icon: icons::SLIDERS_HORIZONTAL,
        title: "Options of its own",
        files: &["settings.toml"],
        to: To::Player(true),
        page: "settings",
    },
    Block {
        icon: icons::ROBOT,
        title: "Made-up players who try it",
        files: &["playtest.toml"],
        to: To::File,
        page: "playtest",
    },
];

/// Zuletzt gelesen
#[derive(Default)]
pub struct Made {
    flat: bool,
    has: [bool; BLOCKS.len()],
}
impl Made {
    pub fn look(cx: &Cx) -> Self {
        let p = &cx.ed.docs.p;
        let dir = p.game();
        let there = |f: &&str| if f.ends_with('/') { dir.join(f).is_dir() } else { p.has(f) };
        let first = format!("scenes/{}.toml", scenes::first(cx));
        let text = p.text(&first).or_else(|| std::fs::read_to_string(dir.join(&first)).ok());
        Self {
            flat: text.is_some_and(|t| flat(&t)),
            has: std::array::from_fn(|i| BLOCKS[i].files.iter().any(&there)),
        }
    }
    fn sentence(&self) -> String {
        let space = if self.flat { "A 2D game" } else { "A 3D game" };
        let many = if self.has[0] { "for several players over a network" } else { "for one computer" };
        format!("{space} {many}")
    }
    pub fn ui(&self, ui: &mut Ui, cx: &mut Cx) {
        ui.add(Label::new(RichText::new(self.sentence()).color(theme::TEXT)).wrap());
        let t = "The kind you chose was only a beginning, every part works in every game. What it has opens with a \
                 click, for the rest the manual says how to add it";
        note(ui, theme::WEAK, t);
        ui.add_space(3.0);
        for (b, has) in BLOCKS.iter().zip(self.has) {
            let r = row(ui, false, 10.0, b.icon, b.title, if has { icons::CHECK } else { "add" });
            if r.on_hover_text(b.files.join(", ")).clicked() {
                if has { open(cx, b) } else { cx.ed.explain(b.page) }
            }
        }
    }
}
fn open(cx: &mut Cx, b: &Block) {
    match b.to {
        To::Panel(id) => cx.ed.show.push(id.into()),
        To::Player(options) => {
            cx.ed.player.options = options;
            cx.ed.show.push("player".into());
        }
        To::File => {
            cx.ed.open_data(b.files[0]);
        }
    }
}
/// Eine Szene mit `[canvas]` ist flach
fn flat(scene: &str) -> bool {
    scene.lines().any(|l| l.trim_start().starts_with("[canvas]"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_canvas_makes_a_flat_game() {
        assert!(flat("# x\n[canvas] # 2D\nsize = 1\n"));
        assert!(!flat("# [canvas]\n[env]\n"));
        let m = Made { flat: true, has: [false; BLOCKS.len()] };
        assert_eq!(m.sentence(), "A 2D game for one computer");
    }
    /// Jeder Teil führt irgendwohin
    #[test]
    fn every_part_has_a_panel_and_a_page() {
        for b in &BLOCKS {
            if let To::Panel(id) = b.to {
                assert!(crate::panel::find(id).is_some(), "{id}");
            }
            let page = b.page.split('#').next().unwrap();
            let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/en/");
            assert!(std::path::Path::new(&format!("{file}{page}.md")).is_file(), "{page}");
        }
    }
}
