mod canvas;
mod carry;
mod clip;
mod deeds;
mod does;
mod field;
mod fields;
mod free;
mod grip;
mod head;
mod look;
mod near;
mod paint;
mod replay;
mod samples;
mod shapes;
mod shot;
mod tongue;
mod tree;
mod trial;

pub use look::missing;

use crate::{
    action::Action,
    buttons::{Button, Context},
    editor::Cx,
    flat2d::table::View,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Rect, Stroke, Ui, UiBuilder, vec2};
use shot::{Shot, Shown};
use skald_screen::{Block, Screen, Size};
use std::sync::Arc;
use tongue::{Tongue, Voices};

pub const PANELS: &[&PanelInfo] = &[&PANEL];
const PANEL: PanelInfo = PanelInfo {
    id: "screens",
    title: "Screens",
    icon: icons::APP_WINDOW,
    help: "Menus and displays of the game: their picture, their blocks and what each block says and does",
    home: Home::Hidden,
    actions: ACTIONS,
    make: || Box::new(Window),
};
const ACTIONS: &[Action] = &[
    Action::new("screens.new", "New screen …", "", |cx| deeds::ask_new(cx, "empty"))
        .icon(icons::APP_WINDOW)
        .menu("Create"),
    Action::new("screens.cut", "Cut block", "", clip::cut).icon(icons::SCISSORS).when(clip::may_go),
    Action::new("screens.copy", "Copy block", "", clip::copy).icon(icons::COPY).when(clip::has),
    Action::new("screens.paste", "Paste block", "", clip::paste).icon(icons::CLIPBOARD).when(clip::is_open),
    Action::new("screens.rename", "Rename block …", "", deeds::ask_name).icon(icons::TEXTBOX).when(clip::has),
];
pub const BUTTONS: &[Button] = &[
    Button::new("screens.cut", "Cut block").keys(&[(Context::Menus, "Ctrl+X")]),
    Button::new("screens.copy", "Copy block").keys(&[(Context::Menus, "Ctrl+C")]),
    Button::new("screens.paste", "Paste block").keys(&[(Context::Menus, "Ctrl+V")]),
    Button::new("screens.rename", "Rename block …").keys(&[(Context::Menus, "F2")]),
    Button::new("object.set", "Place block freely")
        .id("screens.free")
        .icon(icons::ARROWS_OUT_CARDINAL)
        .fill(free::leave),
    Button::new("object.set", "Put block back into its row")
        .id("screens.back")
        .icon(icons::ARROW_U_UP_LEFT)
        .fill(free::back),
    Button::new("object.delete", "Delete block")
        .id("screens.delete")
        .icon(icons::TRASH)
        .keys(&[(Context::Menus, "Delete")])
        .fill(deeds::picked),
    Button::new("object.copy", "Duplicate block")
        .id("screens.twice")
        .icon(icons::COPY_SIMPLE)
        .keys(&[(Context::Menus, "Ctrl+D")])
        .fill(deeds::picked),
    Button::new("object.move", "Move block forward")
        .id("screens.earlier")
        .icon(icons::ARROW_UP)
        .keys(&[(Context::Menus, "Alt+ArrowUp")])
        .fill(|cx| deeds::beside(cx, false)),
    Button::new("object.move", "Move block back")
        .id("screens.later")
        .icon(icons::ARROW_DOWN)
        .keys(&[(Context::Menus, "Alt+ArrowDown")])
        .fill(|cx| deeds::beside(cx, true)),
];

pub struct Screens {
    file: String,
    like: &'static str,
    pick: Option<String>,
    next: Option<Option<String>>,
    size: [u32; 2],
    bright: bool,
    text: u32,
    tongue: Tongue,
    voices: Voices,
    trying: bool,
    find: String,
    view: View,
    near: near::Near,
    shot: Shot,
    seen: Option<Arc<Screen>>,
    grip: Option<grip::Grip>,
    hint: Option<String>,
}
impl Default for Screens {
    fn default() -> Self {
        Self {
            file: String::new(),
            like: "empty",
            pick: None,
            next: None,
            size: head::SIZES[0].1,
            bright: false,
            text: 100,
            tongue: Tongue::Own,
            voices: Voices::default(),
            trying: false,
            find: String::new(),
            view: View::default(),
            near: near::Near::default(),
            shot: Shot::default(),
            seen: None,
            grip: None,
            hint: None,
        }
    }
}
impl Screens {
    fn picked(&self) -> Option<&Block> {
        let s = self.seen.as_ref()?;
        s.find(self.pick.as_deref()?).map(|i| &s.blocks[i])
    }
    fn go(&mut self, name: Option<String>) {
        self.next = Some(name);
    }
    fn follow(&mut self, new: &Arc<Screen>) {
        let Some(old) = self.seen.replace(new.clone()).filter(|old| !Arc::ptr_eq(old, new)) else { return };
        if old.file != new.file || self.pick.is_none() {
            return;
        }
        let fresh = new.blocks.iter().find(|b| old.find(&b.name).is_none());
        if let Some(b) = fresh.filter(|_| new.blocks.len() > old.blocks.len()) {
            self.pick = Some(b.name.clone());
        }
        while let Some(name) = self.pick.take_if(|n| new.find(n).is_none()) {
            self.pick = name.rsplit_once('/').map(|n| n.0.to_string());
        }
    }
}
impl crate::Editor {
    pub fn open_screen(&mut self, file: &str) -> bool {
        if !file.starts_with("screens/") || !file.ends_with(".toml") {
            return false;
        }
        let s = &mut self.screens;
        if s.file != file {
            (s.file, s.pick, s.next, s.view) = (file.into(), None, None, View::default());
            (s.seen, s.grip, s.hint) = (None, None, None);
            s.near.again();
        }
        self.show.push(PANEL.id.into());
        true
    }
}

