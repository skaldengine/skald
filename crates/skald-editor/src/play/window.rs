use crate::{
    action::Action,
    editor::{Cx, Editor},
    named::Named,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{
    Align, Align2, Button, Checkbox, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, Rgba, RichText, Role,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use skald_edit::{PlayChange, PlayWhat, Value};

const HIGH: f32 = 28.0;

pub const PANEL: PanelInfo = PanelInfo {
    id: "changes",
    title: "Play changes",
    icon: icons::LIST_CHECKS,
    help: "What you changed while the game ran: what is ticked stays",
    home: Home::Bottom,
    actions: &[
        Action::new("play.keep", "Keep the ticked changes from playing", "", |cx| cx.ed.keep_changes())
            .icon(icons::CHECKS)
            .when(|cx| cx.ed.ticked().is_some_and(|t| t.contains(&true))),
        Action::new("play.discard", "Discard all changes from playing", "", |cx| cx.ed.discard_changes())
            .icon(icons::X)
            .when(|cx| cx.ed.ticked().is_some()),
        Action::new("play.tick_none", "Tick no change from playing by itself", "", |cx| {
            cx.ed.prefs.play_tick_none ^= true;
        })
        .toggle(|cx| cx.ed.prefs.play_tick_none),
        Action::new("play.keep_always", "Always keep changes from playing without asking", "", |cx| {
            cx.ed.prefs.play_keep ^= true;
        })
        .toggle(|cx| cx.ed.prefs.play_keep),
    ],
    make: || Box::new(Window),
};

pub fn badge(ed: &mut Editor, panel: &str) -> String {
    if panel != PANEL.id {
        return String::new();
    }
    ed.watch_changes();
    let open = ed.play.on() || ed.ticked().is_some();
    match ed.play.changes.list(ed.play.on()).len() {
        count if open && count > 0 => format!("  {count}"),
        _ => String::new(),
    }
}

struct Window;
impl Panel for Window {
    fn margin(&self) -> i8 {
        0
    }
    fn bar(&self, ui: &mut Ui, cx: &mut Cx) {
        let menu = ui.menu_button(RichText::new(icons::CARET_DOWN).size(12.5), |ui| {
            ui.set_min_width(270.0);
            ui.checkbox(&mut cx.ed.prefs.play_tick_none, "Tick nothing by itself");
            ui.checkbox(&mut cx.ed.prefs.play_keep, "Always keep without asking");
        });
        menu.response.named(Role::Button, "What stays after stopping");
        menu.response.on_hover_text("What happens to these changes after stopping");
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        cx.ed.watch_changes();
        if cx.ed.is_behind() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(160));
        }
        if cx.ed.play.changes.lost {
            lost(ui, cx);
        }
        let plays = cx.ed.play.on();
        let ticked = cx.ed.ticked();
        let list = cx.ed.play.changes.list(plays).to_vec();
        if list.is_empty() || !plays && ticked.is_none() {
            if cx.ed.is_closed() && ui.button("Show the last changes again").clicked() {
                cx.ed.play.changes.reopen();
            }
            let (title, more) = if plays {
                ("Nothing changed yet", "What you change while the game runs is listed here")
            } else {
                ("Nothing to decide", "What you change while the game runs waits here after stopping")
            };
            return widgets::empty(ui, icons::LIST_CHECKS, title, more);
        }
        head(ui, cx, ticked.as_deref());
        let (mut new, mut spread) = (ticked.clone(), None);
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical().auto_shrink(false).show_rows(ui, HIGH, list.len(), |ui, range| {
            for nr in range {
                let on = new.as_mut().map(|t| &mut t[nr]);
                let to = on.as_ref().and_then(|_| cx.ed.docs.p.spread(&list[nr]));
                let to = to.map(|s| scope(cx.ed.play.changes.is_spread(nr), s.copies));
                let [clicked, turned] = row(ui, nr, &list[nr], on, to);
                spread = spread.or(turned.then_some(nr));
                if clicked && cx.ed.docs.list().iter().any(|i| i.id == list[nr].thing) {
                    cx.ed.select.only(list[nr].thing);
                }
            }
        });
        if let Some(nr) = spread {
            cx.ed.spread(nr);
        } else if let Some(new) = new.filter(|new| Some(new) != ticked.as_ref()) {
            cx.ed.tick(new);
        }
    }
}
fn head(ui: &mut Ui, cx: &mut Cx, ticked: Option<&[bool]>) {
    let frame = Frame::new().inner_margin(Margin::symmetric(10, 5));
    frame.show(ui, |ui| {
        let size = vec2(ui.available_width(), 28.0);
        ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
            if let Some(ticked) = ticked {
                let count = ticked.iter().filter(|on| **on).count();
                if ui.add(Button::new("Discard all").min_size(vec2(84.0, 26.0))).clicked() {
                    cx.ed.discard_changes();
                }
                let keep = RichText::new(format!("Keep {count}")).color(theme::ON_ACCENT);
                let keep = Button::new(keep).fill(theme::ACCENT).min_size(vec2(66.0, 26.0));
                if ui.add_enabled(count > 0, keep).clicked() {
                    cx.ed.keep_changes();
                }
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let text = match ticked {
                    Some(_) => "What is ticked is visible in the scene. Go on working and it stays.",
                    None => "The game runs. After stopping you choose here what stays.",
                };
                ui.add(egui::Label::new(RichText::new(text).color(theme::TEXT)).truncate());
            });
        });
    });
    let line = ui.max_rect().x_range();
    ui.painter().hline(line, ui.cursor().top(), Stroke::new(1.0, theme::LINE));
}
fn lost(ui: &mut Ui, cx: &mut Cx) {
    let frame = Frame::new().fill(theme::WARN.gamma_multiply(0.10)).inner_margin(Margin::symmetric(10, 6));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label("The editor ended while the game was running.");
            if ui.add_enabled(!cx.ed.play.on(), Button::new("Bring the changes back")).clicked() {
                cx.ed.bring_changes();
            }
            if ui.button("Forget them").clicked() {
                cx.ed.forget_changes_of_before();
            }
        });
    });
}
fn scope(all: bool, copies: usize) -> String {
    match (all, copies) {
        (false, _) => "Only this copy".into(),
        (true, 1) => "The prefab".into(),
        (true, n) => format!("All {n} copies"),
    }
}
fn row(ui: &mut Ui, nr: usize, l: &PlayChange, on: Option<&mut bool>, to: Option<String>) -> [bool; 2] {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH), Sense::click());
    let fill = match (resp.hovered(), nr % 2) {
        (true, _) => theme::HOVER,
        (_, 1) => theme::STRIPE,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(r, 0.0, fill);
    let (key, says) = words(l);
    let title = [l.name.as_str(), says.as_deref().unwrap_or(key.as_str())].join(" ");
    resp.named(Role::Row, &title);
    let stays = on.as_ref().is_none_or(|on| **on);
    if let Some(on) = on {
        let at = Rect::from_center_size(r.left_center() + vec2(20.0, 0.0), vec2(20.0, 20.0));
        ui.place(at, Checkbox::without_text(on)).named(Role::CheckBox, &format!("Keep {title}"));
    }
    let wide = r.width();
    let columns = [38.0, 38.0 + wide * 0.18, 38.0 + wide * 0.32].map(|x| r.left() + x);
    let mut end = r.right() - 10.0;
    let ink = if stays { theme::BRIGHT } else { theme::FAINT };
    let cell = |k: usize, text: &str, color: Color32| {
        let to = columns.get(k + 1).copied().unwrap_or(end);
        let text = widgets::cut(ui, text, 12.5, color, to - columns[k] - 8.0);
        let at = pos2(columns[k], r.center().y - text.size().y / 2.0);
        ui.painter().galley(at, text, color);
    };
    cell(0, &l.name, ink);
    cell(1, &key, if stays { theme::WEAK } else { theme::FAINT });
    let mut at = pos2(columns[2], r.center().y);
    match says {
        Some(says) => cell(2, &says, if stays { theme::TEXT } else { theme::FAINT }),
        None => {
            at.x = value(ui, at, &key, &l.old, theme::FAINT) + 6.0;
            let arrow = FontId::proportional(12.0);
            let arrow = ui.painter().text(at, Align2::LEFT_CENTER, icons::ARROW_RIGHT, arrow, theme::WEAK);
            at.x = value(ui, pos2(arrow.right() + 6.0, at.y), &key, &l.new, ink);
        }
    }
    let mut turned = false;
    if let Some(to) = to {
        let place = Rect::from_min_max(pos2(end - 106.0, r.top() + 3.0), pos2(end, r.bottom() - 3.0));
        let button = ui.place(place, Button::new(RichText::new(&to).size(11.5)));
        button.named(Role::Button, &format!("Where {title} goes")).holds(&to);
        let tip = "Whether the change stays in this copy or goes into the prefab, so that every copy follows";
        turned = button.on_hover_text(tip).clicked();
        end = place.left() - 8.0;
    }
    if let Some(other) = &l.meanwhile {
        let text = meanwhile(l, other);
        let text = widgets::cut(ui, &text, 12.0, theme::WARN, end - at.x - 20.0);
        let to = pos2(end - text.size().x, r.center().y - text.size().y / 2.0);
        ui.painter().galley(to, text, theme::WARN);
    }
    [resp.on_hover_text(l.file.as_str()).clicked(), turned]
}
fn words(l: &PlayChange) -> (String, Option<String>) {
    let says = |t: &str| (String::new(), Some(t.to_string()));
    match &l.what {
        PlayWhat::Key(key) => (key.clone(), None),
        PlayWhat::Rows => ("rows".into(), None),
        PlayWhat::Text => ("text".into(), Some("changed".into())),
        PlayWhat::Added => says("new"),
        PlayWhat::Removed => says("deleted"),
        PlayWhat::Moved(to) => says(&format!("moved to {to}")),
        PlayWhat::Order => says("order of the objects"),
        PlayWhat::NewFile => says("new file"),
        PlayWhat::NoFile => says("file deleted"),
    }
}
fn meanwhile(l: &PlayChange, other: &Value) -> String {
    match (&l.what, other) {
        (PlayWhat::Key(_), Value::Null) => "someone else took it away in the meantime".into(),
        (PlayWhat::Key(_), v) => format!("someone else set {} in the meantime", short(v)),
        _ => "someone else changed it in the meantime".into(),
    }
}
fn value(ui: &Ui, at: Pos2, key: &str, v: &Value, ink: Color32) -> f32 {
    let g = ui.painter();
    if let Some(color) = swatch(key, v) {
        let r = Rect::from_min_size(at - vec2(0.0, 6.5), vec2(26.0, 13.0));
        g.rect(r, 2.0, color, Stroke::new(1.0, theme::EDGE), StrokeKind::Inside);
        return r.right();
    }
    g.text(at, Align2::LEFT_CENTER, short(v), FontId::proportional(12.5), ink).right()
}
fn swatch(key: &str, v: &Value) -> Option<Color32> {
    let last = key.rsplit('.').next()?;
    let part = |i: usize| v.get(i)?.as_f64().map(|v| v as f32);
    let is_color = ["color", "tint"].iter().any(|k| last.contains(k)) && matches!(v.as_array()?.len(), 3 | 4);
    let c = is_color.then_some([part(0)?, part(1)?, part(2)?])?;
    let top = c.into_iter().fold(1.0, f32::max);
    Some(Rgba::from_rgb(c[0] / top, c[1] / top, c[2] / top).into())
}
fn short(v: &Value) -> String {
    let text = match v {
        Value::Null => return "–".into(),
        Value::String(t) => t.lines().next().unwrap_or_default().to_string(),
        v => v.to_string(),
    };
    if text.chars().count() > 40 { text.chars().take(38).chain(" …".chars()).collect() } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn colors_are_shown_as_colors() {
        assert_eq!(swatch("light.color", &json!([1, 0, 0])), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(swatch("light.color", &json!([4, 0, 0])), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(swatch("pos", &json!([1, 0, 0])), None);
        assert_eq!(swatch("light.color", &json!("red")), None);
    }
    #[test]
    fn long_values_fit_into_their_column() {
        assert_eq!((short(&Value::Null), short(&json!([1, 2.5]))), ("–".into(), "[1,2.5]".into()));
        assert!(short(&json!("ä".repeat(90))).chars().count() <= 40);
    }
}
