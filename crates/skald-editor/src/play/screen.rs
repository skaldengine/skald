use super::Mode;
use crate::{
    action::Action,
    editor::{Cx, Editor},
    named::Named,
    packages::repair,
    paint::GAME,
    panel::{Home, Panel, PanelInfo},
    shell::Order,
    theme::{self, icons, widgets},
    viewport::{fit, loading, timeline},
};
use egui::{
    Align2, Color32, DragValue, FontId, Rect, Response, RichText, Role, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    mem::take,
};

type Size = [u32; 2];

const FREE: Size = [0; 2];
const SIZES: [(&str, Size); 5] = [
    ("Free, as large as the panel", FREE),
    ("Full HD", [1920, 1080]),
    ("HD", [1280, 720]),
    ("Small laptop", [1366, 768]),
    ("Phone", [2400, 1080]),
];
const LIMITS: std::ops::RangeInclusive<u32> = 64..=7680;

pub const PANEL: PanelInfo = PanelInfo {
    id: "game",
    title: "Game",
    icon: icons::GAME_CONTROLLER,
    help: "What the player sees, in the size of any screen",
    home: Home::Centre,
    actions: &[Action::new("play.shortcuts", "Shortcuts of the editor work while playing", "", |cx| {
        cx.ed.prefs.play_shortcuts ^= true;
    })
    .toggle(|cx| cx.ed.prefs.play_shortcuts)],
    make: || Box::new(Game::default()),
};

pub struct Screen {
    pub at: Option<usize>,
    pub size: Size,
    pub rect: Rect,
    pub front: bool,
    called: bool,
}
impl Default for Screen {
    fn default() -> Self {
        Self { at: None, size: FREE, rect: Rect::ZERO, front: false, called: false }
    }
}

impl Editor {
    pub fn view_keys(&self) -> [Option<u64>; 2] {
        let game = || {
            let mut h = DefaultHasher::new();
            (self.play.screen.size, self.play.on()).hash(&mut h);
            h.finish()
        };
        [self.look.at.map(|_| self.scene_key()), self.play.screen.at.map(|_| game())]
    }
    pub fn call_game(&mut self) {
        let s = &mut self.play.screen;
        (s.front, s.called) = (true, s.at.is_none());
        if s.called {
            self.order(Order::ShowGame);
        }
    }
    pub fn leave_game(&mut self) {
        if take(&mut self.play.screen.called) && self.look.at.is_none() {
            self.order(Order::LeaveGame);
        }
    }
    pub fn grabs(&self, cursor: bool) -> Option<usize> {
        match (self.look.flying, self.play.captured && !cursor) {
            (true, _) => self.look.at,
            (_, true) => self.play.screen.at,
            _ => None,
        }
    }
    pub(crate) fn begin_window(&mut self, window: usize) -> [bool; 2] {
        self.look.window = window;
        [&mut self.look.at, &mut self.play.screen.at].map(|at| at.take_if(|at| *at == window).is_some())
    }
    pub(crate) fn end_window(&mut self, had: [bool; 2]) {
        self.look.flying &= !had[0] || self.look.at.is_some();
        self.play.captured &= !had[1] || self.play.screen.at.is_some();
    }
    pub(crate) fn forget_windows(&mut self) {
        (self.look.at, self.play.screen.at) = (None, None);
        crate::wake::draw();
    }
}

#[derive(Default)]
struct Game {
    fit: fit::Fit,
}
impl Panel for Game {
    fn margin(&self) -> i8 {
        0
    }
    fn bar(&self, ui: &mut Ui, cx: &mut Cx) {
        let now = cx.ed.prefs.game_size;
        let menu = ui.menu_button(RichText::new(short(now)).size(12.0), |ui| sizes(ui, cx));
        menu.response.named(Role::Button, "Size of the picture").holds(&short(now));
        menu.response.on_hover_text("Size of the picture");
        let on = cx.ed.prefs.play_shortcuts;
        let tip = "Shortcuts of the editor work while playing  (off: the game gets every key)";
        if widgets::tool(ui, true, on, theme::icon(icons::KEYBOARD), tip, 28.0).clicked() {
            cx.ed.prefs.play_shortcuts = !on;
        }
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let all = ui.available_rect_before_wrap();
        ui.painter().rect_filled(all, 0.0, theme::well());
        let chosen = cx.ed.prefs.game_size;
        let rect = inside(all, chosen);
        let want = if chosen == FREE { fit::pixels(ui, rect) } else { chosen };
        let s = &mut cx.ed.play.screen;
        (s.at, s.rect) = (Some(cx.ed.look.window), rect);
        self.fit.step(ui, want, &mut s.size);
        let r = ui.interact(rect, ui.scope_id().with("picture"), Sense::click_and_drag());
        r.named(Role::Canvas, "Game");
        if loading::ui(ui, cx, all) {
            return;
        }
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(GAME, rect, uv, Color32::WHITE);
        if !cx.ed.play.on() {
            super::note::ui(ui, cx, rect);
            return;
        }
        edge(ui, cx, rect);
        let p = &mut cx.ed.play;
        p.screen.front |= r.is_pointer_button_down_on() || p.captured;
        if p.error.is_some() {
            return stopped(ui, cx, &r);
        }
        if r.clicked() && !p.captured && p.mode == Mode::Running {
            p.captured = true;
        }
        timeline::ui(ui, cx, rect);
        super::fault::ui(ui, cx, rect);
        crate::together::seats(ui, cx, rect);
    }
}