struct Window;
impl Panel for Window {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(name) = cx.ed.screens.next.take() {
            cx.ed.screens.pick = name;
        }
        head::ui(ui, cx);
        let file = cx.ed.screens.file.clone();
        if file.is_empty() {
            let more = "Choose one above, or make a new one: a menu, a health bar, a dialogue";
            return widgets::empty(ui, icons::APP_WINDOW, "No screen is open", more);
        }
        let screen = match cx.ed.screens.shot.screen(&mut cx.ed.docs.p, &file) {
            Ok(s) => s,
            Err(e) => return widgets::empty(ui, icons::WARNING, "This screen cannot be read", &e),
        };
        cx.ed.screens.follow(&screen);
        let area = ui.available_rect_before_wrap();
        let (left, rest) = area.split_left_right_at_x(area.left() + (area.width() * 0.22).clamp(130.0, 240.0));
        let (mid, right) = rest.split_left_right_at_x(rest.right() - (rest.width() * 0.36).clamp(240.0, 330.0));
        let line = Stroke::new(1.0, theme::line());
        ui.painter().vline(left.right(), area.y_range(), line);
        ui.painter().vline(right.left(), area.y_range(), line);
        let part = |ui: &mut Ui, r: Rect, f: &mut dyn FnMut(&mut Ui)| {
            ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
                ui.set_clip_rect(r.intersect(ui.clip_rect()));
                f(ui);
            });
        };
        part(ui, left, &mut |ui| tree::ui(ui, cx, &screen));
        part(ui, mid, &mut |ui| match laid(cx, &screen) {
            Ok(s) => canvas::ui(ui, cx, &s),
            Err(e) => widgets::empty(ui, icons::WARNING, "This screen cannot be drawn", &e),
        });
        part(ui, right.shrink2(vec2(8.0, 6.0)), &mut |ui| fields::ui(ui, cx, &screen));
        if cx.ed.screens.next.is_some() {
            ui.ctx().request_repaint();
        }
    }
}
fn laid(cx: &mut Cx, s: &Arc<Screen>) -> Result<Arc<Shown>, String> {
    let Some(live) = &cx.live else { return Err("The game is still loading".into()) };
    let own = &mut cx.ed.screens;
    let voice = own.voices.of(live.a, &own.tongue)?;
    let size = Size { text: own.text.into(), ..Size::new(own.size[0], own.size[1]) };
    let trial = own.trying && trial::is_deaf(s);
    own.shot.lay(live.a, s, voice, size, trial)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(names: &[&str]) -> Arc<Screen> {
        let block = |n: &&str| format!("[[block]]\nname = \"{n}\"\nkind = \"column\"\n");
        let text: String = names.iter().map(block).collect();
        Arc::new(skald_screen::read("screens/a.toml", &text).unwrap())
    }
    #[test]
    fn what_is_chosen_follows_a_change() {
        let mut s = Screens { pick: Some("a/b/c".into()), ..Default::default() };
        s.follow(&screen(&["a", "a/b", "a/b/c"]));
        s.follow(&screen(&["a", "a/b", "a/b/c", "a/b/c_2"]));
        assert_eq!(s.pick.as_deref(), Some("a/b/c_2"));
        s.follow(&screen(&["a", "a/b"]));
        assert_eq!(s.pick.as_deref(), Some("a/b"));
        assert_eq!(s.picked().map(|b| b.name.as_str()), Some("a/b"));
        s.follow(&screen(&["z"]));
        assert_eq!(s.pick, None);
    }
}
