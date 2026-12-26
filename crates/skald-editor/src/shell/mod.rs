mod dock;
pub(crate) mod focus;
mod layout;
mod leave;
pub(crate) mod menu;
mod palette;
mod status;
pub(crate) mod texts;
mod topbar;
pub(crate) mod windows;
mod wishes;

pub use layout::{Owner, Place};
pub use palette::{Kind as Found, Palette};
pub use wishes::{Order, Wishes};

use crate::{
    action::{self, Action},
    buttons::Target,
    editor::{Cx, Editor, Live},
    elements::Elements,
    keys::Chord,
    paint::Drawing,
    theme,
    toast::Tone,
};
use dock::{Dock, Pane};
use egui::{CentralPanel, Context, Event, Frame, FullOutput, Id, Key, Margin, Modifiers, PlatformOutput, RawInput};
use egui_tiles::Tree;
use std::time::{Duration, Instant};

pub struct Win {
    pub ctx: Context,
    pub place: Place,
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
}

impl Shell {
    pub fn new(ed: Editor, fixed: bool) -> Self {
        let (stored, last, texts, tree) = (Instant::now(), String::new(), Default::default(), None);
        let (wins, wide, leaving, reads, heard) = (vec![], 0.0, None, false, false);
        let mut s = Self { ed, wins, fixed, stored, last, wide, leaving, texts, tree, reads, heard };
        s.wins = s.load_layout();
        s
    }
    pub fn frame(&mut self, win: usize, mut raw: RawInput, size: [u32; 2], live: Option<Live>) -> Shown {
        if let Some(r) = raw.screen_rect.filter(|r| win == 0 && r.width() > 200.0) {
            self.fit(r.width());
        }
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
                topbar::ui(ui, &mut cx);
                status::ui(ui, &mut cx);
            }
            let f = Frame::new().fill(theme::GAP).inner_margin(Margin { left: 4, right: 4, top: 0, bottom: 4 });
            let mut dock = Dock { cx: &mut cx, main, under: None };
            CentralPanel::no_frame().frame(f).show(ui, |ui| match &w.full {
                Some(id) if dock::alone(&mut w.tree, id, &mut dock, ui) => {}
                _ => w.tree.ui(&mut dock, ui),
            });
            w.under = dock.under;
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
    fn open_shown(&mut self) {
        let (orders, panels) = self.ed.show.take();
        for o in orders {
            match o {
                Order::Layout(id) => self.arrange(&id),
                Order::KeepLayout(owner, title) => self.keep_as(owner, &title),
                Order::Full => self.fill(),
                Order::Quit => self.quit(),
            }
        }
        for id in panels {
            self.wins.iter_mut().for_each(|w| drop(w.full.take_if(|f| *f != id)));
            if !self.wins.iter_mut().any(|w| dock::focus(&mut w.tree, &id)) {
                dock::open(&mut self.wins[0].tree, Pane::new(&id));
            }
        }
    }
    fn fill(&mut self) {
        if self.wins.iter_mut().filter_map(|w| w.full.take()).count() > 0 {
            return;
        }
        let under = self.wins.iter().position(|w| w.under.is_some()).unwrap_or(0);
        let w = &mut self.wins[under];
        let focused = || layout::ids(&w.tree).into_iter().find(|id| *id == self.ed.keys.window);
        w.full = w.under.clone().or_else(focused);
    }
    pub fn detach(&mut self, id: &str) {
        let pane = self.wins.iter_mut().find_map(|w| dock::take(&mut w.tree, id)).unwrap_or_else(|| Pane::new(id));
        let mut w = Win::new(layout::lone(&format!("window {id}"), pane), Place::default());
        w.place.title = crate::panel::find(id).map_or("Panel", |p| p.title).into();
        self.wins.push(w);
    }
    pub fn close(&mut self, win: usize) {
        if win == 0 || win >= self.wins.len() {
            return;
        }
        self.ed.forget_windows();
        let mut w = self.wins.remove(win);
        for id in layout::ids(&w.tree) {
            if let Some(p) = dock::take(&mut w.tree, &id) {
                dock::open(&mut self.wins[0].tree, p);
            }
        }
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
    pub fn is_empty(&self, win: usize) -> bool {
        self.wins[win].tree.is_empty()
    }
}
impl Win {
    fn new(tree: Tree<Pane>, place: Place) -> Self {
        let ctx = Context::default();
        theme::apply(&ctx);
        Self { ctx, place, tree, later: vec![], under: None, full: None, owes: false, closing: false }
    }
}

impl Cx<'_> {
    pub fn act(&mut self, a: &'static Action) {
        if (a.on)(self) {
            (a.run)(self);
        }
    }
    fn clipboard(&mut self, ctx: &Context) {
        let (events, shift) = ctx.input(|i| (i.events.clone(), i.modifiers.shift));
        for e in events {
            let (key, id) = match e {
                Event::Copy => (Key::C, "edit.copy"),
                Event::Cut => (Key::X, "edit.cut"),
                Event::Paste(t) => {
                    self.ed.clip = t;
                    (Key::V, "edit.paste")
                }
                _ => continue,
            };
            let mods = Modifiers { shift, ..Modifiers::COMMAND };
            match (self.ed.keys.find(&Chord { key, mods }), action::find(id)) {
                (Some(t), _) => self.press(t),
                (None, Some(a)) if !shift => self.act(a),
                _ => {}
            }
        }
    }
    pub fn press(&mut self, t: Target) {
        match t {
            Target::Action(a) => self.act(a),
            Target::Button(b) => {
                if let Err(e) = b.press(self) {
                    self.ed.toasts.add(Tone::Bad, format!("{e:#}"));
                }
            }
        }
    }
    fn shortcuts(&mut self, ctx: &Context) -> Option<Id> {
        if self.ed.play.captured {
            let (all, more) = (self.ed.keys.pressed(ctx, false, false), self.ed.prefs.play_shortcuts);
            all.into_iter().filter(|t| more || t.id().starts_with("play.")).for_each(|t| self.press(t));
            return None;
        }
        if self.ed.look.busy || self.ed.question.is_some() {
            return None;
        }
        let menu = egui::Popup::is_any_open(ctx);
        let named = self.ed.prompt.is_some() || self.ed.naming.window.is_some() || self.ed.library.desk.sheet.is_some();
        let asking = self.ed.palette.is_some()
            || named
            || self.ed.import.open()
            || self.ed.sound.stock.open()
            || self.ed.projects.open();
        let typing = ctx.egui_wants_keyboard_input() || self.ed.look.flying || asking;
        self.ed.review.news.typing = typing;
        if let Some(t) = self.ed.copied.take() {
            ctx.copy_text(t);
        }
        if !typing {
            self.clipboard(ctx);
        }
        let hit = self.ed.keys.pressed(ctx, typing, menu || asking);
        if menu && !hit.is_empty() {
            egui::Popup::close_all(ctx);
        }
        let field = if hit.is_empty() { None } else { focus::hand_over(ctx) };
        if field.is_none() {
            hit.into_iter().for_each(|t| self.press(t));
            return None;
        }
        hit.iter().for_each(|t| self.ed.run(t.id()));
        field.filter(|_| hit.iter().all(|t| t.id() == "file.save"))
    }
}
pub(crate) fn finish(ctx: &Context, o: FullOutput, size: [u32; 2]) -> Shown {
    let again = o.viewport_output.values().map(|v| v.repaint_delay).min().unwrap_or(Duration::MAX);
    let shapes = ctx.tessellate(o.shapes, o.pixels_per_point);
    let drawing = Drawing { shapes, textures: o.textures_delta, scale: o.pixels_per_point, size };
    Shown { drawing, platform: o.platform_output, again }
}
