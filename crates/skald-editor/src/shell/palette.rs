//! Suche nach allem mit Strg+P: Befehle, Bereiche, Szenen. Enter führt aus.
use crate::{
    action,
    editor::{Ask, Cx},
    fuzzy,
    panel::PANELS,
    theme::{self, icons},
};
use egui::{Align2, Context, Frame, Id, Key, Margin, ScrollArea, Sense, Stroke, TextEdit, Ui, vec2};

enum Act {
    Run(&'static str),
    Show(&'static str),
    Scene(String),
}
struct Hit {
    icon: &'static str,
    title: String,
    /// Woher es kommt
    kind: &'static str,
    keys: String,
    act: Act,
}

pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut query) = cx.ed.palette.take() else { return };
    let id = Id::unique("palette");
    let mut open = !ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
    let area = egui::Area::new(id).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, vec2(0.0, 90.0));
    let r = area.show(ctx, |ui| {
        let f = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, theme::EDGE));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(8)).show(ui, |ui| {
            ui.set_width(600.0);
            let hits = find(cx, &query);
            let before = query.clone();
            let at = pick(ui, id, hits.len());
            let edit = TextEdit::singleline(&mut query)
                .hint_text("Commands, panels, scenes …")
                .font(egui::FontId::proportional(16.0))
                .frame(Frame::NONE)
                .margin(Margin::symmetric(4, 6))
                .desired_width(f32::INFINITY);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(icons::MAGNIFYING_GLASS).size(17.0).color(theme::FAINT));
                ui.add(edit).request_focus();
            });
            if query != before {
                ui.data_mut(|d| d.insert_temp(id, 0usize));
            }
            ui.separator();
            let enter = ui.input(|i| i.key_pressed(Key::Enter));
            if let Some(h) = list(ui, &hits, at, enter) {
                run(cx, &h.act);
                open = false;
            }
        });
    });
    let outside = ctx.input(|i| i.pointer.any_pressed())
        && ctx.pointer_interact_pos().is_some_and(|p| !r.response.rect.contains(p));
    if open && !outside {
        cx.ed.palette = Some(query);
    } else {
        ctx.data_mut(|d| d.remove::<usize>(id));
    }
}
/// Zeile, auf der die Pfeiltasten stehen
fn pick(ui: &Ui, id: Id, n: usize) -> usize {
    let mut at: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
    let none = egui::Modifiers::NONE;
    ui.input_mut(|i| {
        at += i.count_and_consume_key(none, Key::ArrowDown);
        at = at.saturating_sub(i.count_and_consume_key(none, Key::ArrowUp));
    });
    at = at.min(n.saturating_sub(1));
    ui.data_mut(|d| d.insert_temp(id, at));
    at
}
fn list<'a>(ui: &mut Ui, hits: &'a [Hit], at: usize, enter: bool) -> Option<&'a Hit> {
    let mut out = hits.get(at).filter(|_| enter);
    if hits.is_empty() {
        ui.add_space(8.0);
        ui.vertical_centered(|ui| ui.weak("Nothing found"));
        ui.add_space(8.0);
    }
    ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, h) in hits.iter().enumerate() {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
            if i == at || resp.hovered() {
                ui.painter().rect_filled(r, 5.0, if i == at { theme::SELECT } else { theme::HOVER });
            }
            if i == at {
                resp.scroll_to_me(None);
            }
            let p = ui.painter();
            let font = egui::FontId::proportional(13.0);
            p.text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, h.icon, font.clone(), theme::WEAK);
            p.text(r.left_center() + vec2(38.0, 0.0), Align2::LEFT_CENTER, &h.title, font.clone(), theme::BRIGHT);
            let tail = if h.keys.is_empty() { h.kind } else { &h.keys };
            let small = egui::FontId::proportional(11.0);
            p.text(r.right_center() - vec2(12.0, 0.0), Align2::RIGHT_CENTER, tail, small, theme::FAINT);
            if resp.clicked() {
                out = Some(h);
            }
        }
    });
    out
}
fn find(cx: &Cx, q: &str) -> Vec<Hit> {
    let mut all: Vec<(i32, Hit)> = vec![];
    let mut add = |bonus: i32, h: Hit| {
        if let Some(s) = fuzzy::score(q, &h.title) {
            all.push((s + bonus, h));
        }
    };
    for a in action::all().iter().filter(|a| (a.on)(cx)) {
        let icon = if a.icon.is_empty() { icons::COMMAND } else { a.icon };
        let kind = if a.menu.is_empty() { "Command" } else { a.menu };
        add(10, Hit { icon, title: a.title.into(), kind, keys: cx.ed.keys.text(a), act: Act::Run(a.id) });
    }
    for p in PANELS {
        add(5, Hit { icon: p.icon, title: p.title.into(), kind: "Panel", keys: String::new(), act: Act::Show(p.id) });
    }
    for s in cx.live.as_ref().map(|l| l.a.list("scenes", "toml")).unwrap_or_default() {
        let act = Act::Scene(s.clone());
        add(0, Hit { icon: icons::FILM_SLATE, title: s, kind: "Scene", keys: String::new(), act });
    }
    all.sort_by_key(|(s, _)| -s);
    all.truncate(60);
    all.into_iter().map(|(_, h)| h).collect()
}
fn run(cx: &mut Cx, a: &Act) {
    match a {
        Act::Run(id) => cx.ed.run(id),
        Act::Show(id) => cx.ed.show.push((*id).into()),
        Act::Scene(s) => cx.ed.ask(Ask::Scene(s.clone())),
    }
}
