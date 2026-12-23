//! Felder für mehrere Dinge zugleich. Jeder Zug an einem Regler ist ein Schritt für Rückgängig.
//! Auch andere Bereiche dürfen das benutzen, z. B. die Umgebung.
use super::{
    hints::{Hint, PARTS},
    schema::Field,
    value,
};
use crate::{
    editor::{Cx, Editor},
    theme::{self, ROW, icons, widgets},
};
use anyhow::Result;
use egui::{Align, Context, Id, Layout, Rect, RichText, Sense, Ui, UiBuilder, vec2};
use skald_edit::{Item, Project, Value, schema::equal};

/// Breite der Namen links
const LEFT: f32 = 0.38;

/// Alle Abschnitte dieser Felder
pub fn show(ui: &mut Ui, cx: &mut Cx, items: &[Item], fields: &[Field], filter: &str) {
    let mut done: Vec<&str> = vec![];
    let hit = |f: &Field| {
        filter.is_empty() || format!("{} {}", f.title, f.path).to_lowercase().contains(&filter.to_lowercase())
    };
    for f in fields {
        if done.contains(&f.section) {
            continue;
        }
        done.push(f.section);
        let rare = |f: &&Field| f.hint != Hint::Rare || cx.ed.docs.p.get(items[0], &f.path).is_some();
        let own: Vec<&Field> = fields.iter().filter(|x| x.section == f.section && hit(x)).filter(rare).collect();
        if !own.is_empty() {
            section(ui, cx, items, f, &own, !filter.is_empty());
        }
    }
}
fn section(ui: &mut Ui, cx: &mut Cx, items: &[Item], first: &Field, own: &[&Field], force: bool) {
    // `light.power`: Den ganzen Abschnitt gibt es nur, wenn `light` dasteht
    let table = first.path.split_once('.').map(|p| p.0);
    let have = table.is_none_or(|t| items.iter().any(|i| cx.ed.docs.p.get(i.thing, t).is_some()));
    let icon = icon(first.section);
    let mut act = 0;
    let open = widgets::section(ui, first.section, icon, have, |ui| {
        if let (Some(t), false) = (table, have) {
            let tip = PARTS.iter().find(|p| p.0 == t).map_or("Something others bump into", |p| p.2);
            act = widgets::mini(ui, icons::PLUS, tip).clicked() as u8;
        } else if table.is_some() {
            act = widgets::mini(ui, icons::TRASH, "Remove this part").clicked() as u8 * 2;
        }
    });
    if let Some(t) = table.filter(|_| act > 0) {
        let new = if t == "collider" { serde_json::json!({"shape": "box", "size": [0.5, 0.5, 0.5]}) } else { serde_json::json!({}) };
        let label = format!("{} {t}", if act == 1 { "Add" } else { "Remove" });
        cx.ed.edit(&label, |p| each(p, items, |p, i| {
            if act == 1 { p.set(i.thing, t, new.clone()) } else { p.unset(i.thing, t) }
        }));
    }
    if (open || force) && have {
        ui.spacing_mut().item_spacing.y = 1.0;
        own.iter().for_each(|f| row(ui, cx, items, f));
        ui.add_space(5.0);
    }
}
fn icon(section: &str) -> &'static str {
    match section {
        "Transform" | "Where" => icons::ARROWS_OUT_CARDINAL,
        "Look" => icons::PALETTE,
        "Collider" => icons::SHIELD,
        "Script" => icons::CODE,
        "Light" => icons::LIGHTBULB,
        "Fire" => icons::FIRE,
        "Water" => icons::WAVES,
        "Mist" | "Air and weather" => icons::CLOUD_FOG,
        "Sun and moon" => icons::SUN_HORIZON,
        "Sky" => icons::CLOUD_SUN,
        "Picture" | "Camera" => icons::APERTURE,
        "What" => icons::PLANT,
        "Pattern" => icons::DOTS_NINE,
        "Rows" => icons::STACK,
        "Prefab" => icons::PACKAGE,
        _ => icons::SLIDERS_HORIZONTAL,
    }
}
/// Eine Zeile: Name, Wert, zurück zur Vorgabe
pub fn row(ui: &mut Ui, cx: &mut Cx, items: &[Item], f: &Field) {
    let vals: Vec<Value> = items.iter().map(|i| cx.ed.docs.p.value(*i, &f.path).unwrap_or(f.default.clone())).collect();
    let own = items.iter().any(|i| cx.ed.docs.p.get(*i, &f.path).is_some());
    let all = ui.available_width();
    let left = (all * LEFT).clamp(76.0, 190.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (r, resp) = ui.allocate_exact_size(vec2(left, ROW), Sense::click());
        let ink = if own { theme::BRIGHT } else { theme::WEAK };
        let text = RichText::new(&f.title).size(12.0).color(ink);
        ui.put(r.with_min_x(r.left() + 10.0), |ui: &mut Ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(text).truncate())).inner
        });
        let resp = resp.on_hover_ui(|ui| tip(ui, f));
        resp.context_menu(|ui| {
            if ui.add_enabled(own, egui::Button::new("Back to the default")).clicked() {
                reset(cx, items, f);
                ui.close();
            }
            if ui.button("Copy the key").clicked() {
                ui.ctx().copy_text(f.path.clone());
                ui.close();
            }
        });
        let w = all - left - 4.0 - 22.0;
        let top = ui.cursor().min;
        let place = UiBuilder::new().max_rect(Rect::from_min_size(top, vec2(w, ROW)));
        let used = ui.scope_builder(place, |ui| {
            ui.set_width(w);
            ui.push_id(&f.path, |ui| {
                if let Some(c) = value::ui(ui, cx, items, f, &vals) {
                    change(ui.ctx(), cx.ed, items, f, c);
                }
            });
        });
        let _ = used;
        let r = Rect::from_min_size(egui::pos2(top.x + w + 2.0, top.y), vec2(20.0, ROW));
        if own {
            let b = ui.interact(r, ui.scope_id().with((&f.path, "reset")), Sense::click());
            let c = if b.hovered() { theme::ACCENT } else { theme::FAINT };
            let font = egui::FontId::proportional(12.5);
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, icons::ARROW_U_UP_LEFT, font, c);
            if b.on_hover_text(format!("Back to the default: {}", short(&f.default))).clicked() {
                reset(cx, items, f);
            }
        }
    });
}
fn tip(ui: &mut Ui, f: &Field) {
    ui.set_max_width(330.0);
    ui.label(theme::strong(&f.title));
    if !f.help.is_empty() {
        ui.label(f.help);
    }
    ui.label(RichText::new(format!("{} = {}", f.path, short(&f.default))).monospace().size(11.0).color(theme::FAINT));
}
pub fn short(v: &Value) -> String {
    let n = |v: &Value| v.as_f64().map_or_else(|| v.to_string(), |x| format!("{}", x as f32));
    match v {
        Value::Null => "none".into(),
        Value::Array(a) => format!("[{}]", a.iter().map(n).collect::<Vec<_>>().join(", ")),
        v => n(v),
    }
}
fn reset(cx: &mut Cx, items: &[Item], f: &Field) {
    cx.ed.edit(&format!("Reset {}", f.title.to_lowercase()), |p| each(p, items, |p, i| p.unset(i, &f.path)));
}

