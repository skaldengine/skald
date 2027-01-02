use super::{does, fields::Row, look};
use crate::{
    editor::Cx,
    inspector::{form::Change, text, value},
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{RichText, Ui};
use skald_edit::{Value, json};
use skald_screen::{Is, What};

fn all(c: Change) -> Value {
    match c {
        Change::All(v) => v,
        Change::Each(v) => v.into_iter().next().unwrap_or_default(),
    }
}
fn from_script(ui: &mut Ui, name: &str) -> Option<Option<Value>> {
    let id = ui.scope_id().with("from the script");
    let mut on = ui.data(|d| d.get_temp(id)).unwrap_or(false);
    let sign = theme::icon(icons::BRACKETS_CURLY).color(if on { theme::accent() } else { theme::faint() });
    let tip = format!("Take {name} from the script  (write a name in braces, such as {{poor}})");
    if widgets::tool(ui, true, on, sign, &tip, 22.0).clicked() {
        on = !on;
        ui.data_mut(|d| d.insert_temp(id, on));
    }
    if !on {
        return None;
    }
    let new = text::line(ui, "", true).map(|t| read(&t));
    if new.is_some() {
        ui.data_mut(|d| d.remove::<bool>(id));
    }
    Some(new)
}
pub fn field(ui: &mut Ui, cx: &mut Cx, what: &str, name: &str, r: &Row) -> Option<Value> {
    let now = r.own.as_ref().or(r.usual.as_ref());
    let bound = now.and_then(Value::as_str).is_some_and(|t| t.contains('{'));
    let chosen = matches!(r.is, Is::Flag | Is::Word(_) | Is::Name(_)) && !bound;
    if chosen
        && what != "/"
        && !r.key.contains('.')
        && let Some(new) = from_script(ui, &r.key)
    {
        return new;
    }
    match r.is {
        Is::Flag if !bound => toggle(ui, name, now.and_then(Value::as_bool).unwrap_or(false)),
        Is::Word(words) if !bound => pick(ui, words.to_vec(), r),
        Is::Name(what) if !bound => names(ui, cx, what, r),
        Is::Color => color(ui, cx, r),
        Is::Call | Is::Back => {
            does::menu(ui, cx, &r.key).or_else(|| text::line(ui, &written(now), true).map(|t| read(&t)))
        }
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
        Some(live) => {
            let all = look::names(live.a, what);
            pick(ui, all.iter().map(String::as_str).collect(), r)
        }
        None => text::line(ui, &written(r.own.as_ref()), true).map(|t| read(&t)),
    }
}
fn color(ui: &mut Ui, cx: &Cx, r: &Row) -> Option<Value> {
    let now = r.own.as_ref().or(r.usual.as_ref());
    let mut new = None;
    if let Some(live) = &cx.live {
        let known = &live.a.kit.desc.color;
        let seen = now.and_then(|v| shade(known, v)).unwrap_or(egui::Color32::TRANSPARENT);
        let menu = ui.menu_button(RichText::new(icons::PALETTE).color(theme::bright()).background_color(seen), |ui| {
            for (name, c) in known {
                let sign = RichText::new(icons::SQUARE).color(theme::bright()).background_color(ink(*c));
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
