//! Materialien: Vorschau an der Kugel, Texturen, Glanz und Alter, und was alles daraus gemacht ist.
//! Alles steht in `materials.toml` und in `materials/*.toml`, das Spiel im Bild zeigt jede Änderung sofort.
mod clear;
mod fields;
mod stack;

use crate::{
    action::Action,
    asset::{Asset, AssetKind},
    editor::Cx,
    inspector::{form, pick},
    library::{uses, wears},
    panel::{Home, Panel, PanelInfo},
    preview,
    prompt::Prompt,
    theme::{self, icons, widgets},
    toast::Tone,
    viewport,
};
use egui::{Rect, RichText, ScrollArea, Ui, UiBuilder, vec2};
use serde_json::{Value, json};
use skald_edit::{Project, ThingId};

pub const PANEL: PanelInfo = PanelInfo {
    id: "material",
    title: "Material",
    icon: icons::PALETTE,
    help: "Textures, shine, relief, moss and dirt of a surface, with a preview that turns",
    home: Home::Right,
    actions: ACTIONS,
    make: || Box::new(Sheet),
};
const ACTIONS: &[Action] = &[
    Action::new("material.new", "New material …", "", |cx| {
        let hint = "Its name in materials.toml. Things use it through their field Materials";
        cx.ed.prompt = Some(Prompt::new("New material", hint, "", |cx, n| create(cx, n, false)));
    })
    .icon(icons::PALETTE)
    .menu("Create"),
    Action::new("material.copy", "Duplicate the material …", "", |cx| {
        let hint = "A copy of the open material under a new name";
        let name = format!("{}_2", cx.ed.material.name);
        cx.ed.prompt = Some(Prompt::new("Duplicate the material", hint, &name, |cx, n| create(cx, n, true)));
    })
    .icon(icons::COPY)
    .when(|cx| cx.ed.material.thing.is_some()),
];

#[derive(Default)]
pub struct Open {
    /// Leer: keines
    pub name: String,
    thing: Option<ThingId>,
}
impl crate::Editor {
    /// Dieses Material zeigen
    pub fn open_material(&mut self, name: &str) {
        self.material = Open { name: name.into(), thing: None };
        self.show.push("material".into());
    }
}
/// Tabelle dieses Materials. Es darf in jeder der Dateien stehen
pub(crate) fn find(p: &mut Project, name: &str) -> Option<ThingId> {
    let _ = p.open("materials.toml");
    let more = p.open_folder("materials").unwrap_or_default();
    std::iter::once("materials.toml").chain(more.iter().map(|f| f.as_str())).find_map(|f| p.table(f, name))
}
fn create(cx: &mut Cx, name: &str, copy: bool) {
    let name = name.trim().to_lowercase().replace([' ', '.', '/'], "_");
    if name.is_empty() {
        return;
    }
    if find(&mut cx.ed.docs.p, &name).is_some() {
        cx.ed.toasts.add(Tone::Bad, format!("There already is a material called {name}"));
        return cx.ed.open_material(&name);
    }
    let old = cx.ed.material.thing.filter(|_| copy);
    // Irgendeine Textur, die es sicher gibt
    let set = cx.ed.library.names(AssetKind::Texture).find(|n| *n == "rock").map(String::from);
    let set = set.or_else(|| cx.ed.library.names(AssetKind::Texture).next().map(String::from));
    let new = json!({ "a": { "set": set.unwrap_or("snow_packed".into()) } });
    let done = cx.ed.edit(&format!("New material {name}"), |p| {
        let v = old.and_then(|o| p.values(o).cloned()).unwrap_or(new);
        let file = old.and_then(|o| p.info(o)).map_or("materials.toml".into(), |i| i.file.to_string());
        p.open_or_create(&file)?;
        p.add_table(&file, &name, false, v)
    });
    if done.is_some() {
        cx.ed.open_material(&name);
    }
}
/// Materialien der ausgewählten Dinge
fn worn(cx: &Cx) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let Some(l) = &cx.live else { return out };
    let w = l.game.world.borrow();
    for id in cx.ed.select.items().iter().take(8).flat_map(|i| cx.ed.docs.map.ids(*i)).take(32) {
        let Some(e) = w.get(id) else { continue };
        for m in l.a.models.get(&e.model).iter().flat_map(|m| &m.materials).filter(|m| !m.is_empty()) {
            let m = e.paint.as_ref().and_then(|p| p.get(m)).unwrap_or(m);
            if !out.contains(m) && out.len() < 12 {
                out.push(m.clone());
            }
        }
    }
    out
}

