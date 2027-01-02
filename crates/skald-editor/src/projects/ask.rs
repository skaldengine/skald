use super::settings::{head, note};
use crate::{
    packages::{One, card},
    start::main_button,
    theme::{self, icons},
};
use egui::{ScrollArea, Ui};
use std::path::PathBuf;

const WHY: &str = "The project is there and needs them to start. Nothing is loaded yet. \
                   Take only what comes from somebody you trust.";

pub struct Ask {
    pub dir: PathBuf,
    pub name: String,
    pub all: Vec<One>,
}
impl Ask {
    pub fn ui(&self, ui: &mut Ui) -> Option<bool> {
        head(ui, "Load these packages?");
        note(ui, theme::weak(), WHY);
        let high = (ui.available_height() - 52.0).max(120.0);
        ScrollArea::vertical().max_height(high).show(ui, |ui| self.all.iter().for_each(|one| card(ui, one)));
        ui.add_space(8.0);
        let row = ui.horizontal(|ui| {
            let yes = main_button(ui, icons::CHECK, "Yes, load them", true).clicked();
            let no = main_button(ui, icons::X, "Not now", false).clicked();
            (yes || no).then_some(yes)
        });
        row.inner
    }
    pub fn refused(&self) -> String {
        let names: Vec<&str> = self.all.iter().map(|one| one.name.as_str()).collect();
        format!("The project is there, but it cannot start yet. It needs {}, and nothing was loaded", names.join(", "))
    }
}
