use super::{forms::Line, sheet::Sheet};
use crate::{editor::Cx, edits::objects::run, inspector::form::Change};
use anyhow::Result;
use egui::Context;
use skald_edit::{Item, Project, Value, json, schema::equal};

pub fn set(ctx: &Context, cx: &mut Cx, sheet: &Sheet, line: &Line, new: Change) {
    let now = sheet.values(&cx.ed.docs.p, &line.path);
    let steps = plan(&now, &new);
    if steps.is_empty() {
        return;
    }
    let bare = line.field.default.is_null();
    cx.ed.step(ctx, "", |p| {
        steps.into_iter().try_for_each(|(of, value)| {
            let items: Vec<Item> = of.into_iter().map(|k| sheet.items[k]).collect();
            put(p, &items, &line.path, value, bare)
        })
    });
}
pub fn unset(cx: &mut Cx, sheet: &Sheet, path: &str) {
    cx.ed.act_on("object.unset", &sheet.items, json!({ "key": path }));
}
pub fn put(p: &mut Project, items: &[Item], path: &str, value: Value, bare: bool) -> Result<()> {
    if value.is_null() || bare && value == "" {
        return run(p, "object.unset", items, json!({ "key": path })).map(drop);
    }
    let whole = value.as_f64().filter(|n| n.fract() != 0.0).map(|n| n.round() as i64);
    let Err(why) = run(p, "object.set", items, json!({ "key": path, "value": value })) else { return Ok(()) };
    let whole = whole.map(|n| run(p, "object.set", items, json!({ "key": path, "value": n })));
    if whole.is_some_and(|done| done.is_ok()) { Ok(()) } else { Err(why) }
}
fn plan(now: &[Value], new: &Change) -> Vec<(Vec<usize>, Value)> {
    let to = |k: usize| match new {
        Change::All(v) => Some(v),
        Change::Each(v) => v.get(k),
    };
    let differs = |k: &usize| to(*k).is_some_and(|v| !equal(v, &now[*k]));
    let all: Vec<usize> = (0..now.len()).filter(differs).collect();
    let Some(first) = all.first().and_then(|k| to(*k)) else { return vec![] };
    if all.iter().all(|k| to(*k).is_some_and(|v| equal(v, first))) {
        return vec![(all, first.clone())];
    }
    let by = shift(&now[all[0]], first);
    let same = |k: &usize| to(*k).and_then(|v| shift(&now[*k], v)) == by;
    if let Some(by) = by.as_ref().filter(|_| all.iter().all(same)) {
        let text: Vec<String> = by.iter().map(|n| (*n as f64 / 1e4).to_string()).collect();
        return vec![(all, format!("+{}", text.join(";")).into())];
    }
    all.into_iter().filter_map(|k| Some((vec![k], to(k)?.clone()))).collect()
}
fn shift(old: &Value, new: &Value) -> Option<Vec<i64>> {
    let by = |(a, b): (&Value, &Value)| Some(((b.as_f64()? - a.as_f64()?) * 1e4).round() as i64);
    match (old, new) {
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() && !a.is_empty() => a.iter().zip(b).map(by).collect(),
        (Value::Number(_), Value::Number(_)) => Some(vec![by((old, new))?]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn several_objects_change_in_as_few_steps_as_possible() {
        let now = [json!(1), json!(2), json!(4)];
        let one = plan(&now, &Change::All(json!(2)));
        assert_eq!(one, [(vec![0, 2], json!(2))]);
        let by = plan(&now, &Change::Each(vec![json!(1.5), json!(2.5), json!(4.5)]));
        assert_eq!(by, [(vec![0, 1, 2], json!("+0.5"))]);
        let each = plan(&now, &Change::Each(vec![json!(2), json!(4), json!(8)]));
        assert_eq!(each.len(), 3);
        let far = [json!([0, 1, 0]), json!([2, 1, 0])];
        let by = plan(&far, &Change::Each(vec![json!([0, 0.5, 0]), json!([2, 0.5, 0])]));
        assert_eq!(by, [(vec![0, 1], json!("+0;-0.5;0"))]);
        assert!(plan(&now, &Change::Each(now.to_vec())).is_empty());
    }
}
