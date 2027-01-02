use super::{
    change,
    forms::{Line, Look},
    list, needs, object, row,
    sheet::Sheet,
};
use crate::{
    editor::Cx,
    edits::objects::run,
    inspector::{
        cell::many,
        form::{Change, short},
        hints::Hint,
        value,
    },
    theme,
};
use egui::{Button, RichText, Ui};
use skald_edit::{Value, json, schema::equal};

pub fn hit(line: &Line, filter: &str) -> bool {
    let text = || format!("{} {}", line.field.title, line.path).to_lowercase();
    filter.is_empty() || text().contains(&filter.to_lowercase())
}
pub fn line(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, line: &Line) {
    if line.look == Look::Group {
        ui.horizontal(|ui| {
            ui.add_space(10.0 * line.level as f32 + 6.0);
            ui.label(theme::strong(&line.field.title).size(11.5)).on_hover_text(line.field.help);
        });
        return;
    }
    let (p, path) = (&cx.ed.docs.p, line.path.as_str());
    let vals = sheet.values(p, path);
    let own = sheet.is_written(path);
    let made = sheet.is_copy();
    let below = sheet.below(p, path).filter(|_| made && own && sheet.items.len() == 1);
    let usual = if made { "Back to the prefab" } else { "Back to the default" };
    let first = if made { sheet.below(p, path) } else { Some(line.field.default.clone()) };
    let first = first.filter(|v| !v.is_null()).as_ref().map_or_else(|| "not set".into(), short);
    let by = match sheet.items[..] {
        [one] if one.row.is_none() => cx.ed.review.of_key(p, one.thing, path),
        _ => None,
    };
    let one = row::Row {
        path,
        title: &line.field.title,
        help: line.field.help,
        usual: first.clone(),
        level: line.level,
        own,
        differs: made && own,
        many: vals.first().is_some_and(|v| many(line.field.hint, v)),
        below: below.filter(|v| !v.is_null() && !v.is_array()).as_ref().map(short),
        back: (own && (made || !line.must)).then(|| format!("{usual}: {first}")),
        by: by.as_ref(),
    };
    let mut new = None;
    let back = row::show(
        ui,
        cx,
        &one,
        |ui, cx| menu(ui, cx, sheet, line, one.back.is_some()),
        |ui, cx| new = input(ui, cx, sheet, line, &vals),
    );
    if let Some(told) = &by {
        crate::review::under(ui, cx, told, path);
    }
    if back {
        change::unset(cx, sheet, path);
    } else if let Some(new) = new {
        change::set(ui.ctx(), cx, sheet, line, new);
    }
}
pub fn input(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, line: &Line, vals: &[Value]) -> Option<Change> {
    let first = vals.first()?;
    let same = vals.iter().all(|v| equal(v, first));
    let numbers =
        |v: &Value| v.as_array().is_some_and(|a| (1..=4).contains(&a.len()) && a.iter().all(Value::is_number));
    let text = first.as_str().unwrap_or_default();
    match line.look {
        Look::Group => None,
        Look::Script => {
            ui.label(RichText::new("only a script gives this").size(12.0).color(theme::faint()));
            None
        }
        Look::Object => object::one(ui, cx, sheet, text, same).map(|t| Change::All(t.into())),
        Look::Objects => object::many(ui, cx, sheet, first, same).map(Change::All),
        Look::Text => crate::inspector::text::line(ui, text, same).map(|t| Change::All(t.into())),
        Look::List if needs::is(&line.path) => needs::ui(ui, cx, sheet, line, first, same).map(Change::All),
        Look::List if line.field.hint == Hint::Words || !vals.iter().all(numbers) => {
            list::ui(ui, first, same).map(Change::All)
        }
        _ if cx.ed.look.flat && ["pos", "rot"].contains(&line.path.as_str()) => flat(ui, cx, sheet, line, vals),
        _ => {
            let mut field = line.field.clone();
            if field.hint == Hint::Color && first.as_array().is_some_and(|c| c.len() == 4) {
                field.hint = Hint::Tint;
            }
            value::ui(ui, cx, &sheet.items, &field, vals)
        }
    }
}
fn flat(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, line: &Line, vals: &[Value]) -> Option<Change> {
    let turn = line.path == "rot";
    let part = |v: &Value| match v.as_array().map(Vec::as_slice) {
        Some([_, _, roll]) if turn => roll.clone(),
        Some([x, y, z]) if z.as_f64() == Some(0.0) => json!([x, y]),
        _ => v.clone(),
    };
    let (mut field, vals) = (line.field.clone(), vals.iter().map(part).collect::<Vec<_>>());
    if turn {
        (field.default, field.hint) = (0.into(), Hint::Step(0.5, "°"));
    }
    value::ui(ui, cx, &sheet.items, &field, &vals)
}
fn menu(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, line: &Line, back: bool) {
    let path = line.path.as_str();
    let usual = if sheet.is_copy() { "Back to the prefab" } else { "Back to the default" };
    if ui.add_enabled(back, Button::new(usual)).clicked() {
        change::unset(cx, sheet, path);
        ui.close();
    }
    let one = sheet.items.len() == 1 && sheet.is_copy() && sheet.is_written(path);
    if one && ui.button("Apply to the prefab").on_hover_text("Every copy gets this value").clicked() {
        let done = run(&mut cx.ed.docs.p, "prefab.apply", &sheet.items, json!({ "key": path }));
        cx.ed.told(done);
        ui.close();
    }
    ui.separator();
    if ui.button("Copy the key").clicked() {
        ui.ctx().copy_text(path.into());
        ui.close();
    }
    if ui.button("Copy the value").clicked() {
        let value = sheet.values(&cx.ed.docs.p, path).swap_remove(0);
        ui.ctx().copy_text(value.to_string());
        cx.ed.values = vec![(path.into(), value)];
        ui.close();
    }
    let front = path.split('.').next().unwrap_or(path);
    if path != front && ui.button(format!("Copy all values of {front}")).clicked() {
        let part = sheet.parts.iter().find(|p| p.word == front);
        let lines = part.into_iter().flat_map(|p| &p.lines).filter(|l| l.look != Look::Group);
        let full = &sheet.full[0];
        cx.ed.values = lines.filter_map(|l| Some((l.path.clone(), full.get(&l.path)?))).collect();
        ui.close();
    }
    let new: Vec<(String, Value)> = cx.ed.values.iter().filter(|v| sheet.takes(&v.0)).cloned().collect();
    let title = match new.as_slice() {
        [one] => format!("Paste {} = {}", one.0, short(&one.1)),
        all => format!("Paste {} values", all.len()),
    };
    if !new.is_empty() && ui.button(title).clicked() {
        cx.ed.edit("", |p| new.into_iter().try_for_each(|(path, v)| change::put(p, &sheet.items, &path, v, false)));
        ui.close();
    }
}
