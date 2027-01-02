mod order;
pub mod repair;
mod rows;
mod work;

pub use rows::card;
pub use work::{One, Packages, answer, step};

use crate::{
    build::lines,
    buttons::Button,
    editor::Cx,
    manual::{page::Page, parse::parse},
    panel::{Home, Panel, PanelInfo},
    projects::settings::{head, note},
    start::main_button,
    theme::{self, icons, widgets},
};
use egui::{Label, OpenUrl, RichText, ScrollArea, Ui};
use order::{Order, is_address};
use std::{mem::take, time::Duration};
use work::{Ended, Told};

pub const PANELS: &[&PanelInfo] = &[&PANEL];
pub const BUTTONS: &[Button] = &[];

const PANEL: PanelInfo = PanelInfo {
    id: "packages",
    title: "Packages",
    icon: icons::PUZZLE_PIECE,
    help: "Take finished parts, models and scenes from others into the game, and make packages of your own",
    home: Home::Hidden,
    actions: &[],
    make: || Box::new(Window),
};

struct Window;
impl Panel for Window {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut all = take(&mut cx.ed.projects.packages);
        all.shown = true;
        if all.page.is_some() {
            all.read(ui);
        } else {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| all.ui(ui, cx));
        }
        cx.ed.projects.packages = all;
    }
}

