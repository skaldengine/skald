//! Der Rahmen des Editors: Fenster, Menü, Werkzeugleiste, Statuszeile, Befehlssuche. Was darin steht, sind Bereiche.
mod dock;
mod focus;
mod layout;
pub(crate) mod menu;
mod palette;
mod status;
pub(crate) mod texts;
mod topbar;

pub use layout::Place;
pub use palette::{Kind as Found, Palette};

use crate::{
    action::Action,
    editor::{Cx, Editor, Live},
    elements::Elements,
    paint::Drawing,
    theme,
};
use dock::{Dock, Pane};
use egui::{CentralPanel, Context, Event, Frame, FullOutput, Margin, PlatformOutput, RawInput};
use egui_tiles::Tree;
use std::time::{Duration, Instant};

/// Ein Fenster des Betriebssystems
pub struct Win {
    pub ctx: Context,
    pub place: Place,
    tree: Tree<Pane>,
    /// Eingaben, die erst im nächsten Bild gelten, siehe [`focus::first`]
    later: Vec<Event>,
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
        let had = ed.begin_window(win);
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
                crate::sequence::render::step(&mut cx);
                topbar::ui(ui, &mut cx);
                status::ui(ui, &mut cx);
            }
            let f = Frame::new().fill(theme::GAP).inner_margin(Margin { left: 4, right: 4, top: 0, bottom: 4 });
            CentralPanel::no_frame().frame(f).show(ui, |ui| w.tree.ui(&mut Dock { cx: &mut cx, main }, ui));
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
            for a in cx.ed.queued() {
                cx.act(a);
            }
        });
        self.ed.end_window(had);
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
        for id in std::mem::take(&mut self.ed.show) {
            if id == "=default" {
                self.wins.truncate(1);
                self.wins[0].tree = dock::standard("main");
            } else if !self.wins.iter_mut().any(|w| dock::focus(&mut w.tree, &id)) {
                dock::open(&mut self.wins[0].tree, Pane::new(&id));
            }
        }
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
        self.ed.forget_windows();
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
        Self { ctx, place, tree, later: vec![] }
    }
}

impl Cx<'_> {
    /// Befehl sofort ausführen, wenn er gerade geht
    pub fn act(&mut self, a: &'static Action) {
        if (a.on)(self) {
            (a.run)(self);
        }
    }
    /// Strg+C, X und V kommen vom Fenster als eigene Ereignisse
    fn clipboard(&mut self, ctx: &Context) {
        for e in ctx.input(|i| i.events.clone()) {
            let id = match e {
                egui::Event::Copy => "edit.copy",
                egui::Event::Cut => "edit.cut",
                egui::Event::Paste(t) => {
                    self.ed.clip = t;
                    "edit.paste"
                }
                _ => continue,
            };
            if let Some(a) = crate::action::find(id) {
                self.act(a);
            }
        }
    }
    fn shortcuts(&mut self, ctx: &Context) {
        // Beim Spielen gehören alle Tasten dem Spiel, bis auf die zum Anhalten. Beim Fliegen die Buchstaben der Kamera
        if self.ed.play.captured {
            let (all, more) = (self.ed.keys.pressed(ctx, false, false), self.ed.prefs.play_shortcuts);
            return all.into_iter().filter(|a| more || a.id.starts_with("play.")).for_each(|a| self.act(a));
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
        hit.into_iter().for_each(|a| self.act(a));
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
