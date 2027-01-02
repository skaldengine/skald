use crate::{
    editor::Cx,
    edits::objects,
    named::Named,
    theme::{self, icons, widgets},
    viewport::place_of,
};
use egui::{Align2, Color32, FontId, ScrollArea, Sense, Ui, vec2};
use glam::Vec3;
use skald_core::scene::LightDesc;
use skald_edit::{Info, Item, Kind, ThingKind, Value};

const HIGH: f32 = 24.0;

#[derive(Default)]
pub struct Lamps {
    of: Option<(u64, bool)>,
    all: Vec<Lamp>,
}
#[derive(Clone, PartialEq, Debug)]
struct Lamp {
    item: Item,
    name: String,
    ink: Color32,
    power: f32,
    range: f32,
    shadow: bool,
    reach: usize,
}
impl Lamps {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let now = Some((cx.ed.docs.stamp(), cx.live.is_some()));
        if self.of != now {
            self.all = gather(cx);
            self.of = now;
        }
        let shadows = self.all.iter().filter(|l| l.shadow).count();
        let title = format!("Lamps   {}, {shadows} with shadow", self.all.len());
        let mut only = false;
        let is_only = cx.ed.look.debug == crate::viewport::LIGHT;
        let open = widgets::section_as(ui, "Lamps", &title, icons::LIGHTBULB, false, |ui| {
            let icon = theme::icon(icons::SUN_DIM);
            only = widgets::tool(ui, true, is_only, icon, "Light only: the picture without colours", 26.0).clicked();
        });
        if only {
            cx.ed.run("view.light");
        }
        if !open {
            return;
        }
        if self.all.is_empty() {
            ui.weak("This scene has no lamps");
            return;
        }
        ScrollArea::vertical().id_salt("lamps").max_height(HIGH * 9.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for l in &self.all {
                if row(ui, l, cx.ed.select.has(l.item)) {
                    cx.ed.select.only(l.item);
                }
            }
        });
    }
}
fn row(ui: &mut Ui, l: &Lamp, on: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    let fill = match (on, resp.hovered()) {
        (true, _) => theme::select(),
        (_, true) => theme::hover(),
        _ => Color32::TRANSPARENT,
    };
    let (g, small) = (ui.painter(), FontId::proportional(11.5));
    g.rect_filled(r, theme::ROUND, fill);
    g.circle_filled(r.left_center() + vec2(14.0, 0.0), 5.0, l.ink);
    let name = widgets::cut(ui, &l.name, 12.5, theme::text(), (r.width() - 190.0).max(40.0));
    g.galley(r.left_center() + vec2(28.0, -name.size().y / 2.0), name, theme::text());
    let right = |x: f32, text: String, ink: Color32| {
        g.text(r.right_center() - vec2(x, 0.0), Align2::RIGHT_CENTER, text, small.clone(), ink)
    };
    right(126.0, format!("{}", l.power), theme::text());
    right(78.0, format!("{} m", l.range), theme::weak());
    right(32.0, format!("{} {}", icons::CUBE, l.reach), theme::weak());
    right(8.0, icons::DROP_HALF.into(), if l.shadow { theme::bright() } else { theme::line() });
    let shadow = if l.shadow { "with shadow" } else { "without shadow" };
    let tip = format!("Power {}, range {} m, reaches {} objects, {shadow}", l.power, l.range, l.reach);
    resp.named(egui::Role::Row, &l.name).on(on).holds(&tip);
    resp.on_hover_text(tip).clicked()
}
fn gather(cx: &mut Cx) -> Vec<Lamp> {
    let list = cx.ed.docs.list();
    let place = |i: &Info| place_of(cx, i.id.into()).map(|p| p.pos);
    let things = || list.iter().filter(|i| matches!(i.kind, Kind::Thing(_)));
    let p = &cx.ed.docs.p;
    let stands = |i: &&Info| i.kind == Kind::Thing(ThingKind::Entity);
    let mut lit: Vec<Vec3> = things().filter(stands).filter_map(place).collect();
    let (seen, lamps) = objects::seen_and_lit(p, &cx.ed.stage_file());
    lit.extend(seen.into_iter().filter_map(|i| place_of(cx, i)).map(|q| q.pos));
    let mut all: Vec<Lamp> = vec![];
    let old = things().filter(|i| !objects::is_object(p, i.id.into())).filter_map(|i| {
        let values = p.values(i.id).and_then(|v| light(i, v))?;
        Some((place(i), read(values, i.id.into(), &i.label)))
    });
    let new = lamps.iter().map(|(i, name, v)| (place_of(cx, *i).map(|q| q.pos), read(v, *i, name)));
    for (at, mut lamp) in old.chain(new) {
        let near = |p: &&Vec3| at.is_some_and(|at| at.distance(**p) <= lamp.range);
        lamp.reach = lit.iter().filter(near).count();
        all.push(lamp);
    }
    all.sort_by(|a, b| b.reach.cmp(&a.reach).then_with(|| a.name.cmp(&b.name)));
    all
}
fn light<'v>(i: &Info, values: &'v Value) -> Option<&'v Value> {
    if i.kind == Kind::Thing(ThingKind::Light) { Some(values) } else { values.get("light") }
}
fn read(v: &Value, item: Item, name: &str) -> Lamp {
    let usual = LightDesc::default();
    let number = |k: &str, usual: f32| v.get(k).and_then(Value::as_f64).map_or(usual, |n| n as f32);
    let part = |k: usize| v.get("color").and_then(|c| c.get(k)).and_then(Value::as_f64).unwrap_or(1.0) as f32;
    let color = [part(0), part(1), part(2)];
    let most = color.into_iter().fold(1e-3, f32::max);
    let [r, g, b] = color.map(|c| ((c.max(0.0) / most).powf(1.0 / 2.2) * 255.0) as u8);
    Lamp {
        item,
        name: name.into(),
        ink: Color32::from_rgb(r, g, b),
        power: number("power", usual.strength()),
        range: number("range", usual.range),
        shadow: v.get("shadow").and_then(Value::as_bool).unwrap_or(usual.shadow),
        reach: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::{ThingId, json};
    fn info(kind: ThingKind) -> Info {
        let (key, name) = (kind.key().to_string(), "lamp".to_string());
        let (label, file, group) = (name.clone(), "scenes/a.toml".into(), String::new());
        Info { id: ThingId(1), kind: Kind::Thing(kind), key, name, label, file, line: 1, group, rows: 0 }
    }
    #[test]
    fn a_lamp_stands_alone_or_belongs_to_an_object() {
        let own = json!({"power": 40, "range": 6.5, "color": [1.0, 0.5, 0.0], "shadow": false});
        let alone = info(ThingKind::Light);
        let l = read(light(&alone, &own).unwrap(), alone.id.into(), "lamp");
        assert_eq!((l.power, l.range, l.shadow), (40.0, 6.5, false));
        assert_eq!((l.ink.r(), l.ink.b()), (255, 0));
        let carried = info(ThingKind::Entity);
        assert!(light(&carried, &own).is_none());
        let held = json!({"model": "lantern", "light": {}});
        let l = read(light(&carried, &held).unwrap(), carried.id.into(), "lantern");
        assert_eq!((l.power, l.range, l.shadow), (10.0, 18.0, true));
    }
}
