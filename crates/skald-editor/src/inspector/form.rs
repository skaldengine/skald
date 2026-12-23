//! Felder für mehrere Dinge zugleich. Jeder Zug an einem Regler ist ein Schritt für Rückgängig.
//! Auch andere Bereiche dürfen das benutzen, z. B. die Umgebung.
use super::{fits::fits, hints::Hint, names::PARTS, schema::Field, value};
use crate::{
    editor::{Cx, Editor},
    theme::{self, ROW, icons, widgets},
};
use anyhow::Result;
use egui::{Context, Id, Rect, RichText, Sense, Ui, UiBuilder, vec2};
use skald_edit::{Item, Project, ThingId, Value, schema::equal};

/// Breite der Namen links
const LEFT: f32 = 0.38;

/// Alle Abschnitte dieser Felder
pub fn show(ui: &mut Ui, cx: &mut Cx, items: &[Item], fields: &[Field], filter: &str) {
    let mut done: Vec<&str> = vec![];
    // Eine Tabelle, die fehlt, bekommt nur eine Überschrift mit einem Plus
    let mut parts: Vec<&str> = vec![];
    let hit = |f: &Field| {
        filter.is_empty() || format!("{} {}", f.title, f.path).to_lowercase().contains(&filter.to_lowercase())
    };
    for f in fields {
        if done.contains(&f.section) {
            continue;
        }
        done.push(f.section);
        let rare = |f: &&Field| f.hint != Hint::Rare || cx.ed.docs.p.get(items[0], &f.path).is_some();
        // Wer danach sucht, bekommt auch, was zur Form nicht passt
        let kind = cx.ed.docs.p.info(items[0].thing).map(|i| i.key.clone()).unwrap_or_default();
        let apt = |f: &&Field| !filter.is_empty() || items.iter().any(|i| fits(&cx.ed.docs.p, *i, &kind, &f.path));
        let own = fields.iter().filter(|x| x.section == f.section && hit(x)).filter(rare).filter(apt);
        let own: Vec<&Field> = own.collect();
        if own.is_empty() {
            continue;
        }
        let lead = f.part.as_deref().is_none_or(|p| !parts.contains(&p));
        parts.extend(f.part.as_deref());
        section(ui, cx, items, &own, lead, !filter.is_empty());
    }
}
fn section(ui: &mut Ui, cx: &mut Cx, items: &[Item], own: &[&Field], lead: bool, force: bool) {
    // `light.power`: Den ganzen Abschnitt gibt es nur, wenn `light` dasteht
    let first = own[0];
    let table = first.part.as_deref();
    let have = table.is_none_or(|t| items.iter().any(|i| cx.ed.docs.p.get(i.thing, t).is_some()));
    if !have && !lead {
        return;
    }
    let icon = icon(first.section);
    let mut act = 0;
    let open = widgets::section(ui, first.section, icon, have, |ui| {
        if let (Some(t), false) = (table, have) {
            let tip = PARTS.iter().find(|p| p.0 == t).map_or("Add this part", |p| p.1);
            act = widgets::mini(ui, icons::PLUS, tip).clicked() as u8;
        } else if table.is_some() && lead {
            act = widgets::mini(ui, icons::TRASH, "Remove this part").clicked() as u8 * 2;
        }
    });
    if let Some(t) = table.filter(|_| act > 0) {
        let new = if t == "collider" {
            serde_json::json!({"shape": "box", "size": [0.5, 0.5, 0.5]})
        } else if ["b", "c"].contains(&t) {
            // Zweite Lage eines Materials: erst dieselbe Textur, die gibt es sicher
            serde_json::json!({ "set": cx.ed.docs.p.get(items[0].thing, "a.set").unwrap_or("rock".into()) })
        } else {
            serde_json::json!({})
        };
        let label = format!("{} {t}", if act == 1 { "Add" } else { "Remove" });
        cx.ed.edit(&label, |p| {
            each(p, items, |p, i| if act == 1 { p.set(i.thing, t, new.clone()) } else { p.unset(i.thing, t) })
        });
        widgets::open_section(ui, first.section, act == 1);
    }
    if (open || force) && have {
        ui.spacing_mut().item_spacing.y = 1.0;
        for f in own {
            match f.hint {
                Hint::Tables(kind) => super::list::ui(ui, cx, items[0], f, kind),
                _ => row(ui, cx, items, f),
            }
        }
        ui.add_space(5.0);
    }
}
fn icon(section: &str) -> &'static str {
    match section {
        "Transform" | "Where" | "Where they start" => icons::ARROWS_OUT_CARDINAL,
        "Look" => icons::PALETTE,
        "Base layer" | "Second layer" | "Rock on slopes, fine structure" => icons::STACK,
        "Age and weather" => icons::LEAF,
        "Collider" => icons::SHIELD,
        "Script" | "Own shader" => icons::CODE,
        "Light" | "Real lamps" => icons::LIGHTBULB,
        "Fire" => icons::FIRE,
        "Water" => icons::WAVES,
        "Mist" | "Air and weather" => icons::CLOUD_FOG,
        "Sun and moon" => icons::SUN_HORIZON,
        "Sky" => icons::CLOUD_SUN,
        "Picture" | "Camera" => icons::APERTURE,
        "What" => icons::PLANT,
        "Pattern" => icons::DOTS_NINE,
        "Rows" => icons::STACK,
        "Contact with the ground" => icons::PLANT,
        "Automatic exposure" | "Bright and dark areas" => icons::SUN,
        "Colour grading" => icons::PALETTE,
        "Glow and lens flares" => icons::SPARKLE,
        "Lens" => icons::APERTURE,
        "Boat" => icons::BOAT,
        "Ladder" => icons::LADDER,
        "Rope" => icons::LINE_SEGMENTS,
        "Water that rises and runs" => icons::DROP,
        "Long waves" => icons::WAVES,
        "Prefab" => icons::PACKAGE,
        "Joint" | "Fastened at" => icons::LINK,
        "Links" | "Ends" => icons::LINE_SEGMENTS,
        "Cloth" => icons::FLAG_BANNER,
        "Forces inside" | "Motion" => icons::WIND,
        "How many" => icons::DOTS_NINE,
        "Held by its source" => icons::MAGNET,
        "Trail" => icons::SHOOTING_STAR,
        "Life" => icons::HOURGLASS,
        "Sound" => icons::SPEAKER_HIGH,
        "Vehicle" => icons::CAR,
        "Wheels" => icons::CIRCLE,
        _ => icons::SLIDERS_HORIZONTAL,
    }
}
/// Eine Zeile: Name, Wert, zurück zur Vorgabe
pub fn row(ui: &mut Ui, cx: &mut Cx, items: &[Item], f: &Field) {
    let value = |i: &Item| {
        let v = cx.ed.docs.p.value(*i, &f.path).unwrap_or(f.default.clone());
        if v.is_null() { f.shown.clone() } else { v }
    };
    let vals: Vec<Value> = items.iter().map(value).collect();
    let own = items.iter().any(|i| cx.ed.docs.p.get(*i, &f.path).is_some());
    let all = ui.available_width();
    let left = (all * LEFT).clamp(76.0, 190.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (r, resp) = ui.allocate_exact_size(vec2(left, ROW), Sense::click());
        let ink = if own { theme::BRIGHT } else { theme::WEAK };
        let name = widgets::cut(ui, &f.title, 12.0, ink, left - 14.0);
        ui.painter().galley(r.left_center() + vec2(10.0, -name.size().y / 2.0), name, ink);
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
        let top = r.right_top() + vec2(4.0, 0.0);
        let place = UiBuilder::new().max_rect(Rect::from_min_size(top, vec2(w, ROW)));
        ui.scope_builder(place, |ui| {
            ui.set_width(w);
            ui.push_id(&f.path, |ui| {
                if let Some(c) = value::ui(ui, cx, items, f, &vals) {
                    change(ui.ctx(), cx.ed, items, f, c);
                }
            });
        });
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
    let default = if f.default.is_null() { "not set".into() } else { short(&f.default) };
    ui.label(RichText::new(format!("{} = {default}", f.path)).monospace().size(11.0).color(theme::FAINT));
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
            // Eine ganze Zahl bleibt beim Ziehen ganz
            let whole = v.as_f64().filter(|_| f.default.is_i64() || f.default.is_u64()).map(|x| x.round() as i64);
            let mut v = &whole.map_or(v.clone(), Value::from);
            // Ein geleertes Feld ohne Vorgabe: Der Schlüssel verschwindet
            if f.default.is_null() && v == "" {
                v = &Value::Null;
            }
            if !p.get(*i, &f.path).is_some_and(|o| equal(&o, v)) {
                // Zeilen kennen nur ihre Spalten, alles andere gilt für das ganze [[place]]
                let to = if i.row.is_some() && p.set(*i, &f.path, v.clone()).is_ok() { continue } else { i.thing };
                p.set(to, &f.path, v.clone())?;
                refit(p, to, &f.path)?;
            }
        }
        Ok(())
    });
}
/// Eine Kugel hat eine Zahl als Größe, ein Kasten drei: Eine neue Form behält, was davon passt
fn refit(p: &mut Project, i: ThingId, path: &str) -> Result<()> {
    if path == "kind" {
        return crate::data::strip(p, i);
    }
    let Some(at) = path.strip_suffix("shape") else { return Ok(()) };
    let n = match p.get(i, path).as_ref().and_then(Value::as_str) {
        Some("box") => 3,
        Some("sphere") => 1,
        Some("capsule" | "cylinder") => 2,
        _ => return Ok(()),
    };
    let size = format!("{at}size");
    let Some(Value::Array(mut old)) = p.get(i, &size) else { return Ok(()) };
    if old.is_empty() || old.len() == n {
        return Ok(());
    }
    let last = old[old.len() - 1].clone();
    old.resize(n, last);
    p.set(i, &size, Value::Array(old))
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
        // Speichern und Rückgängig schließen den Schritt mitten im Schreiben ab
        if self.editing.is_none() || !self.docs.p.is_open() {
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
