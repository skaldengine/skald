//! Projekte: das Startfenster des Editors, solange keines offen ist, und seine Teile für den laufenden Editor.
//! Anlegen, öffnen, zuletzt benutzte. Weiß nichts von der Grafikkarte, ein Projekt öffnet das Programm.
pub mod build;
mod cards;
pub mod folder;
pub mod form;
pub mod menu;
mod recent;
pub mod settings;

pub use menu::Menu;
pub use recent::Shelf;

use crate::{
    elements::Elements,
    pictures::Pictures,
    shell::{Place, Shown, texts::Texts},
    start::main_button,
    theme::{self, icons, logo, strong},
};
use cards::Click;
use egui::{
    Align2, CentralPanel, Context, FontId, Frame, Id, LayerId, Margin, Order, Panel, RawInput, RichText, ScrollArea,
    Ui, vec2,
};
use folder::{Goal, Pick};
use form::Form;
use recent::Known;
use skald_files::is_game;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// So oft wird nachgesehen, ob die Projekte noch da sind
const AGAIN: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Recent,
    New,
}
/// Das Startfenster
pub struct Projects {
    pub ctx: Context,
    pub place: Place,
    shelf: Shelf,
    page: Page,
    form: Form,
    pick: Option<Pick>,
    seen: Vec<Known>,
    read: Instant,
    /// So lange gilt es
    rest: Duration,
    pictures: Pictures,
    /// Warum sich das letzte Projekt nicht öffnen ließ
    pub problem: Option<String>,
    chosen: Option<PathBuf>,
    /// Es steht schon da, dass es sich öffnet: Danach steht das Bild, bis es so weit ist
    told: bool,
    texts: Texts,
    watched: bool,
    tree: Option<egui::accesskit::TreeUpdate>,
}
impl Projects {
    pub fn new(shelf: Shelf) -> Self {
        let ctx = Context::default();
        theme::apply(&ctx);
        let seen = shelf.known();
        // Wer noch keines hat, will eines anlegen
        let page = if seen.is_empty() { Page::New } else { Page::Recent };
        Self {
            ctx,
            place: Place { size: [1240, 800], ..Default::default() },
            form: Form::new(&shelf),
            page,
            shelf,
            pick: None,
            seen,
            read: Instant::now(),
            rest: AGAIN,
            pictures: Pictures::default(),
            problem: None,
            chosen: None,
            told: false,
            texts: Texts::default(),
            watched: false,
            tree: None,
        }
    }
    /// Dieses Projekt soll sich jetzt öffnen
    pub fn chosen(&mut self) -> Option<PathBuf> {
        self.chosen.take_if(|_| std::mem::take(&mut self.told))
    }
    /// Als hätte es jemand ausgesucht
    pub fn choose(&mut self, dir: PathBuf) {
        if is_game(&dir) {
            (self.chosen, self.problem) = (Some(dir), None);
            self.ctx.request_repaint();
        } else {
            self.problem = Some(format!("There is no game.toml in {}, so it is no project", dir.display()));
        }
    }
    /// Entsteht gerade ein Projekt, oder öffnet es sich gleich?
    pub fn creating(&self) -> bool {
        self.form.busy() || self.chosen.is_some()
    }
    /// Hat das Fenster noch etwas zu tun?
    pub fn busy(&self) -> bool {
        self.creating() || self.pictures.busy()
    }
    /// Wo dieser Text gerade steht
    pub fn find_text(&self, t: &str) -> Option<egui::Rect> {
        self.texts.find(t)
    }
    pub fn watch(&mut self) {
        self.watched = true;
        self.ctx.enable_accesskit();
    }
    pub fn elements(&self) -> Elements {
        Elements::read(&self.ctx, self.tree.as_ref())
    }
    pub fn frame(&mut self, raw: RawInput, size: [u32; 2]) -> Shown {
        if self.read.elapsed() > self.rest {
            self.look();
        }
        let ctx = self.ctx.clone();
        let mut o = ctx.run_ui(raw, |ui| {
            self.told = self.chosen.is_some();
            self.ui(ui);
            if let Some(d) = self.chosen.as_ref().filter(|_| self.told) {
                opening(ui.ctx(), &recent::title(d));
            }
        });
        self.texts = Texts::collect(&o.shapes);
        if self.watched {
            self.tree = o.platform_output.accesskit_update.take();
        }
        crate::shell::finish(&ctx, o, size)
    }
    fn look(&mut self) {
        let t = Instant::now();
        self.seen = self.shelf.known();
        // Ein Ordner im Netz, der nicht antwortet, hält das Fenster sonst alle drei Sekunden an
        self.rest = AGAIN.max(t.elapsed() * 30);
        self.read = Instant::now();
    }
    fn ui(&mut self, ui: &mut Ui) {
        let side = Frame::new().fill(theme::GAP).inner_margin(Margin { left: 22, right: 18, top: 24, bottom: 16 });
        Panel::left("projects side")
            .exact_size(248.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(side)
            .show(ui, |ui| self.side(ui));
        let f = Frame::new().fill(theme::PANEL).inner_margin(Margin { left: 26, right: 22, top: 24, bottom: 16 });
        CentralPanel::no_frame().frame(f).show(ui, |ui| {
            let title = if self.page == Page::New { "New project" } else { "Projects" };
            ui.label(strong(title).size(22.0).color(theme::BRIGHT));
            ui.add_space(4.0);
            if let Some(p) = &self.problem {
                let t = RichText::new(format!("{}  {p}", icons::WARNING)).color(theme::BAD);
                ui.add(egui::Label::new(t).wrap());
            } else {
                let t = match self.page {
                    Page::New => "Pick the kind that comes closest. It is small, playable at once and all yours",
                    Page::Recent => "What you worked on last. A project is a folder with a game.toml",
                };
                ui.label(RichText::new(t).size(12.5).color(theme::WEAK));
            }
            ui.add_space(14.0);
            match self.page {
                Page::New => {
                    if let Some(d) = self.form.ui(ui) {
                        self.choose(d);
                    }
                }
                Page::Recent => self.recent(ui),
            }
        });
        self.form.over(ui.ctx());
        if let Some(d) = folder::ui(ui.ctx(), &mut self.pick) {
            self.choose(d);
        }
        // Ein Ordner aus dem Dateimanager
        if let Some(f) = ui.ctx().input(|i| i.raw.dropped_files.first().cloned()) {
            let p = f.path().to_path_buf();
            self.choose(if p.ends_with("game.toml") { p.parent().map(Into::into).unwrap_or(p) } else { p });
        }
    }
    fn side(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            logo::show(ui, 56.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(strong("Skald").size(24.0).color(theme::BRIGHT));
                let v = format!("Version {}", env!("CARGO_PKG_VERSION"));
                ui.label(RichText::new(v).size(11.5).color(theme::FAINT));
            });
        });
        ui.add_space(24.0);
        ui.add_enabled_ui(!self.form.busy(), |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let go = |ui: &mut Ui, icon: &str, text: &str, on: bool| {
                ui.allocate_ui(vec2(206.0, 34.0), |ui| {
                    ui.vertical_centered_justified(|ui| main_button(ui, icon, text, on).clicked()).inner
                })
                .inner
            };
            if go(ui, icons::PLUS, "New project", self.page == Page::New) {
                (self.page, self.problem) = (Page::New, None);
            }
            if go(ui, icons::CLOCK_COUNTER_CLOCKWISE, "Recent", self.page == Page::Recent) {
                (self.page, self.problem) = (Page::Recent, None);
                self.look();
            }
            if go(ui, icons::FOLDER_OPEN, "Open project …", false) {
                let at = self.seen.iter().find(|k| k.here).and_then(|k| k.path.parent()).map(PathBuf::from);
                self.pick = Some(Pick::open(Goal::Project, &at.unwrap_or(self.shelf.projects.clone())));
            }
        });
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            let t = "Everything in a project is a text file or a file you can open with other programs";
            ui.add(egui::Label::new(RichText::new(t).size(11.0).color(theme::FAINT)).wrap());
        });
    }
    fn recent(&mut self, ui: &mut Ui) {
        if self.seen.is_empty() {
            ui.label(RichText::new("Nothing here yet. Projects appear once they have been open").color(theme::WEAK));
            return;
        }
        let gone = self.seen.iter().any(|k| !k.here);
        let mut hit = None;
        let high = ui.available_height() - if gone { 40.0 } else { 0.0 };
        ScrollArea::vertical().max_height(high).auto_shrink([false, gone]).show(ui, |ui| {
            let w = ui.available_width() - 8.0;
            let n = ((w / 250.0) as usize).clamp(1, 6);
            let gap = 12.0;
            ui.spacing_mut().item_spacing = vec2(gap, gap);
            let wide = (w - gap * (n - 1) as f32) / n as f32;
            for row in self.seen.chunks(n) {
                ui.horizontal(|ui| {
                    for k in row {
                        if let Some(c) = cards::project(ui, wide, k, &mut self.pictures) {
                            hit = Some((c, k.path.clone()));
                        }
                    }
                });
            }
        });
        if gone && ui.button("Remove the missing ones").clicked() {
            self.shelf.tidy();
            self.look();
        }
        match hit {
            Some((Click::Open, p)) => self.choose(p),
            Some((Click::Forget, p)) => {
                self.shelf.forget(&p);
                self.look();
            }
            None => {}
        }
    }
}
/// Über allem, denn während sich ein Projekt öffnet, entsteht kein neues Bild. Kein Fenster von egui: Das wäre in seinem
/// ersten Bild noch unsichtbar
fn opening(ctx: &Context, title: &str) {
    let (r, layer) = (ctx.content_rect(), LayerId::new(Order::Tooltip, Id::unique("opening")));
    let p = ctx.layer_painter(layer);
    p.rect_filled(r, 0.0, theme::shade(190));
    let font = FontId::proportional(20.0);
    p.text(r.center(), Align2::CENTER_CENTER, format!("Opening {title} …"), font, theme::BRIGHT);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_project_opens_after_the_window_has_said_so() {
        let d = std::env::temp_dir().join(format!("skald-chosen-{}", std::process::id()));
        std::fs::create_dir_all(d.join("mill")).unwrap();
        std::fs::write(d.join("mill/game.toml"), "title = \"The mill\"").unwrap();
        let mut p = Projects::new(Shelf::apart(&d));
        p.choose(d.join("none"));
        assert!(p.problem.is_some() && !p.creating());
        p.choose(d.join("mill"));
        assert!(p.problem.is_none() && p.creating() && p.chosen().is_none());
        p.frame(RawInput::default(), [800, 600]);
        assert!(p.find_text("Opening The mill").is_some());
        assert_eq!(p.chosen(), Some(d.join("mill")));
        assert!(p.chosen().is_none() && !p.creating());
        std::fs::remove_dir_all(d).ok();
    }
}