struct Sheet;
impl Panel for Sheet {
    fn margin(&self) -> i8 {
        8
    }
    fn state(&self) -> Value {
        Value::Null
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        head(ui, cx);
        let name = cx.ed.material.name.clone();
        let known = cx.ed.material.thing.filter(|t| cx.ed.docs.p.info(*t).is_some_and(|i| i.key == name));
        let thing = known.or_else(|| find(&mut cx.ed.docs.p, &name).filter(|_| !name.is_empty()));
        cx.ed.material.thing = thing;
        let Some(id) = thing else {
            let more = "Choose one above, or click a thing in the picture and take one of its materials";
            return widgets::empty(ui, icons::PALETTE, "No material is open", more);
        };
        let asset = Asset { kind: AssetKind::Material, name: name.clone() };
        // Breit: Vorschau daneben, sonst darüber
        let all = ui.available_rect_before_wrap();
        let wide = all.width() > 620.0;
        let side =
            if wide { (all.width() * 0.4).min(all.height() - 30.0) } else { all.width().min(all.height() * 0.4) };
        let side = side.clamp(90.0, 420.0);
        let pic = Rect::from_min_size(all.min, vec2(if wide { side } else { all.width() }, side));
        preview::ui(ui, cx, &asset, pic);
        let rest = if wide { all.with_min_x(pic.right() + 10.0) } else { all.with_min_y(pic.bottom() + 6.0) };
        ui.scope_builder(UiBuilder::new().max_rect(rest), |ui| {
            used(ui, cx, &asset);
            ScrollArea::vertical().auto_shrink(false).id_salt(&name).show(ui, |ui| {
                form::show(ui, cx, &[id.into()], fields::own(), "");
                stack::ui(ui, cx, id);
                ui.add_space(12.0);
            });
        });
    }
}
/// Auswahl, und was die angeklickten Dinge tragen
fn head(ui: &mut Ui, cx: &mut Cx) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let now = cx.ed.material.name.clone();
        let w = (ui.available_width() - 60.0).clamp(80.0, 320.0);
        let new = ui.scope(|ui| {
            ui.set_width(w);
            ui.name_inputs("Material", |ui| pick::one(ui, cx, AssetKind::Material, &now, true))
        });
        if let Some(n) = new.inner {
            cx.ed.material = Open { name: n, thing: None };
        }
        if widgets::mini(ui, icons::PLUS, "New material").clicked() {
            cx.ed.run("material.new");
        }
        if cx.ed.material.thing.is_some() && widgets::mini(ui, icons::COPY, "Duplicate under a new name").clicked() {
            cx.ed.run("material.copy");
        }
    });
    let worn = worn(cx);
    if !worn.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(RichText::new("Selected:").size(11.5).color(theme::FAINT));
            for m in &worn {
                let on = *m == cx.ed.material.name;
                if ui.selectable_label(on, RichText::new(m).size(12.0)).clicked() {
                    cx.ed.material = Open { name: m.clone(), thing: None };
                }
            }
        });
    }
    ui.add_space(4.0);
}
/// Eine Zeile: wie viele Dinge der Szene so aussehen
fn used(ui: &mut Ui, cx: &mut Cx, a: &Asset) {
    let n = cx.live.as_ref().map_or(0, |l| {
        let w = l.game.world.borrow();
        w.entities.iter().filter(|e| wears(l.a, &e.model, e.paint.as_deref(), &a.name)).count()
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let t = match n {
            0 => "Nothing in this scene uses it".to_string(),
            n => format!("Used by {} in this scene", crate::edits::count(n)),
        };
        ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
        if n > 0 && widgets::mini(ui, icons::SELECTION_ALL, "Select them").clicked() {
            let all = uses(cx, a);
            cx.ed.select.set(all);
        }
        let some = !cx.ed.select.is_empty();
        if some && widgets::mini(ui, icons::PAINT_BUCKET, "Put it on the selection").clicked() {
            for i in cx.ed.select.items().to_vec() {
                if let Err(e) = viewport::put_on(cx, i, &a.name) {
                    cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
                }
            }
        }
    });
    ui.add_space(3.0);
}
