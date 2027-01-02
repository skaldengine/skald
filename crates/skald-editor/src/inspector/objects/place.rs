use super::{fields, forms, row, sheet::Sheet, titles};
use crate::{
    editor::Cx,
    inspector::{form::Change, hints::Hint, schema::Field, value},
    theme::{self, icons, widgets},
};
use egui::{Id, RichText, Ui};
use glam::DVec3;
use skald_edit::{Item, Value, WorldPlace, json};

const ROWS: [(&str, &str, Hint, f64); 3] = [
    ("pos", "In the world", Hint::Step(0.01, " m"), 1e3),
    ("rot", "Turn in the world", Hint::Step(0.5, "°"), 1e2),
    ("scale", "Scale in the world", Hint::Step(0.005, "×"), 1e3),
];

pub fn ui(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, filter: &str) {
    if !filter.is_empty() && !sheet.place.iter().any(|l| fields::hit(l, filter)) {
        return;
    }
    let id = Id::unique("object place in the world");
    let mut world = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let open = widgets::section(ui, "Place", icons::ARROWS_OUT_CARDINAL, true, |ui| {
        let tip = if world { "Show the place from the parent" } else { "Show the place in the world" };
        let icon = if world { icons::GLOBE_HEMISPHERE_WEST } else { icons::TREE_STRUCTURE };
        let button = widgets::tool(ui, true, world, theme::icon(icon), tip, 26.0);
        if button.on_hover_text(tip).clicked() {
            world = !world;
        }
    });
    ui.data_mut(|d| d.insert_temp(id, world));
    if !open && filter.is_empty() {
        return;
    }
    ui.spacing_mut().item_spacing.y = 2.0;
    let read = || sheet.items.iter().map(|i| cx.ed.docs.p.world_place(*i)).collect::<Option<Vec<WorldPlace>>>();
    let of = if world { read() } else { None };
    if let Some(places) = &of {
        if places.iter().any(|p| p.carried) {
            ui.label(RichText::new("It hangs on a figure, its place follows from the movement").color(theme::weak()));
        } else {
            ROWS.iter().for_each(|one| in_world(ui, cx, sheet, places, one));
        }
    }
    let flat = cx.ed.look.flat;
    let suits = |l: &&forms::Line| titles::suits(&l.path, flat) || sheet.is_written(&l.path);
    for line in sheet.place.iter().filter(|l| fields::hit(l, filter)).filter(suits) {
        if of.is_none() || !ROWS.iter().any(|r| r.0 == line.path) {
            fields::line(ui, cx, sheet, line);
        }
    }
    ui.add_space(5.0);
}
fn in_world(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, all: &[WorldPlace], one: &(&str, &str, Hint, f64)) {
    let (key, title, hint, fine) = *one;
    let part = |p: &WorldPlace| match key {
        "pos" => p.pos,
        "rot" => p.deg,
        _ => p.scale,
    };
    let shown = |p: &WorldPlace| json!(((part(p) * fine).round() / fine).to_array());
    let vals: Vec<Value> = all.iter().map(shown).collect();
    let path = format!("={key}");
    let field = Field {
        path: path.clone(),
        title: title.into(),
        section: "",
        part: None,
        default: Value::Null,
        shown: Value::Null,
        help: "",
        hint,
    };
    let help = "Counts from the middle of the scene. The file keeps the place from the parent";
    let line = row::Row { path: &path, title, help, own: true, many: true, ..Default::default() };
    let mut new = None;
    row::show(ui, cx, &line, |_, _| {}, |ui, cx| new = value::ui(ui, cx, &sheet.items, &field, &vals));
    let Some(new) = new else { return };
    let to = |k: usize| match &new {
        Change::All(v) => vector(v),
        Change::Each(v) => v.get(k).and_then(vector),
    };
    let changed = |k: &usize| to(*k) != vector(&vals[*k]);
    let moves: Vec<(Item, Option<DVec3>)> = (0..vals.len()).filter(changed).map(|k| (sheet.items[k], to(k))).collect();
    cx.ed.step(ui.ctx(), "Place in the world", |p| {
        moves.into_iter().try_for_each(|(item, v)| match key {
            "pos" => p.place_in_world(item, v, None, None),
            "rot" => p.place_in_world(item, None, v, None),
            _ => p.place_in_world(item, None, None, v),
        })
    });
}
fn vector(v: &Value) -> Option<DVec3> {
    let n = |i: usize| v.get(i).and_then(Value::as_f64);
    Some(DVec3::new(n(0)?, n(1)?, n(2)?))
}
