use super::told::{meanwhile, short, swatch, words};
use crate::{
    action::Action,
    editor::{Cx, Editor},
    named::Named,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{
    Align, Align2, Button, Checkbox, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, RichText, Role, ScrollArea,
    Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use skald_edit::{PlayChange, PlayWhat, Value};

const HIGH: f32 = 28.0;
const NARROW: f32 = 460.0;
const INTO: f32 = 106.0;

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
        let high = high(ui.available_width());
        ScrollArea::vertical().auto_shrink(false).show_rows(ui, high, list.len(), |ui, range| {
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
        let text = match ticked {
            Some(_) => "What is ticked is visible in the scene. Go on working and it stays.",
            None => "The game runs. After stopping you choose here what stays.",
        };
        let text = RichText::new(text).color(theme::text());
        let narrow = ui.available_width() < NARROW;
        if narrow {
            ui.label(text.clone());
        }
        if narrow && ticked.is_none() {
            return;
        }
        ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
            if let Some(ticked) = ticked {
                let count = ticked.iter().filter(|on| **on).count();
                if ui.add(Button::new("Discard all").min_size(vec2(84.0, 26.0))).clicked() {
                    cx.ed.discard_changes();
                }
                let keep = RichText::new(format!("Keep {count}")).color(theme::on_accent());
                let keep = Button::new(keep).fill(theme::accent()).min_size(vec2(66.0, 26.0));
                if ui.add_enabled(count > 0, keep).clicked() {
                    cx.ed.keep_changes();
                }
            }
            if !narrow {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(text).truncate());
                });
            }
        });
    });
    let line = ui.max_rect().x_range();
    ui.painter().hline(line, ui.cursor().top(), Stroke::new(1.0, theme::line()));
}
fn lost(ui: &mut Ui, cx: &mut Cx) {
    let frame = Frame::new().fill(theme::warn().gamma_multiply(0.10)).inner_margin(Margin::symmetric(10, 6));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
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
fn high(wide: f32) -> f32 {
    if wide < NARROW { HIGH * 1.6 } else { HIGH }
}
fn scope(all: bool, copies: usize) -> String {
    match (all, copies) {
        (false, _) => "Only this copy".into(),
        (true, 1) => "The prefab".into(),
        (true, n) => format!("All {n} copies"),
    }
}
fn row(ui: &mut Ui, nr: usize, l: &PlayChange, on: Option<&mut bool>, to: Option<String>) -> [bool; 2] {
    let wide = ui.available_width();
    let tall = wide < NARROW;
    let (r, resp) = ui.allocate_exact_size(vec2(wide, high(wide)), Sense::click());
    let (upper, lower) = if tall { r.split_top_bottom_at_fraction(0.5) } else { (r, r) };
    let fill = match (resp.hovered(), nr % 2) {
        (true, _) => theme::hover(),
        (_, 1) => theme::stripe(),
        _ => Color32::TRANSPARENT,
    };
    theme::back(ui.painter(), r, fill);
    let (key, says) = words(l);
    let title = [l.name.as_str(), says.as_deref().unwrap_or(key.as_str())].join(" ");
    resp.named(Role::Row, &title);
    let stays = on.as_ref().is_none_or(|on| **on);
    if let Some(on) = on {
        let at = Rect::from_center_size(r.left_center() + vec2(20.0, 0.0), vec2(20.0, 20.0));
        ui.place(at, Checkbox::without_text(on)).named(Role::CheckBox, &format!("Keep {title}"));
    }
    let columns = if tall { [0.0, wide * 0.45, 0.0] } else { [0.0, wide * 0.18, wide * 0.32] };
    let columns = columns.map(|x| r.left() + 38.0 + x);
    let last = r.right() - 10.0;
    let end = last - if to.is_some() { INTO + 8.0 } else { 0.0 };
    let ends = [columns[1], if tall { last } else { columns[2] }, end];
    let ink = if stays { theme::bright() } else { theme::faint() };
    let cell = |k: usize, text: &str, color: Color32| {
        let text = widgets::cut(ui, text, 12.5, color, ends[k] - columns[k] - 8.0);
        let line = if k == 2 { lower } else { upper };
        let at = pos2(columns[k], line.center().y - text.size().y / 2.0);
        ui.painter().galley(at, text, color);
    };
    cell(0, &l.name, ink);
    cell(1, &key, if stays { theme::weak() } else { theme::faint() });
    let mut at = pos2(columns[2], lower.center().y);
    let half = (end - at.x) / 2.0 - 16.0;
    match says {
        Some(says) => cell(2, &says, if stays { theme::text() } else { theme::faint() }),
        None => {
            at.x = value(ui, at, &key, &l.old, theme::faint(), half) + 6.0;
            let arrow = FontId::proportional(12.0);
            let arrow = ui.painter().text(at, Align2::LEFT_CENTER, icons::ARROW_RIGHT, arrow, theme::weak());
            at.x = value(ui, pos2(arrow.right() + 6.0, at.y), &key, &l.new, ink, half);
        }
    }
    let mut turned = false;
    if let Some(to) = to {
        let place = Rect::from_x_y_ranges(last - INTO..=last, lower.y_range()).shrink2(vec2(0.0, 2.0));
        let button = ui.place(place, Button::new(RichText::new(&to).size(11.5)));
        button.named(Role::Button, &format!("Where {title} goes")).holds(&to);
        let tip = "Whether the change stays in this copy or goes into the prefab, so that every copy follows";
        turned = button.on_hover_text(tip).clicked();
    }
    if let Some(other) = &l.meanwhile {
        let text = meanwhile(l, other);
        let text = widgets::cut(ui, &text, 12.0, theme::warn(), end - at.x - 20.0);
        let to = pos2(end - text.size().x, lower.center().y - text.size().y / 2.0);
        ui.painter().galley(to, text, theme::warn());
    }
    let values = matches!(l.what, PlayWhat::Key(_)).then(|| format!("{} → {}", short(&l.old), short(&l.new)));
    let other = l.meanwhile.as_ref().map(|other| meanwhile(l, other));
    let tip: Vec<String> = [Some(l.file.clone()), values, other].into_iter().flatten().collect();
    [resp.on_hover_text(tip.join("\n")).clicked(), turned]
}
fn value(ui: &Ui, at: Pos2, key: &str, v: &Value, ink: Color32, room: f32) -> f32 {
    let g = ui.painter();
    if let Some(color) = swatch(key, v) {
        let r = Rect::from_min_size(at - vec2(0.0, 6.5), vec2(26.0, 13.0));
        g.rect(r, 2.0, color, Stroke::new(1.0, theme::edge()), StrokeKind::Inside);
        return r.right();
    }
    let text = widgets::cut(ui, &short(v), 12.5, ink, room);
    let size = text.size();
    g.galley(at - vec2(0.0, size.y / 2.0), text, ink);
    at.x + size.x
}
