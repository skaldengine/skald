//! Der Rahmen des Editors: Fenster, Menü, Werkzeugleiste, Statuszeile, Befehlssuche. Was darin steht, sind Bereiche.
mod dock;
mod focus;
mod layout;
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
use egui::{CentralPanel, Context, Event, Frame, FullOutput, Key, Margin, Modifiers, PlatformOutput, RawInput};
use egui_tiles::Tree;
use std::time::{Duration, Instant};

/// Ein Fenster des Betriebssystems
pub struct Win {
    pub ctx: Context,
    pub place: Place,
    tree: Tree<Pane>,
    /// Eingaben, die erst im nächsten Bild gelten, siehe [`focus::first`]
    later: Vec<Event>,
    under: Option<String>,
    full: Option<String>,
}
/// Ein gezeichnetes Fenster
pub struct Shown {
    pub drawing: Drawing,
    pub platform: PlatformOutput,
    /// Spätestens dann noch einmal
    pub again: Duration,
}

pub struct Shell {
    pub ed: Editor,
    /// Das erste ist das Hauptfenster
    pub wins: Vec<Win>,
    /// Ohne gespeicherte Anordnung und ohne zu speichern: für Aufnahmen und Tests
    pub fixed: bool,
    stored: Instant,
    last: String,
    texts: texts::Texts,
    tree: Option<egui::accesskit::TreeUpdate>,
}

impl Shell {
    pub fn new(ed: Editor, fixed: bool) -> Self {
        let (stored, last, texts, tree) = (Instant::now(), String::new(), Default::default(), None);
        let mut s = Self { ed, wins: vec![], fixed, stored, last, texts, tree };
        s.wins = s.load_layout();
        s
    }
    /// Ein Fenster rechnen. `size` in Pixeln
    pub fn frame(&mut self, win: usize, mut raw: RawInput, size: [u32; 2], live: Option<Live>) -> Shown {
        if let Some(r) = raw.screen_rect.filter(|r| win == 0 && r.width() > 200.0) {
            self.fit(r.width());
        }
        let Self { ed, wins, .. } = self;
        let (w, main) = (&mut wins[win], win == 0);
        w.ctx.set_zoom_factor(ed.prefs.zoom);
        if self.fixed {
            w.ctx.enable_accesskit();
        }
        ed.log.pump();
        if main {
            ed.watch_tabs();
        }
        let mut cx = Cx { ed, live };
        let ctx = w.ctx.clone();
        let waits = focus::first(&ctx, &mut raw, &mut w.later);
        let mut o = ctx.run_ui(raw, |ui| {
            if waits {
                ui.ctx().request_repaint();
            }
            focus::let_go(ui.ctx());
            cx.shortcuts(ui.ctx());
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
                crate::import::step(ui.ctx(), &mut cx);
                crate::sound::stock::step(ui.ctx(), &mut cx);
                crate::projects::menu::ui(ui.ctx(), &mut cx);
                crate::question::ui(ui.ctx(), &mut cx);
                cx.ed.toasts.ui(ui.ctx());
            }
            crate::import::drops(ui.ctx(), &mut cx);
            cx.ed.end_step(ui.ctx());
            for t in cx.ed.queued() {
                cx.press(t);
            }
        });
        if main {
            self.open_shown();
            self.store(false);
        }
        if self.fixed {
            self.texts = texts::Texts::collect(&o.shapes);
            self.tree = o.platform_output.accesskit_update.take();
        }
        finish(&ctx, o, size)
    }
    /// Bereiche, die jemand sehen will: nach vorn holen oder öffnen
    fn open_shown(&mut self) {
        let (orders, panels) = self.ed.show.take();
        for o in orders {
            match o {
                Order::Layout(id) => self.arrange(&id),
                Order::KeepLayout(owner, title) => self.keep_as(owner, &title),
                Order::Full => self.fill(),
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
    /// Bereich in ein eigenes Fenster holen
    pub fn detach(&mut self, id: &str) {
        let pane = self.wins.iter_mut().find_map(|w| dock::take(&mut w.tree, id)).unwrap_or_else(|| Pane::new(id));
        let mut w = Win::new(layout::lone(&format!("window {id}"), pane), Place::default());
        w.place.title = crate::panel::find(id).map_or("Panel", |p| p.title).into();
        self.wins.push(w);
    }
    /// Fenster schließen: seine Bereiche kommen ins Hauptfenster zurück
    pub fn close(&mut self, win: usize) {
        if win == 0 || win >= self.wins.len() {
            return;
        }
        let mut w = self.wins.remove(win);
        for id in layout::ids(&w.tree) {
            if let Some(p) = dock::take(&mut w.tree, &id) {
                dock::open(&mut self.wins[0].tree, p);
            }
        }
    }
    /// Wo dieser Text gerade steht. Nur ohne Fenster
    pub fn find_text(&self, t: &str) -> Option<egui::Rect> {
        self.texts.find(t)
    }
    pub fn find_texts(&self, t: &str) -> Vec<egui::Rect> {
        self.texts.all(t)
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
        Self { ctx, place, tree, later: vec![], under: None, full: None }
    }
}

impl Cx<'_> {
    /// Befehl sofort ausführen, wenn er gerade geht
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
    fn shortcuts(&mut self, ctx: &Context) {
        // Beim Spielen gehören alle Tasten dem Spiel, bis auf die zum Anhalten. Beim Fliegen die Buchstaben der Kamera
        if self.ed.play.captured {
            let all = self.ed.keys.pressed(ctx, false, false);
            return all.into_iter().filter(|t| t.id().starts_with("play.")).for_each(|t| self.press(t));
        }
        if self.ed.look.busy || self.ed.question.is_some() {
            return;
        }
        // Menü oder Frage offen: Escape schließt sie, bevor es die Auswahl aufhebt
        let menu = egui::Popup::is_any_open(ctx);
        let named = self.ed.prompt.is_some() || self.ed.naming.window.is_some();
        let asking = self.ed.palette.is_some()
            || named
            || self.ed.import.open()
            || self.ed.sound.stock.open()
            || self.ed.projects.open();
        let typing = ctx.egui_wants_keyboard_input() || self.ed.look.flying || asking;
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
        hit.into_iter().for_each(|t| self.press(t));
    }
}
/// Aus dem, was egui sagt, wird etwas zum Zeichnen
pub(crate) fn finish(ctx: &Context, o: FullOutput, size: [u32; 2]) -> Shown {
    let again = o.viewport_output.values().map(|v| v.repaint_delay).min().unwrap_or(Duration::MAX);
    let shapes = ctx.tessellate(o.shapes, o.pixels_per_point);
    let drawing = Drawing { shapes, textures: o.textures_delta, scale: o.pixels_per_point, size };
    Shown { drawing, platform: o.platform_output, again }
}
/// Beenden aus der Fensterleiste
pub fn quit(ed: &mut Editor) {
    ed.leave();
}
