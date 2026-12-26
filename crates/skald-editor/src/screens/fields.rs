use super::{deeds, head, look};
use crate::{
    editor::Cx,
    fuzzy,
    inspector::{form::Change, text, value},
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{Align, Layout, RichText, ScrollArea, Sense, Ui, vec2};
use skald_edit::{Value, json};
use skald_screen::{Block, Is, Key, SCREEN, Screen, What, keys};

const GROUPS: &[(&str, &str, &[&str])] = &[
    (
        "Content",
        icons::TEXT_T,
        &["text", "key", "style", "icon", "image", "uv", "action", "value", "each", "flow", "cols", "draw", "make"],
    ),
    ("Behaviour", icons::CURSOR_CLICK, &["on", "first", "disabled", "when", "hidden", "more", "other"]),
    ("Size and place", icons::FRAME_CORNERS, &["w", "h", "at", "valign", "left", "top", "min_w", "max_w"]),
    ("Children", icons::ROWS, &["pad", "gap", "align", "justify", "clip", "quiet", "follow"]),
    ("Look", icons::PAINT_BRUSH, &["box", "fill", "color", "line", "edge", "radius", "back", "slice", "tint", "alpha"]),
];
const MORE: &str = "More";
const SAMPLES: &str = "Sample values";
const PREVIEW: &str = "preview.";
const OPEN: usize = 3;

struct Row {
    key: String,
    is: Is,
    help: &'static str,
    own: Option<Value>,
    usual: Option<Value>,
}
fn plain(v: Option<toml::Value>) -> Option<Value> {
    v.and_then(|v| serde_json::to_value(v).ok())
}
fn rows(all: Vec<&'static Key>, own: &toml::Table, usual: &dyn Fn(&str) -> Option<toml::Value>) -> Vec<Row> {
    let mut out = vec![];
    for k in all {
        if let Is::Table(inner) = k.is {
            let table = own.get(k.name).and_then(|v| v.as_table());
            out.extend(inner.iter().map(|i| Row {
                key: format!("{}.{}", k.name, i.name),
                is: i.is,
                help: i.help,
                own: plain(table.and_then(|t| t.get(i.name)).cloned()),
                usual: plain(i.default()),
            }));
            continue;
        }
        let own = plain(own.get(k.name).cloned());
        out.push(Row { key: k.name.into(), is: k.is, help: k.help, own, usual: plain(usual(k.name)) });
    }
    out
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Screen) {
    let block = cx.ed.screens.picked().cloned();
    ui.push_id(block.as_ref().map(|b| b.name.clone()), |ui| {
        ui.named(egui::Role::Group, "Keys");
        match block {
            Some(b) => of_block(ui, cx, &b),
            None => of_screen(ui, cx, s),
        }
    });
}
fn title(ui: &mut Ui, sign: &str, name: &str, help: &str) {
    ui.horizontal(|ui| {
        ui.label(theme::icon(sign).color(theme::ACCENT));
        ui.label(theme::strong(name).size(13.5).color(theme::BRIGHT));
    });
    ui.label(RichText::new(help).size(11.5).color(theme::WEAK));
    ui.add_space(4.0);
}
fn of_screen(ui: &mut Ui, cx: &mut Cx, s: &Screen) {
    title(ui, icons::MONITOR, "Screen", "Where it stands, and whether it takes the keys");
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        for r in rows(SCREEN.iter().collect(), &s.head, &|k| skald_screen::screen_key(k)?.default()) {
            row(ui, cx, "/", &r);
        }
        let all = s.samples(true);
        if all.is_empty() {
            return;
        }
        ui.add_space(6.0);
        if widgets::section(ui, SAMPLES, icons::DATABASE, true, |_| {}) {
            for (name, value) in &all {
                row(ui, cx, "/", &sample(s, name, value));
            }
        }
    });
}
fn sample(s: &Screen, name: &str, value: &toml::Value) -> Row {
    let is = if value.is_bool() { Is::Flag } else { Is::Number };
    let own = s.preview.as_ref().and_then(|p| p.get(name)).cloned();
    let help = "What the script would give. Only the editor and the tests use it";
    Row { key: format!("{PREVIEW}{name}"), is, help, own: plain(own), usual: plain(Some(value.clone())) }
}
fn of_block(ui: &mut Ui, cx: &mut Cx, b: &Block) {
    title(ui, head::sign(b.kind), head::title(b.kind), b.kind.help());
    line(ui, "name", "What scripts and the keyboard know it by", false, |ui| {
        if let Some(new) = text::line(ui, b.last(), true) {
            deeds::rename(cx, &new);
        }
        false
    });
    let mut find = std::mem::take(&mut cx.ed.screens.find);
    widgets::search(ui, &mut find, "Search the keys");
    ui.add_space(4.0);
    let all = rows(keys(b.kind), &b.values, &|k| skald_screen::default(b.kind, k));
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        if !find.is_empty() {
            for r in all.iter().filter(|r| fuzzy::score(&find, &r.key).is_some() || r.help.contains(&find)) {
                row(ui, cx, &b.name, r);
            }
            return;
        }
        let group = |r: &Row| GROUPS.iter().position(|g| g.2.contains(&r.key.as_str())).unwrap_or(GROUPS.len());
        let names = GROUPS.iter().map(|g| (g.0, g.1)).chain([(MORE, icons::DOTS_THREE_OUTLINE)]);
        for (nr, (name, sign)) in names.enumerate() {
            let mut mine: Vec<&Row> = all.iter().filter(|r| group(r) == nr).collect();
            if mine.is_empty() {
                continue;
            }
            if let Some(g) = GROUPS.get(nr) {
                mine.sort_by_key(|r| g.2.iter().position(|k| *k == r.key));
            }
            let set = mine.iter().filter(|r| r.own.is_some()).count();
            let open = widgets::section(ui, name, sign, nr < OPEN, |ui| {
                if set > 0 {
                    ui.label(RichText::new(set.to_string()).size(11.0).color(theme::FAINT));
                }
            });
            if open {
                mine.into_iter().for_each(|r| row(ui, cx, &b.name, r));
            }
            ui.add_space(3.0);
        }
    });
    cx.ed.screens.find = find;
}
fn line(ui: &mut Ui, name: &str, help: &str, own: bool, f: impl FnOnce(&mut Ui) -> bool) -> bool {
    let mut back = false;
    ui.push_id(name, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let wide = ui.available_width();
            let ink = if own { theme::BRIGHT } else { theme::WEAK };
            let shown = widgets::cut(ui, name, 12.0, ink, wide * 0.36);
            let (r, a) = ui.allocate_exact_size(vec2(wide * 0.36, theme::ROW), Sense::hover());
            let at = egui::pos2(r.left(), r.center().y - shown.size().y / 2.0);
            ui.painter().galley(at, shown, ink);
            a.says(name);
            a.on_hover_text(help);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if own {
                    let tip = format!("Reset {name}  (back to the default)");
                    back = widgets::mini(ui, icons::ARROW_COUNTER_CLOCKWISE, &tip).clicked();
                } else {
                    ui.add_space(30.0);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.name_inputs(name, f));
            });
        });
    });
    back
}
fn row(ui: &mut Ui, cx: &mut Cx, what: &str, r: &Row) {
    let mut new: Option<Value> = None;
    let name = r.key.strip_prefix(PREVIEW);
    let back = line(ui, name.unwrap_or(&r.key), r.help, r.own.is_some() && name.is_none(), |ui| {
        new = field(ui, cx, r);
        new.is_some()
    });
    match new {
        Some(Value::Null) => deeds::set(cx, what, &r.key, None),
        Some(v) => deeds::set(cx, what, &r.key, Some(v)),
        None if back => deeds::set(cx, what, &r.key, None),
        None => {}
    }
}
fn all(c: Change) -> Value {
    match c {
        Change::All(v) => v,
        Change::Each(v) => v.into_iter().next().unwrap_or_default(),
    }
}
fn field(ui: &mut Ui, cx: &mut Cx, r: &Row) -> Option<Value> {
    let now = r.own.as_ref().or(r.usual.as_ref());
    let bound = now.and_then(Value::as_str).is_some_and(|t| t.contains('{'));
    match r.is {
        Is::Flag if !bound => {
            toggle(ui, r.key.strip_prefix(PREVIEW).unwrap_or(&r.key), now.and_then(Value::as_bool).unwrap_or(false))
        }
        Is::Word(words) if !bound => pick(ui, words.to_vec(), r),
        Is::Name(what) if !bound => names(ui, cx, what, r),
        Is::Color => color(ui, cx, r),
        Is::Text | Is::Phrase => {
            let old = now.and_then(Value::as_str).unwrap_or_default();
            text::long(ui, old, true).map(|t| json!(t))
        }
        _ => {
            let old = written(now);
            text::line(ui, &old, true).map(|t| read(&t))
        }
    }
}
fn written(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(t)) => t.clone(),
        Some(v) => v.to_string(),
    }
}
fn read(t: &str) -> Value {
    let list =
        || t.split([',', ' ']).filter(|p| !p.is_empty()).map(|p| p.parse::<f64>().ok()).collect::<Option<Vec<_>>>();
    match t.trim() {
        "" => Value::Null,
        t if t.contains([',', ' ']) && !t.starts_with(['[', '{']) => {
            list().map_or_else(|| json!(t), |all| all.into_iter().map(value::tidy).collect::<Vec<_>>().into())
        }
        t => value::typed(t),
    }
}
fn toggle(ui: &mut Ui, name: &str, on: bool) -> Option<Value> {
    let mut now = on;
    let r = ui.checkbox(&mut now, "");
    r.named(egui::Role::CheckBox, name).on(now);
    r.changed().then(|| json!(now))
}
fn pick(ui: &mut Ui, mut words: Vec<&str>, r: &Row) -> Option<Value> {
    let now = r.own.as_ref().or(r.usual.as_ref()).and_then(Value::as_str).unwrap_or_default().to_string();
    words.insert(0, "");
    let new = all(value::choice(ui, &words, &now, true)?);
    Some(if new == "" { Value::Null } else { new })
}
fn names(ui: &mut Ui, cx: &Cx, what: What, r: &Row) -> Option<Value> {
    match &cx.live {
        Some(live) => pick(ui, look::names(live.a, what), r),
        None => text::line(ui, &written(r.own.as_ref()), true).map(|t| read(&t)),
    }
}
fn color(ui: &mut Ui, cx: &Cx, r: &Row) -> Option<Value> {
    let now = r.own.as_ref().or(r.usual.as_ref());
    let mut new = None;
    if let Some(live) = &cx.live {
        let known = &live.a.kit.desc.color;
        let seen = now.and_then(|v| shade(known, v)).unwrap_or(egui::Color32::TRANSPARENT);
        let menu = ui.menu_button(RichText::new(icons::PALETTE).color(theme::BRIGHT).background_color(seen), |ui| {
            for (name, c) in known {
                let sign = RichText::new(icons::SQUARE).color(theme::BRIGHT).background_color(ink(*c));
                ui.horizontal(|ui| {
                    ui.label(sign);
                    if ui.button(name.as_str()).clicked() {
                        new = Some(json!(name));
                        ui.close();
                    }
                });
            }
        });
        menu.response.named(egui::Role::ColorWell, "Colors of the game");
    }
    new.or(text::line(ui, &written(now), true).map(|t| if t.contains([',', '[']) { read(&t) } else { word(&t) }))
}
fn word(t: &str) -> Value {
    if t.trim().is_empty() { Value::Null } else { json!(t.trim()) }
}
fn ink(c: [f32; 4]) -> egui::Color32 {
    let [r, g, b, a] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}
fn shade(all: &std::collections::BTreeMap<String, [f32; 4]>, v: &Value) -> Option<egui::Color32> {
    let Some(t) = v.as_str() else { return super::replay::ink(v).map(ink) };
    let (name, share) = t.split_once(' ').unwrap_or((t, "1"));
    let mut c = *all.get(name)?;
    c[3] *= share.parse::<f32>().unwrap_or(1.0);
    Some(ink(c))
}

#[test]
fn what_is_typed_becomes_a_value() {
    assert_eq!(read("40"), json!(40));
    assert_eq!(read("8, 12"), json!([8, 12]));
    assert_eq!(read("50%"), json!("50%"));
    assert_eq!(read("{coins}"), json!("{coins}"));
    assert_eq!(read("{coins} of {all}"), json!("{coins} of {all}"));
    assert_eq!((read(" "), word("accent 0.5")), (Value::Null, json!("accent 0.5")));
}
