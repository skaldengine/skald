mod assets;
mod create;
mod deeds;
mod files;
mod layouts;
mod looks;
mod news;
mod objects;
mod own;
mod packages;
mod panels;
mod playing;
mod projects;
mod raster;
mod search;
mod shaders;
mod small;
mod story;
mod together;
mod typing;

use raster::Raster;
use skald_edit::Item;
use skald_editor::{
    Editor, Shell,
    egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, ViewportId, vec2},
    keys::Chord,
};
use std::path::Path;

struct Hand {
    shell: Shell,
    win: usize,
    raster: Raster,
    size: [u32; 2],
    scale: f32,
    time: f64,
    events: Vec<Event>,
}
impl Hand {
    fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let mut ed = Editor::new(skald_core::files::Workspace::shared(&root, &root), "lab");
        ed.docs.apart();
        ed.docs.open("editor").unwrap();
        Self::with(ed)
    }
    fn with(mut ed: Editor) -> Self {
        ed.review = Default::default();
        let size = [1920, 1080];
        let mut h = Self {
            shell: Shell::new(ed, true),
            win: 0,
            raster: Raster::default(),
            size,
            scale: 1.0,
            time: 0.0,
            events: vec![],
        };
        h.frames(8);
        h
    }
    fn frames(&mut self, n: u32) {
        for _ in 0..n {
            self.frame(false);
        }
    }
    fn frame(&mut self, picture: bool) -> Vec<u8> {
        self.time += 1.0 / 60.0;
        let all = Rect::from_min_size(Pos2::ZERO, vec2(self.size[0] as f32, self.size[1] as f32) / self.scale);
        let events = std::mem::take(&mut self.events);
        let mut raw = RawInput { screen_rect: Some(all), time: Some(self.time), events, ..Default::default() };
        raw.viewports.get_mut(&ViewportId::ROOT).unwrap().native_pixels_per_point = Some(self.scale);
        let s = self.shell.frame(self.win, raw, self.size, None);
        if self.win == 0 {
            self.raster.learn(&s.drawing);
        }
        if picture { self.raster.draw(&s.drawing) } else { vec![] }
    }
    fn at(&self, t: &str) -> Pos2 {
        self.shell.find_text(t).unwrap_or_else(|| panic!("'{t}' is not visible")).center()
    }
    fn click(&mut self, t: &str) {
        self.click_at(self.at(t), PointerButton::Primary);
    }
    fn click_at(&mut self, pos: Pos2, button: PointerButton) {
        self.time += 0.5;
        self.events.push(Event::PointerMoved(pos));
        self.frames(2);
        for pressed in [true, false] {
            self.events.push(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
            self.frames(1);
        }
        self.frames(3);
    }
    fn double(&mut self, pos: Pos2) {
        self.click_at(pos, PointerButton::Primary);
        self.time -= 0.45;
        self.click_at(pos, PointerButton::Primary);
    }
    fn drag(&mut self, from: Pos2, by: Vec2) {
        self.events.push(Event::PointerMoved(from));
        self.frames(2);
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        self.events.push(Event::PointerButton { pos: from, button, pressed: true, modifiers });
        self.frames(1);
        for i in 1..12 {
            self.events.push(Event::PointerMoved(from + by * (i as f32 / 11.0)));
            self.frames(1);
        }
        self.picture("sliders");
        self.events.push(Event::PointerButton { pos: from + by, button, pressed: false, modifiers });
        self.frames(3);
    }
    fn key(&mut self, k: &str) {
        let c = Chord::parse(k).unwrap();
        self.events.push(Event::ModifiersChanged(c.mods));
        for pressed in [true, false] {
            let (key, modifiers) = (c.key, c.mods);
            self.events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
            self.frames(1);
        }
        self.events.push(Event::ModifiersChanged(Modifiers::NONE));
        self.frames(2);
    }
    fn write(&mut self, t: &str) {
        self.events.push(Event::Text(t.into()));
        self.frames(3);
    }
    fn picture(&mut self, name: &str) {
        let Some(dir) = std::env::var_os("SKALD_PICTURES") else { return };
        let px = self.frame(true);
        let p = Path::new(&dir).join(format!("{name}.png"));
        image::save_buffer(p, &px, self.size[0], self.size[1], image::ColorType::Rgba8).unwrap();
    }
    fn named(&mut self, n: &str) -> Option<Item> {
        self.shell.ed.docs.list().iter().find(|i| i.name == n).map(|i| i.id.into())
    }
}

#[test]
fn a_click_in_the_outline_selects_and_undo_brings_things_back() {
    let mut h = Hand::new();
    h.click("pedestal");
    let it = h.named("pedestal").unwrap();
    assert_eq!(h.shell.ed.select.items(), [it]);
    h.picture("selection");
    h.key("Delete");
    assert!(h.named("pedestal").is_none());
    h.key("Ctrl+Z");
    assert!(h.named("pedestal").is_some());
    h.click("pedestal");
    h.key("Ctrl+D");
    assert!(h.named("pedestal_2").is_some());
}
#[test]
fn a_field_is_one_step_however_long_it_is_dragged() {
    let mut h = Hand::new();
    h.click("crystal");
    let (it, before) = (h.named("crystal").unwrap(), h.shell.ed.docs.p.steps().1);
    let from = h.at("Glow") + vec2(150.0, 0.0);
    h.drag(from, vec2(55.0, 0.0));
    let glow = |h: &Hand| h.shell.ed.docs.p.value(it, "glow").and_then(|v| v.as_f64()).unwrap();
    assert!(glow(&h) > 3.0, "{}", glow(&h));
    assert_eq!(h.shell.ed.docs.p.steps().1, before + 1);
    h.click_at(from, PointerButton::Primary);
    h.write("2,5");
    h.key("Enter");
    assert_eq!(glow(&h), 2.5);
    h.key("Ctrl+Z");
    h.key("Ctrl+Z");
    assert_eq!(glow(&h), 0.8);
}
#[test]
fn the_palette_finds_commands() {
    let mut h = Hand::new();
    h.key("Ctrl+K");
    h.picture("palette");
    h.write("rotate");
    h.key("Enter");
    assert_eq!(format!("{:?}", h.shell.ed.look.tool), "Rotate");
}
#[test]
fn every_panel_opens() {
    let mut h = Hand::new();
    for p in skald_editor::panel::PANELS {
        h.shell.ed.show.push(p.id.into());
        h.frames(6);
        h.at(p.title);
        h.picture(&format!("area_{}", p.id));
    }
}
#[test]
fn a_dense_screen_stays_readable() {
    let mut h = Hand::new();
    (h.size, h.scale) = ([2560, 1440], 1.5);
    h.frames(4);
    h.click("crystal");
    h.picture("fine");
}
#[test]
fn menus_open() {
    let mut h = Hand::new();
    h.click("Edit");
    h.picture("menu");
    h.at("Duplicate");
    h.key("Escape");
    h.click_at(h.at("column"), PointerButton::Secondary);
    h.picture("right_click");
    h.at("Lock against clicks");
}
