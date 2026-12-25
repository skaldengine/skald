//! Was der Spieler wählen kann: die eingebauten Optionen mit ihrer Vorgabe in diesem Spiel, dazu die eigenen.
use super::{halves, word};
use crate::named::Named;
use crate::{
    editor::Cx,
    fuzzy,
    inspector::{form, hints::Hint, schema::row},
    theme::{self, ROW, icons, widgets},
    toast::Tone,
};
use anyhow::Result;
use egui::{ComboBox, RichText, ScrollArea, Sense, Slider, Ui, UiBuilder, vec2};
use serde_json::{Value, json};
use skald_core::settings::{Opt, Settings, Val};
use skald_edit::{Project, ThingId};

pub const FILE: &str = "settings.toml";

pub fn create(cx: &mut Cx, name: &str) {
    let key = name.trim().to_lowercase().replace([' ', '-'], "_");
    let part = |c: &str| !c.is_empty() && c.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let Some((page, own)) = key.split_once('.').filter(|(a, b)| part(a) && part(b)) else {
        return cx.ed.toasts.add(Tone::Bad, "An option is called like game.difficulty: a page, a dot, a name");
    };
    if entry(&cx.ed.docs.p, &key).is_some() {
        return cx.ed.toasts.add(Tone::Bad, "This option exists already");
    }
    let page_known = Settings::builtin().catalog.groups.iter().any(|g| g.name == page);
    cx.ed.edit(&format!("New option {key}"), |p| {
        p.open_or_create(FILE)?;
        let there = p.list(FILE).iter().any(|i| i.key == "group" && p.values(i.id).is_some_and(|v| v["name"] == page));
        if !there && !page_known {
            p.add_table(FILE, "group", true, json!({ "name": page, "label": super::label(page) }))?;
        }
        p.add_table(FILE, "option", true, json!({ "key": key, "label": super::label(own), "default": true }))
    });
    let k = &mut cx.ed.player;
    (k.options, k.pick, k.find) = (true, key, String::new());
    cx.ed.show.push("player".into());
}
fn entry(p: &Project, key: &str) -> Option<ThingId> {
    let own = p.list(FILE).into_iter().filter(|i| i.key == "option");
    own.map(|i| i.id).find(|i| p.values(*i).is_some_and(|v| v["key"] == key))
}
fn json_of(v: &Val) -> Value {
    match v {
        Val::Bool(b) => json!(b),
        Val::Num(n) => crate::inspector::value::tidy(*n),
        Val::Text(t) => json!(t),
    }
}
/// Vorgabe des Spiels für eine eingebaute Option, wenn es eine eigene hat
pub fn chosen(p: &Project, key: &str) -> Option<Value> {
    p.get(changed(p, key)?, &quoted(key))
}
/// Eine solche Vorgabe setzen, `None`: wieder die der Engine
pub fn choose(p: &mut Project, key: &str, v: Option<Value>) -> Result<()> {
    match (v, changed(p, key)) {
        (Some(v), _) => set(p, key, v),
        (None, Some(t)) => p.unset(t, &quoted(key)),
        (None, None) => Ok(()),
    }
}
/// Vorgabe ändern: bei einer eigenen Option in ihr selbst, bei einer eingebauten unter `[defaults]`
fn set(p: &mut Project, key: &str, v: Value) -> Result<()> {
    if let Some(i) = entry(p, key) {
        return p.set(i, "default", v);
    }
    p.open_or_create(FILE)?;
    let t = match p.table(FILE, "defaults") {
        Some(t) => t,
        None => p.add_table(FILE, "defaults", false, json!({}))?,
    };
    p.set(t, &quoted(key), v)
}
fn quoted(key: &str) -> String {
    format!("\"{key}\"")
}
fn changed(p: &Project, key: &str) -> Option<ThingId> {
    p.table(FILE, "defaults").filter(|t| p.get(*t, &quoted(key)).is_some())
}
/// Eine der beiden Listen über den Tabellen, `hide` und `use`
fn toggle(p: &mut Project, list: &str, key: &str) -> Result<()> {
    p.open_or_create(FILE)?;
    let root = p.root(FILE).unwrap();
    let mut v: Vec<Value> = p.get(root, list).and_then(|v| v.as_array().cloned()).unwrap_or_default();
    let n = v.len();
    v.retain(|k| k != key);
    if v.len() == n {
        v.push(json!(key));
    }
    if v.is_empty() { p.unset(root, list) } else { p.set(root, list, Value::Array(v)) }
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Settings) {
    let pick = s.catalog.get(&cx.ed.player.pick);
    let (left, right) = halves(ui, pick.is_some());
    ui.scope_builder(UiBuilder::new().max_rect(left), |ui| list(ui, cx, s));
    if let Some(o) = pick {
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
            ScrollArea::vertical().auto_shrink(false).id_salt("option").show(ui, |ui| details(ui, cx, o));
        });
    }
}
fn list(ui: &mut Ui, cx: &mut Cx, s: &Settings) {
    let find = cx.ed.player.find.clone();
    let c = &s.catalog;
    ScrollArea::vertical().auto_shrink(false).id_salt("options").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        // Die eigenen Seiten des Spiels stehen oben
        for g in c.groups.iter().rev() {
            let hit = |o: &&Opt| {
                // Halten oder Umschalten entsteht aus den Handlungen
                let made = o.key.starts_with("controls.hold_");
                o.section() == g.name
                    && !made
                    && fuzzy::score(&find, &format!("{} {}", o.key, o.label.get("en"))).is_some()
            };
            let own: Vec<_> = c.list.iter().filter(hit).collect();
            let mine = own.iter().any(|o| entry(&cx.ed.docs.p, &o.key).is_some());
            if own.is_empty() || !widgets::section(ui, &word(&g.label, &g.name), "", mine || !find.is_empty(), |_| {}) {
                continue;
            }
            own.iter().for_each(|o| one(ui, cx, s, o));
            ui.add_space(4.0);
        }
    });
}
fn one(ui: &mut Ui, cx: &mut Cx, s: &Settings, o: &Opt) {
    let (r, back) = ui.allocate_exact_size(vec2(ui.available_width(), ROW + 3.0), Sense::click());
    back.named(egui::Role::Row, &word(&o.label, &o.key)).on(cx.ed.player.pick == o.key);
    if cx.ed.player.pick == o.key {
        ui.painter().rect_filled(r, 0.0, theme::SELECT);
    } else if back.hovered() {
        ui.painter().rect_filled(r, 0.0, theme::HOVER);
    }
    let hidden = s.catalog.hidden.contains(&o.key);
    let own = entry(&cx.ed.docs.p, &o.key).is_some() || changed(&cx.ed.docs.p, &o.key).is_some();
    let ink = match (hidden, own) {
        (true, _) => theme::FAINT,
        (_, true) => theme::BRIGHT,
        _ => theme::TEXT,
    };
    let name = (r.width() * 0.45).clamp(120.0, 300.0);
    let t = widgets::cut(ui, &word(&o.label, &o.key), 12.5, ink, name - 16.0);
    ui.painter().galley(r.left_center() + vec2(12.0, -t.size().y / 2.0), t, ink);
    let place = r.with_min_x(r.left() + name).shrink2(vec2(0.0, 1.5));
    ui.scope_builder(UiBuilder::new().max_rect(place).id_salt(&o.key), |ui| {
        ui.horizontal_centered(|ui| {
            let tip = if hidden { "Not in the menu. Show it" } else { "In the menu. Hide it" };
            if widgets::mini(ui, if hidden { icons::EYE_SLASH } else { icons::EYE }, tip).clicked() {
                let list = if hidden && o.asked { "use" } else { "hide" };
                cx.ed.edit(&format!("Show or hide {}", o.key), |p| toggle(p, list, &o.key));
            }
            if let Some(v) = field(ui, o) {
                cx.ed.step(ui.ctx(), &format!("Default of {}", o.key), |p| set(p, &o.key, v));
            }
        });
    });
    let back = if o.help.get("en").is_empty() { back } else { back.on_hover_text(o.help.get("en")) };
    if back.clicked() {
        cx.ed.player.pick = if cx.ed.player.pick == o.key { String::new() } else { o.key.clone() };
    }
}
/// So, wie der Spieler sie sieht. Rückgabe: neue Vorgabe
fn field(ui: &mut Ui, o: &Opt) -> Option<Value> {
    if let Some([a, b]) = o.range {
        let mut n = o.default.num() as f64;
        ui.spacing_mut().slider_width = (ui.available_width() - 80.0).clamp(40.0, 180.0);
        let step = if o.step > 0.0 { o.step } else { 1.0 };
        let r = ui.add(Slider::new(&mut n, a..=b).step_by(step).suffix(&o.unit));
        // Der Regler meldet auch, dass er nur gerundet hat
        let new = r.changed().then(|| o.fit(Val::Num(n)).unwrap_or(o.default.clone()));
        return new.filter(|v| *v != o.default).map(|v| json_of(&v));
    }
    if !o.values.is_empty() {
        let name = |v: &str| o.names.get(v).map_or(v.into(), |w| word(w, v));
        let (mut out, now) = (None, o.default.text());
        let list = ComboBox::from_id_salt("value").width(150.0).selected_text(name(now)).icon(widgets::caret).show_ui(
            ui,
            |ui| {
                for v in &o.values {
                    if ui.selectable_label(v == now, name(v)).clicked() {
                        out = Some(json!(v));
                    }
                }
            },
        );
        list.response.named(egui::Role::ComboBox, "The usual value");
        return out;
    }
    if let Val::Bool(mut b) = o.default {
        return ui.checkbox(&mut b, "").changed().then(|| json!(b));
    }
    // Was erst der Rechner des Spielers weiß, zum Beispiel seine Bildschirme
    ui.label(RichText::new("known on the player's computer").size(11.5).color(theme::FAINT));
    None
}
fn details(ui: &mut Ui, cx: &mut Cx, o: &Opt) {
    let own = entry(&cx.ed.docs.p, &o.key);
    let set = changed(&cx.ed.docs.p, &o.key);
    ui.horizontal(|ui| {
        ui.label(theme::strong(word(&o.label, &o.key)));
        if let Some(i) = own
            && widgets::mini(ui, icons::TRASH, "Delete this option").clicked()
        {
            cx.ed.edit(&format!("Delete {}", o.key), |p| p.delete(&[i.into()]));
        } else if let Some(t) = set
            && widgets::mini(ui, icons::ARROW_U_UP_LEFT, "Back to the built-in default").clicked()
        {
            cx.ed.edit(&format!("Reset {}", o.key), |p| p.unset(t, &quoted(&o.key)));
        }
    });
    ui.label(RichText::new(format!("settings:get(\"{}\")", o.key)).size(11.5).color(theme::CODE).monospace());
    ui.add_space(4.0);
    let Some(i) = own else {
        ui.label(RichText::new(o.help.get("en")).size(12.0).color(theme::TEXT));
        ui.add_space(4.0);
        let t = if o.asked {
            "Only the game can make this option work. Show it in the menu once your scripts read it"
        } else {
            "This option is part of every game. Here you choose what applies before the player changes it"
        };
        ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
        return;
    };
    kind(ui, cx, o, i);
    let mut v = vec![
        ("label", "Label", "", Hint::Auto, json!(o.label.get("en")), "Name in the menu"),
        ("help", "Explanation", "", Hint::Auto, json!(o.help.get("en")), "One sentence below the menu"),
    ];
    if o.range.is_some() {
        v.push(("range", "From, to", "", Hint::Step(1.0, ""), json!([0, 100]), ""));
        v.push(("step", "Step", "", Hint::Step(0.1, ""), json!(1), ""));
        v.push(("unit", "Unit", "", Hint::Auto, json!(""), "Behind the number"));
    } else if !o.values.is_empty() {
        v.push(("values", "Values", "", Hint::Words, json!([]), "For the script. The default has to be one of them"));
        for k in &o.values {
            let shown = json!(o.names.get(k).map_or("", |w| w.get("en")));
            let f = row("names", ("x", "", "", Hint::Auto, shown, "Name in the menu"));
            let f = crate::inspector::schema::Field { path: format!("names.{k}"), title: format!("Name of {k}"), ..f };
            form::row(ui, cx, &[i.into()], &f);
        }
    }
    v.into_iter().map(|r| row("", r)).for_each(|f| form::row(ui, cx, &[i.into()], &f));
}
/// Schalter, Auswahl oder Regler. Die Vorgabe wechselt mit
fn kind(ui: &mut Ui, cx: &mut Cx, o: &Opt, i: ThingId) {
    ui.horizontal(|ui| {
        for (k, name) in [("toggle", "Switch"), ("choice", "Choice"), ("slider", "Slider")] {
            if !ui.selectable_label(o.kind() == k, name).clicked() || o.kind() == k {
                continue;
            }
            cx.ed.edit(&format!("Kind of {}", o.key), |p| {
                for gone in ["values", "names", "range", "step", "unit"] {
                    if p.get(i, gone).is_some() {
                        p.unset(i, gone)?;
                    }
                }
                match k {
                    "slider" => {
                        p.set(i, "range", json!([0, 100]))?;
                        p.set(i, "step", json!(5))?;
                        p.set(i, "default", json!(50))
                    }
                    "choice" => {
                        p.set(i, "values", json!(["low", "normal", "high"]))?;
                        p.set(i, "default", json!("normal"))
                    }
                    _ => p.set(i, "default", json!(true)),
                }
            });
        }
    });
    ui.add_space(3.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_hidden_options_are_written_where_the_engine_reads_them() {
        let d = std::env::temp_dir().join(format!("skald_options_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mut p = Project::new(d.clone());
        set(&mut p, "picture.motion_blur", json!(30)).unwrap();
        toggle(&mut p, "hide", "picture.fov").unwrap();
        toggle(&mut p, "use", "access.aim_assist").unwrap();
        p.add_table(FILE, "option", true, json!({ "key": "picture.grain_kind", "default": true })).unwrap();
        set(&mut p, "picture.grain_kind", json!(false)).unwrap();
        let s = Settings::of_text("", &p.text(FILE).unwrap()).unwrap();
        assert_eq!(s.catalog.get("picture.motion_blur").unwrap().default, Val::Num(30.0));
        assert_eq!(s.catalog.get("picture.grain_kind").unwrap().default, Val::Bool(false));
        assert!(s.catalog.hidden.contains(&"picture.fov".to_string()));
        assert!(!s.catalog.hidden.contains(&"access.aim_assist".to_string()));
        toggle(&mut p, "hide", "picture.fov").unwrap();
        assert!(!p.text(FILE).unwrap().contains("hide"));
        std::fs::remove_dir_all(d).unwrap();
    }
}
