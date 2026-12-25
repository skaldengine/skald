//! Rechts neben dem Graphen: ein Zustand mit seiner Bewegung und seinen Wegen hinaus, oder die ganze Datei.
use super::{
    blend, motion,
    read::{ANY, KNOWN, Machine, State, at, body, wrong},
};
use crate::{
    editor::Cx,
    inspector::{
        form,
        hints::Hint::{self, *},
        schema::{Row, row},
        text,
        value::tidy,
    },
    theme::{self, icons, widgets},
};
use egui::{Align, ComboBox, DragValue, Layout, RichText, Ui};
use serde_json::{Value, json};
use skald_edit::ThingId;

const KINDS: [(&str, &str, &str); 4] = [
    ("match", "Motion matching", "Finds the best moment in many recordings, ten times a second"),
    ("blend", "Blend space", "Mixes recordings that stand at points along one or two numbers"),
    ("motion", "One recording", "Plays it, then done is true"),
    ("rest", "Resting pose", "No recording: the pose of e:base and the built-in gait"),
];

/// `now`: Zahlen der laufenden Figur für den Mischraum
pub fn one(ui: &mut Ui, cx: &mut Cx, file: &str, m: &Machine, s: &State, now: Option<[f32; 2]>) {
    kind(ui, cx, m, s);
    ui.add_space(4.0);
    match body(&s.v).0 {
        "blend" => blend::ui(ui, cx, s, now),
        "motion" => {
            let w = ui.available_width();
            if let Some(n) = motion::one(ui, cx, s.v["motion"].as_str().unwrap_or_default(), false, w) {
                cx.ed.edit("Choose a recording", |p| p.set(s.thing, &s.at("motion"), json!(n)));
            }
        }
        "match" => {
            let name = s.v["match"].as_str().unwrap_or_default();
            if let Some(g) = m.matches.iter().find(|g| g.name == name) {
                group(ui, cx, g);
            } else {
                ui.label(RichText::new(format!("There is no [match.{name}] in this file")).color(theme::BAD));
            }
        }
        _ => {}
    }
    ui.add_space(6.0);
    let more: Vec<Row> = vec![
        (
            "upper",
            "Clip on the upper body",
            "",
            Hint::Auto,
            json!(""),
            "A clip of the character, for example a way to hold the sword",
        ),
        ("upper_weight", "How strongly", "", Range(0.0, 1.0, ""), json!(1), "Below 1 the arm still swings a little"),
        (
            "hips",
            "Hips turn towards the way",
            "",
            Range(0.0, 120.0, "°"),
            json!(0),
            "The upper body keeps looking ahead",
        ),
    ];
    let at = s.at("");
    more.into_iter().for_each(|r| form::row(ui, cx, &[s.thing.into()], &row(&at, r)));
    ui.add_space(8.0);
    ways(ui, cx, m, s.thing, &s.at("to"), s.ways(), &s.name);
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if s.name != m.start && ui.button(format!("{}  Begin here", icons::FLAG)).clicked() {
            let root = cx.ed.docs.p.root(file);
            cx.ed.edit("Choose the first state", |p| root.map_or(Ok(()), |r| p.set(r, "start", json!(s.name))));
        }
        // Es ginge an ihm vorbei: Alle Wege dorthin verschwinden mit
        let last = m.states.len() < 2 || s.name == m.start;
        let b = ui.add_enabled(!last, egui::Button::new(format!("{}  Delete", icons::TRASH)));
        if b.on_disabled_hover_text("The first state has to stay").clicked() {
            cx.ed.edit(&format!("Delete state {}", s.name), |p| super::change::remove(p, file, m, &s.name));
        }
    });
}
/// Woher die Haltung kommt. Ein Wechsel nimmt den alten Schlüssel heraus
fn kind(ui: &mut Ui, cx: &mut Cx, m: &Machine, s: &State) {
    let now = body(&s.v).0;
    let shown = KINDS.iter().find(|k| k.0 == now).map_or("Choose a movement", |k| k.1);
    let w = ui.available_width() - 8.0;
    let c = ComboBox::from_id_salt("kind").width(w).selected_text(shown).icon(widgets::caret);
    let new = c.show_ui(ui, |ui| {
        KINDS.iter().find(|k| ui.selectable_label(k.0 == now, k.1).on_hover_text(k.2).clicked()).map(|k| k.0)
    });
    crate::named::Named::named(&new.response, egui::Role::ComboBox, "Movement of the state");
    let Some(k) = new.inner.flatten().filter(|k| *k != now) else { return };
    let any = motion::names(ui, cx).first().cloned().unwrap_or_default();
    let v = match k {
        "match" => json!(m.matches.first().map_or("free", |g| g.name.as_str())),
        "blend" => json!({ "axes": ["side", "ahead"], "motions": [{ "motion": any, "at": [0, 0] }] }),
        "motion" => json!(any),
        _ => json!(true),
    };
    cx.ed.edit("Change the movement of a state", |p| {
        if !now.is_empty() {
            p.unset(s.thing, &s.at(now))?;
        }
        p.set(s.thing, &s.at(k), v)
    });
}
/// Aufnahmen, unter denen gesucht wird
fn group(ui: &mut Ui, cx: &mut Cx, g: &State) {
    ui.label(RichText::new(format!("Recordings of {}", g.name)).size(12.0).color(theme::WEAK));
    let all = g.v["motions"].as_array().cloned().unwrap_or_default();
    for (i, n) in all.iter().enumerate() {
        ui.horizontal(|ui| {
            let w = ui.available_width() - 30.0;
            let path = g.at(&format!("motions.{i}"));
            let new = ui.push_id(i, |ui| motion::one(ui, cx, n.as_str().unwrap_or_default(), true, w)).inner;
            if let Some(n) = new {
                cx.ed.edit("Choose recordings", |p| p.set(g.thing, &path, json!(n)));
            }
            if all.len() > 1 && widgets::mini(ui, icons::X, "Remove").clicked() {
                cx.ed.edit("Remove recordings", |p| p.unset(g.thing, &path));
            }
        });
    }
    if let Some(n) = ui.push_id("more", |ui| motion::one(ui, cx, "", true, ui.available_width())).inner {
        cx.ed.edit("Add recordings", |p| p.insert_item(g.thing, &g.at("motions"), all.len(), json!(n)));
    }
    let more: Vec<Row> = vec![
        ("mirror", "Left and right swapped as well", "", Hint::Auto, json!(false), "Doubles the choice for nothing"),
        (
            "body",
            "Weight of the pose",
            "",
            Range(0.0, 4.0, "×"),
            json!(1),
            "More: smoother. Less: follows the stick sooner",
        ),
        ("path", "Weight of the path", "", Range(0.0, 4.0, "×"), json!(1), "More: follows the stick sooner"),
        ("every", "Searches every", "", Range(0.03, 0.5, " s"), json!(0.1), "A new direction does not wait for it"),
        ("fade", "Transitions take", "", Range(0.0, 1.0, " s"), json!(0.3), ""),
        (
            "rate",
            "Slower and faster up to",
            "",
            Step(0.01, "×"),
            json!([0.85, 1.2]),
            "To match the speed of the character",
        ),
    ];
    let at = g.at("");
    more.into_iter().for_each(|r| form::row(ui, cx, &[g.thing.into()], &row(&at, r)));
}
/// Wege hinaus. Der erste, dessen Bedingung stimmt, gilt
pub fn ways(ui: &mut Ui, cx: &mut Cx, m: &Machine, id: ThingId, at: &str, all: &[Value], from: &str) {
    ui.horizontal(|ui| {
        ui.label(theme::strong("Changes to"));
        let tip = "The first line that is true is taken. Numbers: ".to_string()
            + &KNOWN.iter().map(|k| k.0).chain(m.params.iter().map(|p| p.0.as_str())).collect::<Vec<_>>().join(", ");
        ui.label(RichText::new(icons::INFO).size(13.0).color(theme::FAINT)).on_hover_text(tip);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::mini(ui, icons::PLUS, "Another way out").clicked() {
                let to = m.states.iter().find(|s| s.name != from).map_or(from, |s| &s.name);
                let v = json!({ "state": to, "when": "done" });
                cx.ed.edit("Add a way out", |p| p.insert_item(id, at, all.len(), v));
            }
        });
    });
    for (i, w) in all.iter().enumerate() {
        ui.push_id(("way", i), |ui| way(ui, cx, m, id, &format!("{at}.{i}"), (at, i), w));
    }
}
fn way(ui: &mut Ui, cx: &mut Cx, m: &Machine, id: ThingId, at: &str, (list, i): (&str, usize), w: &Value) {
    let (to, when) = (w["state"].as_str().unwrap_or_default(), w["when"].as_str().unwrap_or_default());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let c = ComboBox::from_id_salt("to").width(110.0).selected_text(to).icon(widgets::caret);
        let c = c.show_ui(ui, |ui| m.states.iter().find(|s| ui.selectable_label(s.name == to, &s.name).clicked()));
        crate::named::Named::named(&c.response, egui::Role::ComboBox, "Next state");
        if let Some(s) = c.inner.flatten() {
            cx.ed.edit("Change a way out", |p| p.set(id, &format!("{at}.state"), json!(s.name)));
        }
        let old = w["fade"].as_f64().unwrap_or(0.3);
        let mut fade = old;
        let d = DragValue::new(&mut fade).range(0.0..=5.0).speed(0.005).suffix(" s").max_decimals(2);
        if ui.add(d.clamp_existing_to_range(false)).on_hover_text("The change takes this long").changed() && fade != old
        {
            cx.ed.step(ui.ctx(), "Change a way out", |p| p.set(id, &format!("{at}.fade"), tidy(fade)));
        }
        if widgets::mini(ui, icons::TRASH, "Remove").clicked() {
            cx.ed.edit("Remove a way out", |p| p.unset(id, at));
        }
        if i > 0 && widgets::mini(ui, icons::ARROW_UP, "Asked earlier").clicked() {
            cx.ed.edit("Reorder the ways out", |p| p.move_item(id, list, i, i - 1));
        }
    });
    if let Some(t) = text::line(ui, when, true) {
        cx.ed.step(ui.ctx(), "Change a condition", |p| p.set(id, &format!("{at}.when"), json!(t)));
    }
    if let Some(e) = wrong(when, &m.params) {
        ui.label(RichText::new(e).size(11.0).color(theme::BAD));
    }
    ui.add_space(4.0);
}
/// Nichts gewählt: eigene Zahlen, und die Wege aus jedem Zustand
pub fn whole(ui: &mut Ui, cx: &mut Cx, file: &str, m: &Machine, pick: Option<&str>) {
    if let Some(root) = cx.ed.docs.p.root(file).filter(|_| pick == Some(ANY)) {
        ui.label(RichText::new("Asked first, whatever the character does").size(11.5).color(theme::FAINT));
        ways(ui, cx, m, root, "to", &m.any, "");
        ui.add_space(10.0);
    }
    ui.label(theme::strong("Own numbers"));
    let t = "Scripts set them with e:param(name, value), conditions and blend spaces read them";
    ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
    let table = cx.ed.docs.p.table(file, "param");
    for (k, v) in &m.params {
        ui.horizontal(|ui| {
            ui.label(RichText::new(k).size(12.5));
            let mut x = *v;
            let d = ui.add(DragValue::new(&mut x).speed(0.01)).on_hover_text("At the beginning");
            let Some(id) = table else { return };
            if d.changed() && x != *v {
                cx.ed.step(ui.ctx(), "Change a number", |p| p.set(id, &at(k, ""), tidy(x)));
            }
            let used = m.states.iter().flat_map(|s| s.ways()).chain(&m.any);
            let used = used.filter(|w| w["when"].as_str().is_some_and(|t| t.contains(k.as_str()))).count();
            if used == 0 && widgets::mini(ui, icons::TRASH, "Remove, nothing asks for it").clicked() {
                cx.ed.edit("Remove a number", |p| p.unset(id, &at(k, "")));
            }
        });
    }
}
