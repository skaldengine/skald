use super::{
    Shelf,
    folder::{self, Goal, Pick},
    form::Form,
    recent::title,
};
use crate::{
    action::{self, Action},
    editor::{Ask, Cx, Editor},
    named::Named,
    question::shade,
    shell::menu::{item, sign},
    theme::{self, bold, icons, strong, widgets::cut_as},
    toast::Tone,
};
use egui::{Align, Align2, Button, Context, Frame, Id, Key, Layout, Margin, Order, RichText, Stroke, Ui, vec2};
use skald_files::is_game;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

const MOST: usize = 12;

#[derive(Default)]
pub struct Menu {
    pub shelf: Shelf,
    pub build: crate::build::Builds,
    pub versions: crate::versions::Versions,
    pub packages: crate::packages::Packages,
    pub assets: crate::assets::Assets,
    form: Option<Form>,
    pick: Option<Pick>,
    list: Option<(Instant, Vec<(PathBuf, String)>)>,
    pub going: Option<Ask>,
    leaving: bool,
}
impl Menu {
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
pub fn button(ui: &mut Ui, cx: &mut Cx) {
    let (id, stamp) = (Id::unique("title of the project"), cx.ed.docs.stamp());
    let known = ui.data(|d| d.get_temp::<(u64, String)>(id)).filter(|k| k.0 == stamp).map(|k| k.1);
    let name = known.unwrap_or_else(|| {
        let name = title(&cx.ed.root.game(&cx.ed.game));
        ui.data_mut(|d| d.insert_temp(id, (stamp, name.clone())));
        name
    });
    let short = cut_as(ui, &name, bold(13.5), theme::bright(), 150.0);
    let caret = RichText::new(icons::CARET_DOWN).size(11.0);
    let b = ui.menu_button((short, caret), |ui| {
        ui.set_min_width(240.0);
        for id in ["project.settings", "project.new", "project.open"] {
            action::find(id).into_iter().for_each(|a| item(ui, cx, a));
        }
        recent(ui, cx);
        ui.separator();
        action::find("project.close").into_iter().for_each(|a| item(ui, cx, a));
    });
    b.response.named(egui::Role::Button, "Project").holds(&name);
    b.response.on_hover_text("This project, and other ones");
}
pub fn recent(ui: &mut Ui, cx: &mut Cx) {
    ui.menu_button((sign(icons::CLOCK_COUNTER_CLOCKWISE), "Recent projects"), |ui| {
        ui.set_min_width(260.0);
        let now = cx.ed.root.game(&cx.ed.game);
        let all: Vec<_> = cx.ed.projects.list().into_iter().filter(|(p, _)| *p != now).collect();
        if all.is_empty() {
            ui.label(RichText::new("No other project yet").color(theme::weak()));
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
pub fn ui(ctx: &Context, cx: &mut Cx) {
    crate::build::step(ctx, cx);
    crate::versions::step(ctx, cx);
    crate::packages::step(ctx, cx);
    crate::assets::step(ctx, cx);
    if let Some(p) = folder::ui(ctx, &mut cx.ed.projects.pick) {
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
        let frame = Frame::new().fill(theme::popup()).corner_radius(12).stroke(Stroke::new(1.0, theme::rim()));
        frame.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width(size.x - 36.0);
            ui.set_max_height(size.y - 36.0);
            ui.horizontal(|ui| {
                ui.label(strong("New project").size(17.0).color(theme::bright()));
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
    pub fn leave(&mut self) {
        if self.projects.form.as_ref().is_some_and(Form::busy) {
            self.projects.leaving = true;
            return;
        }
        self.leave_for(Ask::Quit);
    }
}
