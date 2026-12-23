//! Das Eingabefeld für einen Wert, passend zu seiner Art. Haben mehrere Dinge verschiedene Werte, steht dort ein Strich.
use super::{
    curve,
    form::Change,
    hints::Hint,
    pick, points, ramp,
    schema::Field,
    shade,
    slide::{Slide, trim},
    strict, text, thing,
};
use crate::{
    editor::Cx,
    theme::{self, icons},
};
use egui::{Button, DragValue, RichText, Ui, vec2};
use skald_edit::{Item, Value, json, schema::equal};

/// `vals`: der geltende Wert je Ding. Rückgabe: was sich ändern soll
pub fn ui(ui: &mut Ui, cx: &mut Cx, items: &[Item], f: &Field, vals: &[Value]) -> Option<Change> {
    let same = vals.iter().all(|v| equal(v, &vals[0]));
    let first = &vals[0];
    // Der Typ kommt vom Wert im Text, sonst von der Vorgabe
    let kind = if first.is_null() { &f.default } else { first };
    let hint = match f.hint {
        Hint::Maybe(_, start) if first.is_null() => return missing(ui, start),
        Hint::Maybe(h, _) => *h,
        h => h,
    };
    if let Hint::Whole(h, least) = hint {
        let f = Field { hint: *h, ..f.clone() };
        return self::ui(ui, cx, items, &f, vals).map(|c| strict::whole(c, least));
    }
    match (hint, kind) {
        (Hint::Color, Value::Array(_)) => color(ui, first, same, false),
        (Hint::Tint, Value::Array(_)) => color(ui, first, same, true),
        (Hint::Asset(k), _) => {
            pick::one(ui, cx, k, first.as_str().unwrap_or_default(), same).map(|n| Change::All(json!(n)))
        }
        (Hint::Assets(k), _) => pick::many(ui, cx, k, first).map(Change::All),
        (Hint::Choice(c), _) => {
            let now = first.as_str().unwrap_or(if first.is_array() { "own points" } else { "none" });
            choice(ui, c, now, same)
        }
        (Hint::Either(all), _) if !first.is_array() => strict::either(ui, all, first, same),
        _ if f.path == "paint" || f.path.ends_with(".paint") => pick::paint(ui, cx, items, first).map(Change::All),
        (Hint::Shader, _) => shade::name(ui, cx, items, first.as_str().unwrap_or_default(), same),
        (Hint::Values, _) => shade::of_material(ui, cx, items, first),
        (Hint::Shade, _) => shade::of_thing(ui, cx, items, first, false),
        (Hint::Sparks, _) => shade::of_thing(ui, cx, items, first, true),
        (Hint::Words, _) => words(ui, first, same),
        (Hint::Points(names), _) => points::ui(ui, first, names, same),
        (Hint::Curve(names, start), _) => curve::ui(ui, first, names, start, same),
        (Hint::Ramp, _) => ramp::ui(ui, first, same),
        (Hint::Thing, _) => thing::name(ui, cx, first.as_str().unwrap_or_default(), same),
        (Hint::Point, _) => thing::point(ui, cx, f, vals, same),
        (Hint::Channels, _) => channels(ui, first, same),
        (Hint::Grid(k), Value::Array(a)) if a.len() % k == 0 => grid(ui, vals, k),
        (_, Value::Bool(b)) => toggle(ui, *b, same),
        (_, Value::Number(_)) if f.path == "scale" => scale(ui, f, vals),
        (h, Value::Number(_)) => number(ui, h, vals),
        (h, Value::Array(a)) if (1..=4).contains(&a.len()) && a.iter().all(|x| x.is_number()) => {
            if f.path == "scale" {
                scale(ui, f, vals)
            } else {
                vector(ui, h, vals)
            }
        }
        (Hint::Text, Value::String(t)) => text::long(ui, t, same).map(|t| Change::All(json!(t))),
        (_, Value::String(t)) => text::line(ui, t, same).map(|t| Change::All(json!(t))),
        (Hint::Free, _) => raw(ui, first, same, true),
        _ => raw(ui, first, same, false),
    }
}
/// Gibt es nicht. Ein Klick legt es an, der Pfeil daneben nimmt es wieder weg
fn missing(ui: &mut Ui, start: &str) -> Option<Change> {
    let b = Button::new(RichText::new("not set").size(12.0).color(theme::FAINT)).fill(theme::WELL);
    let r = ui.add_sized(vec2(ui.available_width(), theme::ROW - 2.0), b).on_hover_text("Click to give a value");
    r.clicked().then(|| Change::All(typed(start)))
}
fn toggle(ui: &mut Ui, on: bool, same: bool) -> Option<Change> {
    let (r, resp) = ui.allocate_exact_size(vec2(30.0, theme::ROW), egui::Sense::click());
    let k = if same { ui.ctx().animate_bool_responsive(resp.id, on) } else { 0.5 };
    let pill = egui::Rect::from_center_size(r.center(), vec2(28.0, 15.0));
    let fill = theme::WELL.lerp_to_gamma(if same { theme::ACCENT_DIM } else { theme::EDGE }, k);
    let line = if resp.hovered() { theme::EDGE } else { theme::LINE };
    ui.painter().rect(pill, 7.5, fill, egui::Stroke::new(1.0, line), egui::StrokeKind::Inside);
    let x = egui::lerp(pill.left() + 7.5..=pill.right() - 7.5, k);
    let knob = if on && same { theme::ACCENT } else { theme::WEAK };
    ui.painter().circle_filled(egui::pos2(x, pill.center().y), 5.0, knob);
    resp.clicked().then(|| Change::All(json!(!on || !same)))
}
fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
/// Vier Stellen hinter dem Komma sind genug, mehr macht den Text nur unleserlich
pub fn tidy(v: f64) -> Value {
    let v = (v * 1e4).round() / 1e4;
    if v == v.trunc() && v.abs() < 1e9 { json!(v as i64) } else { json!(v) }
}
fn number(ui: &mut Ui, h: Hint, vals: &[Value]) -> Option<Change> {
    let same = vals.iter().all(|v| equal(v, &vals[0]));
    let (lo, hi, unit, log) = match h {
        Hint::Range(a, b, u) => (a as f64, b as f64, u, false),
        Hint::Log(a, b, u) => (a as f64, b as f64, u, true),
        Hint::Step(..) | Hint::Auto => return parts(ui, h, vals, 1),
        _ => (0.0, 1.0, "", false),
    };
    let slide = Slide { lo, hi, log, unit, mixed: !same };
    slide.ui(ui, n(&vals[0])).map(|v| Change::All(tidy(v)))
}
fn mixed(d: DragValue, same: bool) -> DragValue {
    if same { d } else { d.custom_formatter(|_, _| "—".into()) }
}
pub fn vector(ui: &mut Ui, h: Hint, vals: &[Value]) -> Option<Change> {
    let k = vals.iter().map(|v| v.as_array().map_or(0, |a| a.len())).min().unwrap_or(0);
    parts(ui, h, vals, k.max(1))
}
/// Zahlen nebeneinander. Gezogen wird bei verschiedenen Werten für alle um dasselbe
fn parts(ui: &mut Ui, h: Hint, vals: &[Value], k: usize) -> Option<Change> {
    some(ui, h, vals, 0..k)
}
/// Neun Felder des Bildes und Ähnliches
fn grid(ui: &mut Ui, vals: &[Value], k: usize) -> Option<Change> {
    let n = vals[0].as_array().map_or(0, |a| a.len());
    ui.vertical(|ui| (0..n / k).filter_map(|i| some(ui, Hint::Auto, vals, i * k..(i + 1) * k)).last()).inner
}
/// Nur die Zahlen aus `which`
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
    ui.scope(|ui| {
        for c in 0..k {
            let i = first + c;
            let one = get(&vals[0], i);
            let same = vals.iter().all(|v| get(v, i) as f32 == one as f32);
            let mut x = one;
            let r = egui::Rect::from_min_size(row.min + vec2((w + 3.0) * c as f32, 0.0), vec2(w, theme::ROW));
            let d = DragValue::new(&mut x).speed(step).suffix(unit).max_decimals(3);
            let d = d.custom_formatter(|v, _| trim((v * 1e3).round() / 1e3));
            let resp = ui.put(r.shrink2(vec2(0.0, 1.0)), mixed(d, same));
            if (2..=3).contains(&k) && h != Hint::Auto {
                let c = if k == 3 { theme::AXES[i] } else { theme::AXES[i * 2] };
                let bar = egui::Rect::from_min_size(r.min + vec2(1.0, 4.0), vec2(2.0, r.height() - 8.0));
                ui.painter().rect_filled(bar, 1.0, c.gamma_multiply(0.85));
            }
            if x != one {
                let typed = !resp.dragged();
                let set = |v: &Value| {
                    let to = tidy(if typed { x } else { get(v, i) + x - one });
                    match v.as_array() {
                        Some(a) => {
                            let mut a = a.clone();
                            a[i] = to;
                            Value::Array(a.iter().map(|v| tidy(n(v))).collect())
                        }
                        None => to,
                    }
                };
                out = Some(Change::Each(vals.iter().map(set).collect()));
            }
        }
    });
    out
}
/// Eine Größe für alles oder drei, das Schloss schaltet um
fn scale(ui: &mut Ui, f: &Field, vals: &[Value]) -> Option<Change> {
    let three = vals[0].is_array();
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let (icon, tip) =
            if three { (icons::LINK_BREAK, "One size for all axes") } else { (icons::LINK, "Three separate sizes") };
        if ui
            .add_sized(vec2(20.0, 20.0), Button::new(RichText::new(icon).size(12.0)).frame(false))
            .on_hover_text(tip)
            .clicked()
        {
            let each = |v: &Value| match v.as_array() {
                Some(a) if three => a[0].clone(),
                Some(_) => v.clone(),
                None if three => v.clone(),
                None => json!([v, v, v]),
            };
            out = Some(Change::Each(vals.iter().map(each).collect()));
        }
        let own: Vec<Value> = vals.iter().filter(|v| v.is_array() == three).cloned().collect();
        let c = if own.len() == vals.len() { parts(ui, f.hint, vals, if three { 3 } else { 1 }) } else { None };
        out = out.take().or(c);
        if own.len() != vals.len() {
            ui.weak("different kinds of scale");
        }
    });
    out
}
fn color(ui: &mut Ui, v: &Value, same: bool, strength: bool) -> Option<Change> {
    let mut c = [0, 1, 2].map(|i| n(&v[i]) as f32);
    let old = (c, n(&v[3]) as f32);
    let mut a = old.1;
    ui.horizontal(|ui| {
        // Werte über 1 bleiben erhalten: Das Feld zeigt die Farbe, die Zahl dahinter die Helligkeit
        let top = c.iter().copied().fold(1.0f32, f32::max);
        let mut unit = c.map(|x| x / top);
        let w = if strength { ui.available_width() * 0.5 } else { ui.available_width() - 4.0 };
        ui.spacing_mut().interact_size = vec2(w.max(30.0), 18.0);
        if egui::color_picker::color_edit_button_rgb(ui, &mut unit).changed() {
            c = unit.map(|x| x * top);
        }
        if strength {
            ui.spacing_mut().interact_size = vec2(40.0, 20.0);
            ui.add(DragValue::new(&mut a).range(0.0..=1.0).speed(0.005).max_decimals(3))
                .on_hover_text("How strongly it applies");
        }
        if !same {
            ui.weak("—");
        }
    });
    let new = |i: usize| tidy((c[i] as f64 * 1e4).round() / 1e4);
    let mut out = vec![new(0), new(1), new(2)];
    if strength {
        out.push(tidy(a as f64));
    }
    ((c, a) != old).then_some(Change::All(Value::Array(out)))
}
pub fn choice(ui: &mut Ui, all: &[&str], now: &str, same: bool) -> Option<Change> {
    let mut out = None;
    let word = |c: &str| if c.is_empty() { "none".to_string() } else { c.to_string() };
    let w = ui.available_width();
    egui::ComboBox::from_id_salt("choice")
        .width(w - 8.0)
        .selected_text(if same { word(now) } else { "—".into() })
        .icon(theme::widgets::caret)
        .show_ui(ui, |ui| {
            for c in all {
                if ui.selectable_label(*c == now, word(c)).clicked() {
                    out = Some(Change::All(json!(c)));
                }
            }
        });
    out
}
/// Worte mit Leerzeichen dazwischen, z. B. Tags
fn words(ui: &mut Ui, v: &Value, same: bool) -> Option<Change> {
    let now: Vec<&str> = v.as_array().into_iter().flatten().filter_map(|t| t.as_str()).collect();
    let t = text::line(ui, &now.join(" "), same)?;
    Some(Change::All(t.split([' ', ',']).filter(|w| !w.is_empty()).collect::<Vec<_>>().into()))
}
/// Acht Knöpfe mit den Nummern 1 bis 8. Keiner gedrückt: alle
fn channels(ui: &mut Ui, v: &Value, same: bool) -> Option<Change> {
    let mut on: Vec<u64> = v.as_array().into_iter().flatten().filter_map(|n| n.as_u64()).collect();
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let w = (ui.available_width() / 8.0 - 2.0).max(12.0);
        for n in 1..=8 {
            let is = on.contains(&n) && same;
            let t = RichText::new(n.to_string()).size(11.0).color(if is { theme::BRIGHT } else { theme::WEAK });
            let b = Button::new(t).fill(if is { theme::ACCENT_DIM } else { theme::WELL }).min_size(vec2(w, 18.0));
            if ui.add(b).clicked() {
                if is {
                    on.retain(|k| *k != n)
                } else {
                    on.push(n)
                }
                on.sort();
                out = Some(Change::All(json!(on)));
            }
        }
    });
    out
}
/// Was jemand tippt, als Wert: `4`, `true`, `[1, 2]`, alles andere ist ein Text
pub fn typed(t: &str) -> Value {
    serde_json::from_str(t.trim()).unwrap_or_else(|_| json!(t))
}
/// Alles andere so, wie es im Text steht. `free`: Was sich nicht lesen lässt, ist ein Text
fn raw(ui: &mut Ui, v: &Value, same: bool, free: bool) -> Option<Change> {
    let now = if v.is_null() { String::new() } else { v.to_string() };
    let t = text::line(ui, &now, same)?;
    // Eine Liste darf man ohne Klammern schreiben: `wolf boss`
    if let (true, Value::Array(_), Value::String(t)) = (free, v, typed(&t)) {
        return Some(Change::All(t.split([' ', ',']).filter(|w| !w.is_empty()).collect::<Vec<_>>().into()));
    }
    if free { Some(Change::All(typed(&t))) } else { serde_json::from_str(&t).ok().map(Change::All) }
}