impl Packages {
    fn read(&mut self, ui: &mut Ui) {
        if ui.button(format!("{}  Back to the packages", icons::ARROW_LEFT)).clicked() {
            self.page = None;
        }
        let link = self.page.as_mut().and_then(|page| page.ui(ui));
        if let Some(link) = link.filter(|l| l.starts_with("https://") || l.starts_with("http://")) {
            ui.ctx().open_url(OpenUrl::new_tab(link));
        }
    }
    fn turn_to(&mut self, file: &str) {
        match std::fs::read_to_string(file) {
            Ok(text) => self.page = Some(Page::new(parse(&text))),
            Err(e) => log::error!("{file}: {e}"),
        }
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        self.status(ui, cx);
        match self.seen.take() {
            None => {
                head(ui, "In this game");
                waits(ui, "Looking at the packages …");
            }
            Some(Err(e)) => {
                head(ui, "In this game");
                ui.add(Label::new(RichText::new(&e).color(theme::bad())).wrap());
                if ui.button("Look again").clicked() {
                    self.again();
                }
                self.seen = Some(Err(e));
            }
            Some(Ok(seen)) => {
                self.used(ui, cx, &seen);
                self.beside(ui, cx, &seen);
                self.seen = Some(Ok(seen));
            }
        }
        self.search(ui, cx);
        self.elsewhere(ui, cx);
        self.begin(ui);
    }
    fn status(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some((order, _)) = &self.now {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
            ui.add_space(6.0);
            waits(ui, &format!("{} …", order.doing()));
            if ui.button("Stop").clicked() {
                self.now = None;
                self.again();
            }
        }
        if let Some((order, cards)) = self.ask.take() {
            self.question(ui, order, cards);
        }
        if let Some(last) = self.last.take() {
            self.ended(ui, cx, last);
        }
    }
    fn question(&mut self, ui: &mut Ui, order: Order, cards: Vec<One>) {
        let title = match order.what {
            "add" => "Take this into the game?",
            "update" => "Take these new versions?",
            _ => "Load these packages?",
        };
        head(ui, title);
        note(ui, theme::weak(), "Nothing has changed yet. Take only what comes from somebody you trust.");
        for card in &cards {
            rows::card(ui, card);
        }
        ui.add_space(6.0);
        let (mut yes, mut no) = (false, false);
        ui.horizontal(|ui| {
            yes = main_button(ui, icons::CHECK, "Yes, take it", true).clicked();
            no = main_button(ui, icons::X, "No", false).clicked();
        });
        if yes {
            self.wish(order.with("--yes"));
        } else if !no {
            self.ask = Some((order, cards));
        }
    }
    fn ended(&mut self, ui: &mut Ui, cx: &mut Cx, last: Ended) {
        let (icon, ink) =
            if last.good { (icons::CHECK_CIRCLE, theme::good()) } else { (icons::X_CIRCLE, theme::bad()) };
        ui.add_space(6.0);
        ui.add(Label::new(RichText::new(format!("{icon}  {}", last.text)).color(ink)).wrap());
        lines(ui, cx, &last.lines);
        if !last.read.is_empty() && ui.link("How to use it").clicked() {
            self.turn_to(&last.read);
        }
        let mut anyway = false;
        if last.still.is_some() {
            anyway = ui.button("Remove it anyway").clicked();
        }
        match &last.still {
            Some(order) if anyway => self.wish(order.clone()),
            _ => self.last = Some(last),
        }
    }
    fn used(&mut self, ui: &mut Ui, cx: &mut Cx, seen: &Told) {
        head(ui, "In this game");
        if self.is_behind() {
            waits(ui, "Looking at the packages …");
        } else if seen.packages.is_empty() {
            note(
                ui,
                theme::weak(),
                "The game uses no packages yet. A package brings parts, models, materials or scenes.",
            );
            if ui.link("What a package is").clicked() {
                cx.ed.explain("packages");
            }
        }
        match seen.packages.len() {
            0 => {}
            1 => note(ui, theme::weak(), "1 package"),
            n => note(ui, theme::weak(), &format!("{n} packages")),
        }
        for one in &seen.packages {
            self.row(ui, one, "game", |all, ui| all.of_game(ui, cx, one));
        }
        if seen.packages.iter().any(|p| p.folder.is_empty()) {
            note(ui, theme::warn(), "Some packages are not on this computer yet.");
            if self.button(ui, "Load what is missing") {
                self.wish(Order::all("fetch"));
            }
        }
        if seen.packages.iter().filter(|p| rows::is_free(p)).count() > 1 && self.button(ui, "Take all new versions") {
            self.wish(Order::all("update"));
        }
        for w in &seen.warnings {
            note(ui, theme::warn(), w);
        }
    }
    fn beside(&mut self, ui: &mut Ui, cx: &mut Cx, seen: &Told) {
        let free = |f: &&One| !seen.packages.iter().any(|p| p.name == f.name);
        let folders: Vec<&One> = seen.folders.iter().filter(free).collect();
        if folders.is_empty() {
            return;
        }
        head(ui, "In your folders");
        for one in folders {
            self.row(ui, one, "folder", |all, ui| {
                all.folder(ui, cx, one);
                ui.horizontal(|ui| {
                    if all.button(ui, "Take it into the game") {
                        all.wish(Order::new("add", &one.folder));
                    }
                    if all.button(ui, "Check it") {
                        all.wish(Order::new("check", &one.name));
                    }
                });
            });
        }
    }
    fn search(&mut self, ui: &mut Ui, cx: &mut Cx) {
        head(ui, "Find a package");
        let enter = widgets::line(ui, "What do you need?", &mut self.words, "street lamp");
        ui.add_space(2.0);
        let look = self.button(ui, &format!("{}  Search", icons::MAGNIFYING_GLASS));
        if look || enter && !self.is_busy() {
            self.wish(Order::search(&self.words));
        }
        let Some(found) = self.found.take() else { return };
        if found.found.is_empty() {
            note(ui, theme::weak(), "Nothing was found");
        }
        for one in &found.found {
            self.row(ui, one, "found", |all, ui| all.hit(ui, one));
        }
        if let Some((left_out, _)) = found.left_out.split_once(", --") {
            note(ui, theme::weak(), left_out);
        }
        for w in &found.warnings {
            note(ui, theme::warn(), w);
        }
        if found.found.is_empty() && ui.link("How to make one yourself").clicked() {
            cx.ed.explain("packages#your-first-package");
        }
        self.found = Some(found);
    }
    fn elsewhere(&mut self, ui: &mut Ui, cx: &mut Cx) {
        head(ui, "From somewhere else");
        widgets::line(ui, "Address or folder", &mut self.place, "https://github.com/mira/fog or ../tools");
        let is_address = is_address(&self.place);
        if is_address {
            widgets::line(ui, "Version", &mut self.tag, "The name of a tag, for example v0.4.0");
        }
        ui.add_space(2.0);
        let ready = !self.place.trim().is_empty() && !(is_address && self.tag.trim().is_empty());
        let go = ui.add_enabled_ui(ready, |ui| self.button(ui, "Take it from there")).inner;
        if go {
            let order = Order::from(cx.ed.docs.p.game(), &self.place, &self.tag);
            self.wish(order);
        }
    }
    fn begin(&mut self, ui: &mut Ui) {
        head(ui, "A package of your own");
        widgets::line(ui, "Name of the new package", &mut self.name, "lanterns");
        ui.add_space(2.0);
        let ready = !self.name.trim().is_empty();
        if ui.add_enabled_ui(ready, |ui| self.button(ui, "Create it")).inner {
            self.wish(Order::new("new", self.name.trim()));
        }
    }
    fn button(&self, ui: &mut Ui, text: &str) -> bool {
        ui.add_enabled(!self.is_busy() && !self.is_behind(), egui::Button::new(text)).clicked()
    }
}
fn waits(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.add(Label::new(text).truncate());
    });
}