/// Was ein Feld geändert haben will
pub enum Change {
    /// Derselbe Wert für alle
    All(Value),
    /// Ein Wert je Ding
    Each(Vec<Value>),
}
fn change(ctx: &Context, ed: &mut Editor, items: &[Item], f: &Field, c: Change) {
    ed.step(ctx, &format!("Set {}", f.title.to_lowercase()), |p| {
        for (k, i) in items.iter().enumerate() {
            let v = match &c {
                Change::All(v) => v,
                Change::Each(v) => &v[k],
            };
            if !p.get(*i, &f.path).is_some_and(|o| equal(&o, v)) {
                // Zeilen kennen nur ihre Spalten, alles andere gilt für das ganze [[place]]
                let to = if i.row.is_some() && p.set(*i, &f.path, v.clone()).is_ok() { continue } else { i.thing };
                p.set(to, &f.path, v.clone())?;
            }
        }
        Ok(())
    });
}
fn each(p: &mut Project, items: &[Item], f: impl Fn(&mut Project, Item) -> Result<()>) -> Result<()> {
    items.iter().try_for_each(|i| f(p, *i))
}

impl Editor {
    /// Änderung aus einem Feld. Solange an ihm gezogen oder darin geschrieben wird, bleibt es ein einziger Schritt
    pub fn step(&mut self, ctx: &Context, label: &str, f: impl FnOnce(&mut Project) -> Result<()>) {
        let id = active(ctx);
        if self.editing.is_some() && self.editing != id {
            self.docs.p.commit();
            self.editing = None;
        }
        if id.is_none() {
            self.edit(label, f);
            return;
        }
        if self.editing.is_none() {
            self.docs.p.begin(label);
            self.editing = id;
        }
        if let Err(e) = f(&mut self.docs.p) {
            self.toasts.add(crate::toast::Tone::Bad, format!("{e:#}"));
        }
    }
    /// Am Ende jedes Bildes: Hat jemand losgelassen, ist der Schritt fertig
    pub fn end_step(&mut self, ctx: &Context) {
        if self.editing.is_some() && self.editing != active(ctx) {
            self.docs.p.commit();
            self.editing = None;
        }
    }
}
/// Woran gerade gezogen oder worin geschrieben wird
fn active(ctx: &Context) -> Option<Id> {
    ctx.dragged_id().or_else(|| ctx.memory(|m| m.focused()))
}
