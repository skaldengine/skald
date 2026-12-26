mod acts;
mod beast;
mod compare;
mod doll;
mod fields;
mod gear;
mod grips;
mod head;
mod lane;
mod marks;
mod onion;
mod play;
mod pull;
mod read;
mod stage;

use crate::{
    editor::Cx,
    fuzzy,
    graph::sheet::file_name,
    inspector::{form, value::tidy},
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Rect, RichText, ScrollArea, Stroke, Ui, UiBuilder, vec2};
use read::Clip;
use serde_json::{Value, json};

pub const PANEL: PanelInfo = PanelInfo {
    id: "clips",
    title: "Animation",
    icon: icons::PERSON_ARMS_SPREAD,
    help: "Clips of a character: poses on a time line, markers for scripts, and the character that shows them",
    home: Home::Bottom,
    actions: acts::ALL,
    make: || Box::new(Panels),
};
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pick {
    pub list: &'static str,
    pub nr: usize,
}
#[derive(Default)]
pub struct Clips {
    pub file: String,
    pub name: String,
    pub pick: Option<Pick>,
    pub time: f32,
    pub playing: bool,
    pub who: String,
    pub pace: play::Pace,
    pub over: onion::Over,
    pub other: Option<compare::Other>,
    pub gear: bool,
    spot: Option<usize>,
    whole: f32,
    find: String,
    cast: head::Cast,
    beast: bool,
    doll: doll::Doll,
    pull: Option<pull::Pull>,
}
impl Clips {
    fn fresh(&self, file: &str) -> Self {
        Self { file: file.into(), pace: self.pace, over: self.over, gear: self.gear, ..Default::default() }
    }
}
fn round(t: f32) -> Value {
    tidy((t as f64 * 1e3).round() / 1e3)
}
impl crate::Editor {
    pub fn open_clips(&mut self, file: &str) -> bool {
        let Some(n) = file.strip_prefix("anims/").and_then(|f| f.strip_suffix(".toml")) else { return false };
        self.clips = self.clips.fresh(n);
        self.show.push("clips".into());
        true
    }
}
fn create_file(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let file = format!("anims/{name}.toml");
    let done = cx.ed.edit("New animation file", |p| {
        p.create(&file)?;
        p.add_table(&file, "stand", false, json!({ "key": [{ "t": 0 }] }))
    });
    if done.is_some() {
        cx.ed.open_clips(&file);
        cx.ed.clips.name = "stand".into();
    }
}
fn create(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let file = format!("anims/{}.toml", cx.ed.clips.file);
    let v = json!({ "key": [{ "t": 0 }, { "t": 0.6 }] });
    if cx.ed.edit(&format!("New animation {name}"), |p| p.add_table(&file, &name, false, v)).is_some() {
        let k = &mut cx.ed.clips;
        (k.name, k.pick, k.time) = (name, Some(Pick { list: "key", nr: 0 }), 0.0);
    }
}
fn length(cx: &Cx, c: &Clip) -> f32 {
    c.secs(c.motion().and_then(|m| Some(cx.live.as_ref()?.a.libs.clip(m).ok()?.take.len())))
}

const NARROW: f32 = 600.0;

struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        Value::Null
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        head::ui(ui, cx);
        let file = format!("anims/{}.toml", cx.ed.clips.file);
        if cx.ed.clips.file.is_empty() || cx.ed.docs.p.open(&file).is_err() {
            cx.ed.clips.file.clear();
            let more = "Choose a file above. A character says in characters/ which one it uses";
            return widgets::empty(ui, icons::PERSON_ARMS_SPREAD, "No animations are open", more);
        }
        let all = read::read(&cx.ed.docs.p, &file, cx.ed.clips.beast);
        if !all.iter().any(|c| c.name == cx.ed.clips.name) {
            cx.ed.clips.name = all.first().map(|c| c.name.clone()).unwrap_or_default();
            cx.ed.clips.pick = None;
        }
        let area = ui.available_rect_before_wrap();
        let line = Stroke::new(1.0, theme::LINE);
        let [left, mid, right] = if area.width() < NARROW {
            let (left, rest) = area.split_top_bottom_at_y(area.top() + (area.height() * 0.2).min(110.0));
            let (mid, right) = rest.split_top_bottom_at_y(rest.bottom() - rest.height() * 0.4);
            ui.painter().hline(area.x_range(), left.bottom(), line);
            ui.painter().hline(area.x_range(), right.top(), line);
            [left, mid, right]
        } else {
            let (left, rest) = area.split_left_right_at_x(area.left() + 158.0);
            let (mid, right) = rest.split_left_right_at_x(rest.right() - (rest.width() * 0.34).clamp(230.0, 420.0));
            ui.painter().vline(left.right(), area.y_range(), line);
            ui.painter().vline(right.left(), area.y_range(), line);
            [left, mid, right]
        };
        let part = |ui: &mut Ui, r: Rect, f: &mut dyn FnMut(&mut Ui)| {
            ui.scope_builder(UiBuilder::new().max_rect(r), |ui| f(ui));
        };
        part(ui, left, &mut |ui| list(ui, cx, &all));
        let name = cx.ed.clips.name.clone();
        let Some(c) = all.iter().find(|c| c.name == name) else {
            return widgets::empty(ui, icons::PERSON_ARMS_SPREAD, "This file is empty", "The plus above adds a clip");
        };
        let secs = length(cx, c);
        cx.ed.clips.whole = secs;
        let low = (lane::height(c) + 4.0).min(mid.height() * 0.6);
        let (top, bottom) = mid.split_top_bottom_at_y(mid.bottom() - low);
        part(ui, top, &mut |ui| stage::show(ui, cx, &all, c, secs));
        part(ui, bottom, &mut |ui| lane::ui(ui, cx, &all, c, secs));
        part(ui, right.shrink2(vec2(8.0, 6.0)), &mut |ui| {
            if cx.ed.clips.gear && !cx.ed.clips.who.is_empty() {
                let p = doll::ready(cx);
                ScrollArea::vertical().auto_shrink(false).id_salt("gear").show(ui, |ui| {
                    gear::fields(ui, cx, p.as_deref());
                });
            } else {
                details(ui, cx, c);
            }
        });
        play::run(ui, cx, &all, c, secs);
    }
}
fn list(ui: &mut Ui, cx: &mut Cx, all: &[Clip]) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(5.0);
        ui.set_width(ui.available_width() - 5.0);
        widgets::search(ui, &mut cx.ed.clips.find, "Search");
    });
    let q = cx.ed.clips.find.clone();
    ScrollArea::vertical().auto_shrink(false).id_salt("list").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for c in all.iter().filter(|c| fuzzy::score(&q, &c.name).is_some()) {
            let icon = if c.motion().is_some() { icons::FILM_STRIP } else { icons::PERSON_ARMS_SPREAD };
            let on = c.name == cx.ed.clips.name;
            let t = RichText::new(format!("{icon}  {}", c.name)).size(12.0);
            if ui.selectable_label(on, t).clicked() {
                let k = &mut cx.ed.clips;
                (k.name, k.pick, k.time) = (c.name.clone(), None, 0.0);
            }
        }
    });
}
fn details(ui: &mut Ui, cx: &mut Cx, c: &Clip) {
    let items = [c.thing.into()];
    let all = |p: Pick| if p.list == "key" { c.keys().len() } else { c.events().len() };
    let pick = cx.ed.clips.pick.filter(|p| p.nr < all(*p));
    ui.horizontal(|ui| {
        let title = match pick {
            Some(p) if p.list == "key" => format!("Pose {} of {}", p.nr + 1, all(p)),
            Some(p) => format!("Marker {} of {}", p.nr + 1, all(p)),
            None => c.name.clone(),
        };
        ui.label(theme::strong(title));
        let Some(p) = pick else { return };
        if widgets::mini(ui, icons::ARROW_LEFT, "Back to the clip").clicked() {
            cx.ed.clips.pick = None;
        }
        let last = p.list == "key" && all(p) < 2;
        if !last && widgets::mini(ui, icons::TRASH, "Delete").clicked() {
            cx.ed.edit("Delete a key", |q| q.unset(c.thing, &format!("{}.{}", p.list, p.nr)));
            cx.ed.clips.pick = None;
        }
    });
    ui.add_space(3.0);
    ScrollArea::vertical().auto_shrink(false).id_salt((&c.name, pick.map(|p| (p.list, p.nr)))).show(ui, |ui| {
        let fields = match pick {
            Some(p) if p.list == "key" => fields::pose(c, p.nr),
            Some(p) => fields::event(p.nr),
            None => fields::clip(c),
        };
        if fields.iter().all(|f| f.section.is_empty()) {
            fields.iter().for_each(|f| form::row(ui, cx, &items, f));
        } else {
            form::show(ui, cx, &items, &fields, "");
        }
        if pick.is_none() {
            ui.add_space(8.0);
            let t = "Drag the character to change the pose at this moment. Click a diamond for its numbers, double click a \
                     line to add one, right click the markers for their usual names";
            ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
        }
    });
}
