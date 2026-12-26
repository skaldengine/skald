use super::{fits::fits, hints::Hint, many::once, names::PARTS, schema::Field, solid, value, values};
use crate::named::Named;
use crate::{
    editor::{Cx, Editor},
    review::Told,
    theme::{self, ROW, icons, widgets},
};
use anyhow::Result;
use egui::{Context, Id, Rect, RichText, Sense, Ui, UiBuilder, vec2};
use skald_edit::{Item, Project, Value, json, schema::equal};

pub const LEFT: f32 = 0.38;

pub fn show(ui: &mut Ui, cx: &mut Cx, items: &[Item], fields: &[Field], filter: &str) {
    let mut done: Vec<&str> = vec![];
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
        let kind = cx.ed.docs.p.info(items[0].thing).map(|i| i.key.clone()).unwrap_or_default();
        let apt = |f: &&Field| {
            let (p, path) = (&cx.ed.docs.p, &f.path[..]);
            let any = || items.iter().any(|i| fits(p, *i, &kind, path));
            !filter.is_empty() || fits(p, items[0], &kind, path) || *once(ui.ctx(), p, items, ("fits", path), any)
        };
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
    let first = own[0];
    let table = first.part.as_deref();
    let have = table.is_none_or(|t| {
        let p = &cx.ed.docs.p;
        let has = |i: &Item| p.get(i.thing, t).is_some();
        has(&items[0]) || *once(ui.ctx(), p, items, ("part", t), || items.iter().any(has))
    });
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
        let new = |i: &Item| match t {
            "collider" => solid::fresh(cx, i.thing),
            "b" | "c" => json!({ "set": cx.ed.docs.p.get(i.thing, "a.set").unwrap_or("rock".into()) }),
            _ => json!({}),
        };
        let new: Vec<Value> = items.iter().map(new).collect();
        let label = format!("{} {t}", if act == 1 { "Add" } else { "Remove" });
        cx.ed.edit(&label, |p| {
            let mut all = items.iter().zip(new);
            all.try_for_each(|(i, v)| if act == 1 { p.set(i.thing, t, v) } else { p.unset(i.thing, t) })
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
        "Plane" => icons::AIRPLANE,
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
pub fn row(ui: &mut Ui, cx: &mut Cx, items: &[Item], f: &Field) {
    let p = &cx.ed.docs.p;
    let value = |i: &Item| {
        let v = p.value(*i, &f.path).unwrap_or(f.default.clone());
        if v.is_null() { f.shown.clone() } else { v }
    };
    let read = || {
        let vals: Vec<Value> = items.iter().map(value).collect();
        (vals, items.iter().any(|i| p.get(*i, &f.path).is_some()))
    };
    let seen = once(ui.ctx(), p, items, ("value", &f.path[..]), read);
    let (vals, own) = (&seen.0, seen.1);
    let by = match items {
        [one] if one.row.is_none() => cx.ed.review.of_key(p, one.thing, &f.path),
        _ => None,
    };
    let all = ui.available_width();
    let left = (all * LEFT).clamp(76.0, 190.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (r, resp) = ui.allocate_exact_size(vec2(left, ROW), Sense::click());
        let ink = if own { theme::BRIGHT } else { theme::WEAK };
        let name = widgets::cut(ui, &f.title, 12.0, ink, left - 14.0);
        ui.painter().galley(r.left_center() + vec2(10.0, -name.size().y / 2.0), name, ink);
        let resp = resp.on_hover_ui(|ui| tip(ui, f));
        resp.says(&f.title);
        let resp = match &by {
            Some(Told { by, was, .. }) => {
                let bar = Rect::from_min_size(r.min + vec2(1.0, 3.0), vec2(3.0, ROW - 6.0));
                ui.painter().rect_filled(bar, 1.0, theme::AGENT);
                resp.by(by).was(was);
                resp.on_hover_text(format!("{} changed this, it was {was}", by.title()))
            }
            None => resp,
        };
        resp.context_menu(|ui| values::menu(ui, cx, items, f, own));
        let w = all - left - 4.0 - 22.0;
        let top = r.right_top() + vec2(4.0, 0.0);
        let place = UiBuilder::new().max_rect(Rect::from_min_size(top, vec2(w, ROW)));
        ui.scope_builder(place, |ui| {
            ui.set_width(w);
            ui.push_id(&f.path, |ui| {
                if let Some(c) = ui.label_inputs_by(resp.id, |ui| value::ui(ui, cx, items, f, vals)) {
                    change(ui.ctx(), cx.ed, items, f, c);
                }
            });
        });
        let r = Rect::from_min_size(egui::pos2(top.x + w + 2.0, top.y), vec2(20.0, ROW));
        if own {
            let b = ui.interact(r, ui.scope_id().with((&f.path, "reset")), Sense::click());
            b.named(egui::Role::Button, &format!("Reset {}", f.title));
            let c = if b.hovered() { theme::ACCENT } else { theme::FAINT };
            let font = egui::FontId::proportional(12.5);
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, icons::ARROW_U_UP_LEFT, font, c);
            if b.on_hover_text(format!("Back to the default: {}", short(&f.default))).clicked() {
                reset(cx, items, f);
            }
        }
    });
    if let Some(told) = &by {
        crate::review::under(ui, cx, told, &f.path);
    }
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
pub(super) fn reset(cx: &mut Cx, items: &[Item], f: &Field) {
    cx.ed.edit(&format!("Reset {}", f.title.to_lowercase()), |p| each(p, items, |p, i| p.unset(i, &f.path)));
}

pub enum Change {
    All(Value),
    Each(Vec<Value>),
}
fn change(ctx: &Context, ed: &mut Editor, items: &[Item], f: &Field, c: Change) {
    ed.step(ctx, &format!("Set {}", f.title.to_lowercase()), |p| {
        for (k, i) in items.iter().enumerate() {
            let v = match &c {
                Change::All(v) => v,
                Change::Each(v) => &v[k],
            };
            let whole = v.as_f64().filter(|_| f.default.is_i64() || f.default.is_u64()).map(|x| x.round() as i64);
            let mut v = &whole.map_or(v.clone(), Value::from);
            if f.default.is_null() && v == "" {
                v = &Value::Null;
            }
            if !p.get(*i, &f.path).is_some_and(|o| equal(&o, v)) {
                put(p, *i, &f.path, v)?;
            }
        }
        Ok(())
    });
}
pub(super) fn put(p: &mut Project, i: Item, path: &str, v: &Value) -> Result<()> {
    if i.row.is_some() && p.set(i, path, v.clone()).is_ok() {
        return Ok(());
    }
    p.set(i.thing, path, v.clone())?;
    if path == "kind" { crate::data::strip(p, i.thing) } else { solid::refit(p, i.thing, path) }
}
fn each(p: &mut Project, items: &[Item], f: impl Fn(&mut Project, Item) -> Result<()>) -> Result<()> {
    items.iter().try_for_each(|i| f(p, *i))
}

impl Editor {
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
        if self.editing.is_none() || !self.docs.p.is_open() {
            self.docs.p.begin(label);
            self.editing = id;
        }
        if let Err(e) = f(&mut self.docs.p) {
            self.toasts.add(crate::toast::Tone::Bad, format!("{e:#}"));
        }
    }
    pub fn end_step(&mut self, ctx: &Context) {
        if self.editing.is_some() && self.editing != active(ctx) {
            self.docs.p.commit();
            self.editing = None;
        }
    }
}
fn active(ctx: &Context) -> Option<Id> {
    ctx.dragged_id().or_else(|| ctx.memory(|m| m.focused()))
}
