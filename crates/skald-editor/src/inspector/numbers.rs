use super::{
    form::Change,
    hints::Hint,
    schema::Field,
    slide::{Slide, fit, less, trim},
    sum,
    value::{n, tidy},
};
use crate::{
    named::Named,
    theme::{self, icons},
};
use egui::{Button, DragValue, Response, RichText, Ui, vec2};
use skald_edit::{Value, json};
use std::cell::RefCell;

pub(super) fn number(ui: &mut Ui, h: Hint, vals: &[Value]) -> Option<Change> {
    let (lo, hi, unit, log) = match h {
        Hint::Range(a, b, u) => (a as f64, b as f64, u, false),
        Hint::Log(a, b, u) => (a as f64, b as f64, u, true),
        Hint::Step(..) | Hint::Auto => return parts(ui, h, vals, 1),
        _ => (0.0, 1.0, "", false),
    };
    let now: Vec<f64> = vals.iter().map(n).collect();
    let new = Slide { lo, hi, log, unit }.ui(ui, &now)?;
    Some(Change::Each(new.into_iter().map(tidy).collect()))
}
fn mixed(d: DragValue, same: bool) -> DragValue {
    if same { d } else { d.custom_formatter(|_, _| "—".into()) }
}
pub fn vector(ui: &mut Ui, h: Hint, vals: &[Value]) -> Option<Change> {
    let k = vals.iter().map(|v| v.as_array().map_or(0, |a| a.len())).min().unwrap_or(0);
    parts(ui, h, vals, k.max(1))
}
fn parts(ui: &mut Ui, h: Hint, vals: &[Value], k: usize) -> Option<Change> {
    some(ui, h, vals, 0..k)
}
pub(super) fn grid(ui: &mut Ui, vals: &[Value], k: usize) -> Option<Change> {
    let n = vals[0].as_array().map_or(0, |a| a.len());
    ui.vertical(|ui| (0..n / k).filter_map(|i| some(ui, Hint::Auto, vals, i * k..(i + 1) * k)).last()).inner
}
fn some(ui: &mut Ui, h: Hint, vals: &[Value], which: std::ops::Range<usize>) -> Option<Change> {
    let (first, k) = (which.start, which.len());
    let (step, unit) = match h {
        Hint::Step(s, u) => (s as f64, u),
        Hint::Range(a, b, u) | Hint::Log(a, b, u) => ((b - a) as f64 * 0.002, u),
        _ => (0.01, ""),
    };
    let get = |v: &Value, i: usize| if v.is_array() { n(&v[i]) } else { n(v) };
    let mut out = None;
    let row = ui.allocate_space(vec2(ui.available_width(), theme::ROW)).1;
    let w = (row.width() - 3.0 * (k - 1) as f32) / k as f32;
    let fine = if step < 0.002 { 1e4 } else { 1e3 };
    let round = move |v: f64| (v * fine).round() / fine;
    let font = egui::TextStyle::Body.resolve(ui.style());
    let gap = if k > 1 { 3.0 } else { ui.spacing().button_padding.x };
    let fits = |t: &str| ui.painter().layout_no_wrap(t.into(), font.clone(), theme::TEXT).size().x <= w - 2.0 * gap;
    let end = if which.clone().all(|i| fits(&(trim(round(get(&vals[0], i))) + unit))) { unit } else { "" };
    let digits: Vec<Option<usize>> =
        which.clone().map(|i| fit(round(get(&vals[0], i)), |t| fits(&format!("{t}{end}")))).collect();
    ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = gap;
        for c in 0..k {
            let i = first + c;
            let now: Vec<f64> = vals.iter().map(|v| get(v, i)).collect();
            let one = now[0];
            let same = now.iter().all(|v| *v as f32 == one as f32);
            let mut x = one;
            let few = digits[c];
            let shown = move |v: f64| less(round(v), few);
            let r = egui::Rect::from_min_size(row.min + vec2((w + 3.0) * c as f32, 0.0), vec2(w, theme::ROW));
            let said = RefCell::new(None);
            let d = DragValue::new(&mut x).speed(step).suffix(end).max_decimals(4).update_while_editing(false);
            let d = d.custom_formatter(move |v, _| shown(v)).custom_parser(|t| {
                *said.borrow_mut() = Some(t.to_string());
                sum::plain(t, unit)
            });
            let resp = ui.put(r.shrink2(vec2(0.0, 1.0)), mixed(d, same));
            crate::shell::focus::hold(&resp);
            resp.node(|n| n.clear_label());
            let full = trim(round(one));
            let resp = if same && shown(one) != full { resp.on_hover_text(full + unit) } else { resp };
            if (2..=3).contains(&k) && h != Hint::Auto {
                let c = if k == 3 { theme::AXES[i] } else { theme::AXES[i * 2] };
                let bar = egui::Rect::from_min_size(r.min + vec2(1.0, 4.0), vec2(2.0, r.height() - 8.0));
                ui.painter().rect_filled(bar, 1.0, c.gamma_multiply(0.85));
            }
            let said: Option<String> = said.into_inner();
            let new = match said.filter(|t| !same || *t != shown(one)) {
                Some(t) => reckon(ui, &resp, &t, unit, &now),
                None if x != one && (resp.dragged() || resp.has_focus()) => {
                    Some(now.iter().map(|v| v + x - one).collect::<Vec<_>>())
                }
                None => None,
            };
            if let Some(new) = new {
                let set = |(v, to): (&Value, f64)| {
                    let to = tidy(to);
                    match v.as_array() {
                        Some(a) => {
                            let mut a = a.clone();
                            a.get_mut(i).into_iter().for_each(|x| *x = to.clone());
                            Value::Array(a.iter().map(|v| tidy(n(v))).collect())
                        }
                        None => to,
                    }
                };
                out = Some(Change::Each(vals.iter().zip(new).map(set).collect()));
            }
        }
    });
    out
}
fn reckon(ui: &Ui, r: &Response, t: &str, unit: &str, now: &[f64]) -> Option<Vec<f64>> {
    let (id, nr) = (r.id.with("sum"), ui.ctx().cumulative_pass_nr());
    let old = ui.data(|d| d.get_temp::<u64>(id));
    if !r.lost_focus() || old.is_some_and(|o| nr - o < 3) {
        return None;
    }
    let new = sum::apply(t, unit, now, nr)?;
    ui.data_mut(|d| d.insert_temp(id, nr));
    Some(new)
}
pub(super) fn scale(ui: &mut Ui, f: &Field, vals: &[Value]) -> Option<Change> {
    let three = vals[0].is_array();
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let (icon, tip) =
            if three { (icons::LINK_BREAK, "One size for all axes") } else { (icons::LINK, "Three separate sizes") };
        let lock = ui.add_sized(vec2(20.0, 20.0), Button::new(RichText::new(icon).size(12.0)).frame(false));
        lock.named(egui::Role::Button, tip);
        if lock.on_hover_text(tip).clicked() {
            let each = |v: &Value| match v.as_array() {
                Some(a) if three => a[0].clone(),
                Some(_) => v.clone(),
                None if three => v.clone(),
                None => json!([v, v, v]),
            };
            out = Some(Change::Each(vals.iter().map(each).collect()));
        }
        let own: Vec<Value> = vals.iter().filter(|v| v.is_array() == three).cloned().collect();
        let c = if own.len() == vals.len() { vector(ui, f.hint, vals) } else { None };
        out = out.take().or(c);
        if own.len() != vals.len() {
            ui.add(egui::Label::new(RichText::new("different kinds of scale").weak()).wrap());
        }
    });
    out
}
