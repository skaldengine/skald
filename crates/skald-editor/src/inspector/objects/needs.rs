use super::{change, forms::Line, list, sheet::Sheet};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, ROW, icons, widgets},
};
use egui::{
    Button, Id, Key, PopupCloseBehavior, RichText, Role, ScrollArea, TextEdit, Ui,
    containers::menu::{MenuButton, MenuConfig},
    vec2,
};
use skald_edit::{Value, json};
use std::sync::Arc;

const LISTS: [&str; 4] = ["door.needs", "clip.needs", "hurt.needs", "mover.needs"];
const GIVE: [&str; 3] = ["switch", "trigger", "door"];

#[derive(PartialEq, Debug)]
struct Known {
    things: Vec<String>,
    own: Vec<String>,
    said: Vec<String>,
}
impl Known {
    fn read(cx: &Cx, sheet: &Sheet) -> Self {
        let (p, all, from) = (&cx.ed.docs.p, &sheet.all, sheet.at[0]);
        let gives = |i: &usize| {
            let values = p.object_values(all, *i);
            GIVE.iter().any(|w| values.has(w))
        };
        let others = (0..all.len()).filter(|i| !sheet.at.contains(i) && all.is_named(*i));
        let own = p.scene_signals(&cx.ed.docs.scene);
        let mut said = p.script_signals(&cx.ed.docs.scene);
        said.retain(|n| !own.contains(n));
        Self { things: others.filter(gives).map(|i| all.word(from, i)).collect(), own, said }
    }
    fn has(&self, name: &str) -> bool {
        [&self.things, &self.own, &self.said].iter().any(|l| l.iter().any(|n| n == name))
    }
}
fn known(ui: &Ui, cx: &Cx, sheet: &Sheet) -> Arc<Known> {
    type Kept = (u64, Vec<usize>, Arc<Known>);
    let (id, stamp) = (Id::unique("what a door can need"), cx.ed.docs.stamp());
    let old =
        ui.data(|d| d.get_temp::<Kept>(id)).filter(|k| (k.0 == stamp || cx.ed.docs.p.is_open()) && k.1 == sheet.at);
    if let Some(old) = old {
        return old.2;
    }
    let new = Arc::new(Known::read(cx, sheet));
    ui.data_mut(|d| d.insert_temp::<Kept>(id, (stamp, sheet.at.clone(), new.clone())));
    new
}

pub fn is(path: &str) -> bool {
    LISTS.contains(&path)
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, line: &Line, now: &Value, same: bool) -> Option<Value> {
    let words = now.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from));
    let have: Vec<String> = words.collect();
    let known = known(ui, cx, sheet);
    let is_there = |n: &str| known.has(n) || sheet.all.named(sheet.at[0], n).is_some();
    let lost = have.iter().find(|n| !is_there(n)).filter(|_| same && !sheet.all.is_prefab());
    let (mut out, mut fresh) = (None, None);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.spacing_mut().button_padding.x = 4.0;
        let w = ui.available_width() - if lost.is_some() { 47.0 } else { 25.0 };
        ui.allocate_ui(vec2(w, ROW), |ui| out = list::ui(ui, now, same));
        if let Some(name) = lost {
            let mark = Button::new(RichText::new(icons::WARNING).size(12.5).color(theme::bad())).frame(false);
            let mark = ui.add(mark);
            mark.named(Role::Button, &format!("Make '{name}' a signal"));
            let tip = format!("Nothing is called '{name}'. A click makes it a signal of this scene");
            if mark.on_hover_text(tip).clicked() {
                fresh = Some(name.clone());
            }
        }
        let stay = MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        let (button, _) = MenuButton::new(RichText::new(icons::CARET_DOWN).size(12.0)).config(stay).ui(ui, |ui| {
            ui.set_width(250.0);
            choose(ui, cx, &known, &have, &mut out);
            fresh = fresh.take().or_else(|| new_one(ui));
        });
        button.named(Role::Button, "Switches and signals");
        button.on_hover_text("Choose the switches and signals of the scene, or make a new signal");
    });
    let Some(name) = fresh else { return out };
    let mut all = have;
    if !all.contains(&name) {
        all.push(name.clone());
    }
    let scene = cx.ed.docs.scene.clone();
    cx.ed.edit(&format!("New signal {name}"), |p| {
        if !known.has(&name) {
            p.add_signal(&scene, &name)?;
        }
        change::put(p, &sheet.items, &line.path, json!(all), false)
    });
    None
}
fn choose(ui: &mut Ui, cx: &mut Cx, known: &Known, have: &[String], out: &mut Option<Value>) {
    let mut one = |ui: &mut Ui, name: &str| {
        let mut on = have.iter().any(|n| n == name);
        if ui.checkbox(&mut on, name).changed() {
            let rest = have.iter().filter(|n| *n != name).cloned();
            *out = Some(rest.chain(on.then(|| name.to_string())).collect());
        }
    };
    ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
        title(ui, "Switches, triggers and doors");
        known.things.iter().for_each(|n| one(ui, n));
        if known.things.is_empty() {
            note(ui, "This scene has none");
        }
        title(ui, "Signals");
        for name in &known.own {
            ui.horizontal(|ui| {
                one(ui, name);
                let right = egui::Layout::right_to_left(egui::Align::Center);
                let gone = ui.with_layout(right, |ui| widgets::mini(ui, icons::TRASH, "Remove the signal").clicked());
                if gone.inner {
                    let scene = cx.ed.docs.scene.clone();
                    cx.ed.edit(&format!("Remove the signal {name}"), |p| p.drop_signal(&scene, name));
                }
            });
        }
        known.said.iter().for_each(|n| one(ui, n));
        if known.own.is_empty() && known.said.is_empty() {
            note(ui, "A switch that only a script turns");
        }
    });
}
fn new_one(ui: &mut Ui) -> Option<String> {
    let id = ui.scope_id().with("new signal");
    let mut text: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut made = false;
    ui.separator();
    ui.horizontal(|ui| {
        let wide = ui.available_width() - 104.0;
        let field = ui.add(TextEdit::singleline(&mut text).hint_text("its name").desired_width(wide));
        field.named(Role::TextInput, "Name of the new signal");
        made = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let label = RichText::new(format!("{}  New signal", icons::PLUS)).size(12.0);
        if ui.button(label).on_hover_text("It is off when the scene begins. A script turns it on").clicked() {
            made = true;
            if text.trim().is_empty() {
                field.request_focus();
            }
        }
    });
    let name = text.trim().replace(char::is_whitespace, "_");
    if !made || name.is_empty() {
        ui.data_mut(|d| d.insert_temp(id, text));
        return None;
    }
    ui.data_mut(|d| d.remove::<String>(id));
    note(ui, &format!("signal(\"{name}\", true) in a script turns it on"));
    Some(name)
}
fn title(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(theme::strong(text).size(11.5).color(theme::weak()));
}
fn note(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(theme::faint()));
}
