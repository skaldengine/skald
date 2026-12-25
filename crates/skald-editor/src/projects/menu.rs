//! Projekte im laufenden Editor: neues, öffnen, zuletzt benutzte, schließen. Ein anderes Projekt beginnt immer in einem
//! neuen Prozess, deshalb fragt der Editor vorher nach Ungespeichertem.
use super::{
    Shelf,
    folder::{self, Goal, Pick},
    form::Form,
    recent::title,
};
use crate::{
    action::Action,
    editor::{Ask, Cx, Editor},
    question::shade,
    theme::{self, icons, strong},
    toast::Tone,
};
use egui::{Align, Align2, Button, Context, Frame, Id, Key, Layout, Margin, Order, RichText, Stroke, Ui, vec2};
use skald_files::is_game;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// So viele stehen im Menü, alle im Startfenster
const MOST: usize = 12;

#[derive(Default)]
pub struct Menu {
    pub shelf: Shelf,
    pub build: crate::build::Builds,
    pub versions: crate::versions::Versions,
    pub packages: crate::packages::Packages,
    form: Option<Form>,
    pick: Option<Pick>,
    /// Für das Menü, wann gelesen
    list: Option<(Instant, Vec<(PathBuf, String)>)>,
    /// Danach geht es weiter, wenn die Frage nach dem Speichern beantwortet ist
    pub going: Option<Ask>,
    /// Beenden, sobald das neue Projekt fertig ist
    leaving: bool,
}
impl Menu {
    /// Steht gerade eines der Fenster offen?
    pub fn open(&self) -> bool {
        self.form.is_some() || self.pick.is_some()
    }
    fn list(&mut self) -> Vec<(PathBuf, String)> {
        if self.list.as_ref().is_none_or(|l| l.0.elapsed() > Duration::from_secs(3)) {
            let all = self.shelf.paths().into_iter().filter(|p| is_game(p)).take(MOST);
            self.list = Some((Instant::now(), all.map(|p| (p.clone(), title(&p))).collect()));
        }
        self.list.as_ref().map(|l| l.1.clone()).unwrap_or_default()
    }
}
pub const ACTIONS: &[Action] = &[
    Action::new("project.new", "New project …", "", |cx| {
        cx.ed.projects.form = Some(Form::new(&cx.ed.projects.shelf));
    })
    .icon(icons::PLUS)
    .menu("File"),
    Action::new("project.open", "Open project …", "", |cx| {
        let dir = cx.ed.root.game(&cx.ed.game);
        let at = dir.parent().unwrap_or(&dir);
        cx.ed.projects.pick = Some(Pick::open(Goal::Project, at));
    })
    .icon(icons::FOLDER_OPEN)
    .menu("File"),
    Action::new("project.close", "Close project", "", |cx| cx.ed.leave_for(Ask::Project(None)))
        .icon(icons::X)
        .menu("File"),
];
/// Untermenü mit den zuletzt benutzten
pub fn recent(ui: &mut Ui, cx: &mut Cx) {
    ui.menu_button(format!("{}   Recent projects", icons::CLOCK_COUNTER_CLOCKWISE), |ui| {
        ui.set_min_width(260.0);
        let now = cx.ed.root.game(&cx.ed.game);
        let all: Vec<_> = cx.ed.projects.list().into_iter().filter(|(p, _)| *p != now).collect();
        if all.is_empty() {
            ui.label(RichText::new("No other project yet").color(theme::WEAK));
        }
        for (p, title) in all {
            let at = p.display().to_string();
            if ui.add(Button::new(title)).on_hover_text(at).clicked() {
                cx.ed.leave_for(Ask::Project(Some(p)));
                ui.close();
            }
        }
    });
}
/// Einmal je Bild im Hauptfenster
pub fn ui(ctx: &Context, cx: &mut Cx) {
    crate::build::step(ctx, cx);
    crate::versions::step(ctx, cx);
    crate::packages::step(ctx, cx);
    if let Some(p) = folder::ui(ctx, &mut cx.ed.projects.pick) {
        // Der neue Prozess fände dieses noch offen
        if p == cx.ed.root.game(&cx.ed.game) {
            cx.ed.toasts.add(Tone::Info, "This project is open already");
        } else {
            cx.ed.leave_for(Ask::Project(Some(p)));
        }
    }
    let Some(mut f) = cx.ed.projects.form.take() else { return };
    if f.picking() {
        f.over(ctx);
        cx.ed.projects.form = Some(f);
        return;
    }
    let mut close = !f.busy() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
    let mut made = None;
    shade(ctx, "new project shade");
    let all = ctx.content_rect().size();
    let size = vec2((all.x - 80.0).min(980.0), (all.y - 80.0).min(720.0));
    let area = egui::Area::new(Id::unique("new project")).order(Order::Tooltip);
    area.anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
        let frame = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, theme::EDGE));
        frame.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width(size.x - 36.0);
            ui.set_max_height(size.y - 36.0);
            ui.horizontal(|ui| {
                ui.label(strong("New project").size(17.0).color(theme::BRIGHT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let b = Button::new("Cancel").min_size(vec2(84.0, 26.0));
                    close |= ui.add_enabled(!f.busy(), b).clicked();
                });
            });
            ui.add_space(8.0);
            made = f.ui(ui);
        });
    });
    if !f.busy()
        && std::mem::take(&mut cx.ed.projects.leaving)
        && let Some(dir) = &made
    {
        cx.ed.projects.shelf.remember(dir);
        return cx.ed.leave_for(Ask::Quit);
    }
    match made {
        Some(dir) => cx.ed.leave_for(Ask::Project(Some(dir))),
        None if close => {}
        None => cx.ed.projects.form = Some(f),
    }
}
impl Editor {
    /// Beenden. Entsteht gerade ein Projekt, dann erst danach: Sonst bliebe ein halber Ordner liegen
    pub fn leave(&mut self) {
        if self.projects.form.as_ref().is_some_and(Form::busy) {
            self.projects.leaving = true;
            return;
        }
        self.leave_for(Ask::Quit);
    }
}