pub fn edge(ui: &Ui, cx: &Cx, rect: Rect) {
    let strong = match cx.ed.play.mode {
        Mode::Edit => return,
        Mode::Running => 0.95,
        Mode::Paused => 0.5,
    };
    let line = Stroke::new(3.0, theme::accent().gamma_multiply(strong));
    ui.painter().rect_stroke(rect, 0.0, line, StrokeKind::Inside);
}
pub fn stopped(ui: &mut Ui, cx: &mut Cx, r: &Response) {
    let Some(e) = cx.ed.play.error.clone() else { return };
    ui.painter().rect_filled(r.rect, 0.0, theme::shade(150));
    widgets::empty(ui, icons::WARNING, "The script stopped with an error. Click to see the line", &e);
    let long =
        ui.painter().layout(e.clone(), FontId::proportional(11.5), theme::faint(), (r.rect.width() - 40.0).max(60.0));
    repair::below(ui, cx, &e, r.rect, r.rect.center().y + 34.0 + long.size().y);
    if r.clicked()
        && let Some(at) = crate::console::place(&e)
    {
        cx.ed.play.captured = false;
        crate::code::go(cx, &at);
    }
}
fn inside(all: Rect, size: Size) -> Rect {
    let [w, h] = size.map(|v| v as f32);
    if size == FREE || all.width() <= 0.0 || all.height() <= 0.0 {
        return all;
    }
    let scale = (all.width() / w).min(all.height() / h);
    Align2::CENTER_CENTER.align_size_within_rect(vec2(w, h) * scale, all)
}
fn short(size: Size) -> String {
    if size == FREE { "Free".into() } else { format!("{} × {}", size[0], size[1]) }
}
fn sizes(ui: &mut Ui, cx: &mut Cx) {
    ui.set_min_width(230.0);
    let p = &mut cx.ed.prefs;
    for (name, size) in SIZES {
        let text = if size == FREE { name.to_string() } else { format!("{name}   {}", short(size)) };
        if ui.selectable_label(p.game_size == size, text).clicked() {
            p.game_size = size;
            ui.close();
        }
    }
    ui.separator();
    let own = p.game_size != FREE && SIZES.iter().all(|s| s.1 != p.game_size);
    ui.horizontal(|ui| {
        let mut use_own = ui.selectable_label(own, "Own size").clicked();
        for (axis, name) in ["Width", "Height"].into_iter().enumerate() {
            if axis > 0 {
                ui.label(RichText::new("×").font(FontId::proportional(12.0)).color(theme::weak()));
            }
            let field = ui.add(DragValue::new(&mut p.game_own[axis]).range(LIMITS));
            field.named(Role::SpinButton, name);
            use_own |= field.changed();
        }
        if use_own {
            p.game_size = p.game_own;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_size_keeps_its_shape_in_the_middle_of_the_panel() {
        let all = Rect::from_min_size(pos2(100.0, 50.0), vec2(800.0, 800.0));
        assert_eq!(inside(all, FREE), all);
        let r = inside(all, [1600, 800]);
        assert_eq!((r.size(), r.center()), (vec2(800.0, 400.0), all.center()));
        let r = inside(all, [400, 1600]);
        assert_eq!((r.size(), r.center()), (vec2(200.0, 800.0), all.center()));
    }
    #[test]
    fn a_size_says_what_it_is() {
        assert_eq!([short(FREE), short([1366, 768])], ["Free", "1366 × 768"]);
    }
}
