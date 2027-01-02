use super::{card::short, errand, head, look, proposals::Proposal, ways::small};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons},
    toast::Tone,
};
use egui::{Color32, Context, Frame, Margin, RichText, Role, Stroke, Ui};
use skald_edit::{Value, actions::Author};

const LINES: usize = 14;

pub fn accept(cx: &mut Cx, all: &[u32]) {
    cx.ed.review.proposals.accept(all);
}
pub fn reject(cx: &mut Cx, all: &[u32]) {
    cx.ed.review.proposals.reject(all);
}
fn bundles(cx: &Cx) -> Vec<(Author, Vec<Proposal>)> {
    let mut out: Vec<(Author, Vec<Proposal>)> = vec![];
    for p in cx.ed.review.proposals.open() {
        match out.iter_mut().find(|b| b.0 == p.by) {
            Some(b) => b.1.push(p.clone()),
            None => out.push((p.by.clone(), vec![p.clone()])),
        }
    }
    out
}
pub(super) fn list(ui: &mut Ui, cx: &mut Cx) {
    for (by, all) in bundles(cx) {
        let title = by.task.as_deref().unwrap_or_else(|| by.title());
        let nrs: Vec<u32> = all.iter().map(|p| p.nr).collect();
        ui.add_space(6.0);
        head(ui, title, |ui| {
            let b = ui.button("Reject").on_hover_text("Nothing of this happens");
            b.named(Role::Button, &format!("Reject what {title} asks"));
            if b.clicked() {
                reject(cx, &nrs);
            }
            let b = ui.button("Accept").on_hover_text("Everything of this happens now");
            b.named(Role::Button, &format!("Accept what {title} asks"));
            if b.clicked() {
                accept(cx, &nrs);
            }
            if all.iter().filter(|p| look::can(p)).count() > 1 && look::button(ui, &format!("Preview {title}")) {
                look::start(cx, &all, title);
            }
        });
        let who = if by.task.is_some() { format!("{} asks", by.title()) } else { "asks first".into() };
        ui.label(RichText::new(format!("{who}, nothing of this has happened yet")).size(11.5).color(theme::agent()));
        all.iter().for_each(|p| card(ui, cx, p));
    }
}
fn card(ui: &mut Ui, cx: &mut Cx, p: &Proposal) {
    let look = Frame::new().fill(theme::raised()).stroke(Stroke::new(1.0, theme::agent().gamma_multiply(0.5)));
    look.corner_radius(6).inner_margin(Margin::same(8)).outer_margin(Margin::symmetric(0, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        head(ui, &p.label, |ui| {
            if small(ui, icons::X, &format!("Reject {}", p.id()), "Reject. Nothing happens") {
                reject(cx, &[p.nr]);
            }
            if small(ui, icons::CHECK, &format!("Accept {}", p.id()), "Accept. It happens now") {
                accept(cx, &[p.nr]);
            }
            if !p.is_outside() && small(ui, icons::CROSSHAIR, &format!("Show {}", p.id()), "Show what it is about") {
                show(cx, p.nr);
            }
            if look::can(p) && look::button(ui, &format!("Preview {}", p.id())) {
                look::start(cx, std::slice::from_ref(p), &p.label);
            }
        });
        for line in p.about.iter().take(LINES) {
            ui.label(RichText::new(line).size(11.5).color(theme::weak()));
        }
        if p.about.len() > LINES {
            ui.weak(format!("and {} more", p.about.len() - LINES));
        }
        if let Some(why) = &p.why {
            ui.label(RichText::new(format!("This did not work: {why}")).size(11.5).color(theme::bad()));
        }
        let can = p.can_leave();
        for c in p.changed.iter().take(LINES) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let out = p.leaves(c);
                let text = |t: &str, color: Color32| {
                    let t = RichText::new(t).size(11.5).color(color);
                    if out { t.strikethrough() } else { t }
                };
                let what = if c.object.is_empty() { &c.file } else { &c.object };
                if can {
                    let (icon, word) = if out { (icons::PLUS, "Take back in") } else { (icons::X, "Leave out") };
                    let name = format!("{word} {what} {}", c.key);
                    if small(ui, icon, &name, "Only this value stays as it is") {
                        cx.ed.review.proposals.leave_out(p.nr, c);
                    }
                }
                ui.label(text(what, theme::text()));
                if c.key.is_empty() {
                    let gone = c.new.is_null();
                    ui.label(text(
                        if gone { "deleted" } else { "new" },
                        if gone { theme::bad() } else { theme::good() },
                    ));
                    return;
                }
                let value = |v: &Value| short(&Some(v.clone()).filter(|v| !v.is_null()));
                ui.label(text(&c.key, theme::weak()));
                ui.label(text(&value(&c.old), theme::faint()));
                ui.label(text(icons::ARROW_RIGHT, theme::faint()));
                ui.label(text(&value(&c.new), theme::code()));
            });
        }
        if p.changed.len() > LINES {
            ui.weak(format!("and {} more", p.changed.len() - LINES));
        }
    });
}
fn show(cx: &mut Cx, nr: u32) {
    let of = cx.ed.review.proposals.open().find(|p| p.nr == nr).map(|p| p.args());
    if let Some(name) = of.as_ref().and_then(|a| a.text("in")) {
        if let Ok(file) = cx.ed.docs.p.open_screen(name) {
            cx.ed.open_screen(&file);
        }
        return;
    }
    let all = cx.ed.review.proposals.items(&cx.ed.docs.p, nr);
    if all.is_empty() {
        return cx.ed.toasts.add(Tone::Info, "Nothing of it stands in this scene");
    }
    cx.ed.select.set(all);
    cx.ed.run("view.focus");
}
pub fn bar(ctx: &Context, cx: &mut Cx) {
    errand::step(ctx, cx);
    cx.ed.review.proposals.find_things(&cx.ed.docs.p);
    if look::bar(ctx, cx) {
        return;
    }
    let Some(p) = cx.ed.review.proposals.open().find(|p| p.stands_out()).cloned() else { return };
    let (yes, tip) = if p.is_outside() {
        ("Allow", "Opens the review, where it says what this is about")
    } else {
        ("Delete", "Selects it in the scene and opens the review")
    };
    look::above(ctx, look::below_tools(ctx, cx), "large deletion", |ui| {
        ui.label(RichText::new(icons::ROBOT).size(16.0).color(theme::agent()));
        ui.label(theme::strong(format!("{} wants to: {}", p.by.title(), look::brief(&p.label))));
        ui.add_space(8.0);
        if ui.button("Show").on_hover_text(tip).clicked() {
            cx.ed.show.push("review".into());
            if !p.is_outside() {
                show(cx, p.nr);
            }
        }
        if ui.button(yes).clicked() {
            accept(cx, &[p.nr]);
        }
        if ui.button("Refuse").clicked() {
            reject(cx, &[p.nr]);
        }
    });
}
