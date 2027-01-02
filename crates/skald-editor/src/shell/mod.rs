pub mod bar;
mod cover;
mod dock;
pub(crate) mod focus;
mod layout;
mod leave;
pub(crate) mod menu;
mod palette;
mod panels;
mod press;
mod status;
pub(crate) mod texts;
mod topbar;
pub(crate) mod windows;
mod wishes;

pub use dock::Side;
pub use layout::{Owner, Place};
pub use palette::{Kind as Found, Palette};
pub use wishes::{Order, Wishes};

use crate::{
    editor::{Cx, Editor, Live},
    elements::Elements,
    paint::Drawing,
    theme,
};
use bar::Bar;
use dock::{Dock, Pane};
use egui::{CentralPanel, Context, Event, Frame, FullOutput, Margin, PlatformOutput, RawInput};
use egui_tiles::Tree;
use std::time::{Duration, Instant};

pub struct Win {
    pub ctx: Context,
    pub place: Place,
    pub bar: Bar,
    tree: Tree<Pane>,
    later: Vec<Event>,
    under: Option<String>,
    full: Option<String>,
    owes: bool,
    closing: bool,
}
pub struct Shown {
    pub drawing: Drawing,
    pub platform: PlatformOutput,
    pub again: Duration,
}

pub struct Shell {
    pub ed: Editor,
    pub wins: Vec<Win>,
    pub fixed: bool,
    stored: Instant,
    last: String,
    wide: f32,
    leaving: Option<Instant>,
    texts: texts::Texts,
    tree: Option<egui::accesskit::TreeUpdate>,
    pub reads: bool,
    heard: bool,
    cover: cover::Cover,
}

impl Shell {
    pub fn new(ed: Editor, fixed: bool) -> Self {
        let (stored, last, texts, tree) = (Instant::now(), String::new(), Default::default(), None);
        let (wins, wide, leaving, reads, heard) = (vec![], 0.0, None, false, false);
        let mut s =
            Self { ed, wins, fixed, stored, last, wide, leaving, texts, tree, reads, heard, cover: Default::default() };
        s.wins = s.load_layout();
        s
    }
    pub fn frame(&mut self, win: usize, mut raw: RawInput, size: [u32; 2], live: Option<Live>) -> Shown {
        if let Some(r) = raw.screen_rect.filter(|r| win == 0 && r.width() > 200.0) {
            self.fit(r.width());
        }
        self.note_open();
        let Self { ed, wins, .. } = self;
        let (w, main) = (&mut wins[win], win == 0);
        w.ctx.set_zoom_factor(ed.prefs.zoom);
        let asked = main && self.reads && !self.fixed;
        if self.fixed || asked {
            w.ctx.enable_accesskit();
        }
        ed.log.pump();
        if main {
            ed.watch_tabs();
        }
        let had = ed.begin_window(win);
        let mut cx = Cx { ed, live };
        let ctx = w.ctx.clone();
        let mut chosen = false;
        let waits = focus::first(&ctx, &mut raw, &mut w.later);
        let mut o = ctx.run_ui(raw, |ui| {
            if waits {
                ui.ctx().request_repaint();
            }
            focus::let_go(ui.ctx());
            let field = cx.shortcuts(ui.ctx());
            if main {
                crate::bots::step(ui.ctx(), &mut cx);
                crate::console::watch(&mut cx);
                crate::sequence::render::step(&mut cx);
                topbar::ui(ui, &mut cx, &mut w.bar);
                status::ui(ui, &mut cx);
            } else {
                w.bar.strip(ui, &w.place.title);
            }
            let f = Frame::new().fill(theme::gap()).inner_margin(Margin {
                left: 6,
                right: 6,
                top: 0,
                bottom: if main { 0 } else { 6 },
            });
            let mut dock = Dock { cx: &mut cx, main, under: None, chosen: false, cards: vec![] };
            CentralPanel::no_frame().frame(f).show(ui, |ui| match &w.full {
                Some(id) if dock::alone(&mut w.tree, id, &mut dock, ui) => {}
                _ => dock.show(&mut w.tree, ui),
            });
            w.under = dock.under;
            chosen = dock.chosen;
            if main {
                palette::ui(ui.ctx(), &mut cx);
                crate::tour::ui(ui.ctx(), &mut cx);
                crate::prompt::ui(ui.ctx(), &mut cx);
                crate::naming::ui(ui.ctx(), &mut cx);
                crate::library::step(ui.ctx(), &mut cx);
                crate::import::step(ui.ctx(), &mut cx);
                crate::sound::stock::step(ui.ctx(), &mut cx);
                crate::projects::menu::ui(ui.ctx(), &mut cx);
                crate::review::bar(ui.ctx(), &mut cx);
                crate::question::ui(ui.ctx(), &mut cx);
                cx.ed.toasts.ui(ui.ctx());
            }
            crate::import::drops(ui.ctx(), &mut cx);
            cx.ed.end_step(ui.ctx());
            for t in cx.ed.queued() {
                cx.press(t);
            }
            if let Some(f) = field.filter(|_| cx.ed.question.is_none()) {
                ui.ctx().memory_mut(|m| m.request_focus(f));
            }
        });
        self.ed.end_window(had);
        self.handed_over(win);
        self.pressed(win);
        self.uncover(chosen);
        if main {
            self.open_shown();
            self.store(false);
        }
        if self.fixed {
            self.texts = texts::Texts::collect(&o.shapes);
            self.tree = o.platform_output.accesskit_update.take();
        } else if asked {
            self.tree = o.platform_output.accesskit_update.clone();
            if !self.heard {
                ctx.disable_accesskit();
            }
        } else if main {
            self.heard = o.platform_output.accesskit_update.is_some();
        }
        finish(&ctx, o, size)
    }
    pub fn find_text(&self, t: &str) -> Option<egui::Rect> {
        self.texts.find(t)
    }
    pub fn find_texts(&self, t: &str) -> Vec<egui::Rect> {
        self.texts.all(t)
    }
    pub fn cut_off(&self) -> Vec<(String, egui::Rect)> {
        self.wins.first().map(|w| self.texts.cut_off(&w.ctx)).unwrap_or_default()
    }
    pub fn elements(&self) -> Elements {
        self.wins.first().map(|w| Elements::read(&w.ctx, self.tree.as_ref())).unwrap_or_default()
    }
}
impl Win {
    fn new(tree: Tree<Pane>, place: Place) -> Self {
        let ctx = Context::default();
        theme::apply(&ctx);
        let (bar, later, under, full) = (Bar::default(), vec![], None, None);
        Self { ctx, place, bar, tree, later, under, full, owes: false, closing: false }
    }
}

pub(crate) fn finish(ctx: &Context, o: FullOutput, size: [u32; 2]) -> Shown {
    let again = o.viewport_output.values().map(|v| v.repaint_delay).min().unwrap_or(Duration::MAX);
    let shapes = ctx.tessellate(o.shapes, o.pixels_per_point);
    let drawing = Drawing { shapes, textures: o.textures_delta, scale: o.pixels_per_point, size };
    Shown { drawing, platform: o.platform_output, again }
}
