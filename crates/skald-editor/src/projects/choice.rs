use super::{
    cards::{self, Tile},
    examples::{Example, Examples},
    settings::{head, note},
};
use crate::{
    pictures::Pictures,
    theme::{self, icons},
};
use egui::{Ui, vec2};
use skald_start::{DEFAULT, KINDS};

const GAP: f32 = 10.0;
const EDGE: u32 = 512;

#[derive(Clone, PartialEq, Debug)]
pub enum Choice {
    Kind(usize),
    Example(Example),
}
impl Default for Choice {
    fn default() -> Self {
        Self::Kind(KINDS.iter().position(|k| k.name == DEFAULT).unwrap_or(0))
    }
}

struct Grid {
    across: usize,
    wide: f32,
}
impl Grid {
    fn new(ui: &mut Ui) -> Self {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        let w = ui.available_width() - 8.0;
        let across = ((w / 214.0) as usize).clamp(2, 6);
        Self { across, wide: (w - GAP * (across - 1) as f32) / across as f32 }
    }
    fn show<T>(&self, ui: &mut Ui, all: &[T], mut one: impl FnMut(&mut Ui, f32, usize, &T)) {
        for (row, some) in all.chunks(self.across).enumerate() {
            ui.horizontal(|ui| {
                some.iter().enumerate().for_each(|(i, t)| one(ui, self.wide, row * self.across + i, t));
            });
        }
    }
}

pub fn ui(ui: &mut Ui, choice: &mut Choice, examples: &mut Examples, pictures: &mut Pictures) {
    let grid = Grid::new(ui);
    grid.show(ui, &KINDS, |ui, wide, i, k| {
        let on = *choice == Choice::Kind(i);
        let t = Tile { title: &k.title, about: &k.about, icon: icon(k.name), on };
        if cards::tile(ui, wide, &t, |ui| cards::kind_picture(ui.ctx(), k)).clicked() {
            *choice = Choice::Kind(i);
        }
    });
    let seen = examples.seen(ui.ctx());
    if seen.all.is_empty() && !seen.busy && seen.wrong.is_none() {
        return;
    }
    head(ui, "Examples");
    note(ui, theme::weak(), "Whole games to look at and to change. They are loaded once from the internet.");
    if let Some(why) = &seen.wrong {
        note(ui, theme::warn(), &format!("They cannot be shown now: {why}"));
        if ui.button("Try again").clicked() {
            examples.again();
        }
        return;
    }
    if seen.all.is_empty() {
        note(ui, theme::weak(), "Loading the list …");
        return;
    }
    grid.show(ui, &seen.all, |ui, wide, _, e| {
        let on = matches!(&*choice, Choice::Example(chosen) if chosen.name == e.name);
        let about = e.why_not.as_ref().map_or_else(|| e.about.clone(), |why| format!("Not for this Skald: {why}"));
        let t = Tile { title: &e.title, about: &about, icon: icon(&e.name), on };
        let tile = cards::tile(ui, wide, &t, |ui| pictures.get(ui.ctx(), e.picture.as_ref()?, EDGE));
        if tile.clicked() && e.why_not.is_none() {
            *choice = Choice::Example(e.clone());
        }
    });
}

fn icon(kind: &str) -> &'static str {
    match kind {
        "cards" => icons::CARDS,
        "arena" | "firstperson" => icons::CROSSHAIR,
        "factory" => icons::FACTORY,
        "football" => icons::SOCCER_BALL,
        "metroidvania" => icons::MAP_TRIFOLD,
        "empty2d" | "platformer" | "platformer2d" => icons::STAIRS,
        "puzzle" => icons::PUZZLE_PIECE,
        "racing" => icons::FLAG_CHECKERED,
        "rhythm" => icons::MUSIC_NOTES,
        "rpg2d" => icons::SWORD,
        "story" => icons::CHAT_CIRCLE_TEXT,
        "strategy" => icons::STRATEGY,
        "survival" => icons::CAMPFIRE,
        "tactics" => icons::CHECKERBOARD,
        "thirdperson" => icons::PERSON_SIMPLE_RUN,
        "topdown" | "topdown2d" => icons::GHOST,
        "town" => icons::BUILDINGS,
        "wildlife" => icons::RABBIT,
        _ => icons::CUBE,
    }
}
