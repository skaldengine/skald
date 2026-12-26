use crate::{
    editor::{Cx, Editor},
    named::Named,
    theme::{self, icons},
    tree::filter::{Filter, line},
};
use egui::Ui;
use skald_edit::{Item, ObjectValues, Objects, Value};

const PARTS: [(&str, &str); 9] = [
    ("model", "Models"),
    ("character", "Characters"),
    ("sprite", "Sprites"),
    ("light", "Lights"),
    ("camera", "Cameras"),
    ("sound", "Sounds"),
    ("effect", "Effects"),
    ("body", "Moved by physics"),
    ("collider", "With a collider"),
];
const STATES: [(&str, &str); 7] = [
    ("copy", "Made from a prefab"),
    ("changed", "Other than its prefab"),
    ("off", "Switched off"),
    ("selected", "Selected"),
    ("hidden", "Hidden"),
    ("locked", "Locked"),
    ("agent", "Changed by others, not looked at yet"),
];

pub fn hits(ed: &Editor, all: &Objects, filter: &Filter) -> Vec<bool> {
    let mut shown = vec![false; all.len()];
    for i in 0..all.len() {
        if !fits(ed, all, i, filter) {
            continue;
        }
        let mut next = Some(i);
        while let Some(at) = next.filter(|at| !shown[*at]) {
            shown[at] = true;
            next = all.parent(at);
        }
    }
    shown
}
fn fits(ed: &Editor, all: &Objects, i: usize, filter: &Filter) -> bool {
    let p = &ed.docs.p;
    let values = p.object_values(all, i);
    let item = p.object_item(all, i);
    let (prefab, tags) = (all.prefab(i).unwrap_or_default(), tags(&values));
    let made = ["model", "character", "sprite", "effect", "sound"];
    let made: Vec<&str> = made.iter().filter_map(|c| main(&values, c)).collect();
    let parts: Vec<&str> = values.components().keys().map(String::as_str).collect();
    let hay = format!("{} {prefab} {} {} {}", all.path(i), made.join(" "), parts.join(" "), tags.join(" "));
    let hay = hay.to_lowercase();
    let part = |text: &str, word: &str| text.to_lowercase().contains(word);
    filter.passes(&hay, all.name(i), |key, word| match key {
        "" => hay.contains(word),
        "has" | "kind" => values.has(word) || values.get(word).is_some(),
        "tag" => tags.iter().any(|t| t == word),
        "model" => made.iter().any(|m| part(m, word)) || part(prefab, word),
        "prefab" => part(prefab, word),
        "name" => part(all.name(i), word),
        "file" => item.and_then(|i| p.sort(i.thing)).is_some_and(|s| part(s.file, word)),
        "is" => state(ed, all, i, item, &values, word),
        "by" => item.is_some_and(|i| ed.review.says(i.thing, word)),
        _ => false,
    })
}
fn state(ed: &Editor, all: &Objects, i: usize, item: Option<Item>, values: &ObjectValues, word: &str) -> bool {
    let set = |set: &std::collections::HashSet<skald_edit::ThingId>| item.is_some_and(|i| set.contains(&i.thing));
    match word {
        "copy" => all.prefab(i).is_some() && !all.is_root(i),
        "changed" => ed.docs.p.differs(all, i) || all.is_added(i),
        "off" => !values.is_active(),
        "selected" => item.is_some_and(|i| ed.select.has(i)),
        "hidden" => set(&ed.select.hidden),
        "locked" => set(&ed.select.locked),
        "agent" => item.is_some_and(|i| ed.review.has(i.thing)),
        _ => false,
    }
}
fn main<'v>(values: &'v ObjectValues, component: &str) -> Option<&'v str> {
    ["name", "image", "sound"].iter().find_map(|key| values.text(component, key))
}
pub fn made_of(values: &ObjectValues) -> Option<&str> {
    ["character", "model", "sprite", "effect", "sound"].iter().find_map(|c| main(values, c))
}
fn tags(values: &ObjectValues) -> Vec<String> {
    let all = values.own().get("tags").and_then(Value::as_array);
    all.into_iter().flatten().filter_map(|t| t.as_str().map(str::to_lowercase)).collect()
}
pub fn menu(ui: &mut Ui, cx: &mut Cx, search: &mut String) {
    let on = search.split_whitespace().any(|w| w.contains(':'));
    let icon = theme::icon(icons::FUNNEL);
    let button = ui.menu_button(if on { icon.color(theme::ACCENT) } else { icon }, |ui| {
        ui.set_min_width(210.0);
        PARTS.iter().for_each(|(word, title)| line(ui, search, &format!("has:{word}"), title, ""));
        let own = cx.ed.docs.p.components.iter().filter(|c| !c.file.is_empty()).map(|c| c.name.clone());
        let own: Vec<String> = own.collect();
        if !own.is_empty() {
            ui.menu_button("Script", |ui| {
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    own.iter().for_each(|name| line(ui, search, &format!("has:{name}"), name, ""));
                });
            });
        }
        ui.separator();
        STATES.iter().for_each(|(word, title)| line(ui, search, &format!("is:{word}"), title, ""));
        ui.separator();
        if ui.add_enabled(!search.is_empty(), egui::Button::new("Show everything")).clicked() {
            search.clear();
            ui.close();
        }
    });
    button.response.named(egui::Role::Button, "Show only some kinds of things");
    button.response.on_hover_text("Show only some objects. You can also type has:light, tag:rock, file:harbour …");
}
