use crate::{
    editor::{Ask, Cx, Editor},
    theme::{self, strong},
    toast::Tone,
};
use egui::{Align, Align2, Button, Context, Frame, Id, Key, Layout, Margin, Order, RichText, Stroke, vec2};

pub type Answer = (&'static str, fn(&mut Cx));

pub struct Question {
    pub title: String,
    pub text: String,
    pub answers: Vec<Answer>,
}

pub fn shade(ctx: &Context, name: &str) {
    shade_at(ctx, name, Order::Foreground);
}
pub fn shade_at(ctx: &Context, name: &str, order: Order) {
    let all = ctx.content_rect();
    egui::Area::new(Id::unique(name)).order(order).fixed_pos(all.min).show(ctx, |ui| {
        ui.allocate_rect(all, egui::Sense::click_and_drag());
        ui.painter().rect_filled(all, 0.0, theme::shade(120));
    });
}
pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(q) = cx.ed.question.take() else { return };
    let mut hit: Option<fn(&mut Cx)> = None;
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
        hit = q.answers.last().map(|a| a.1);
    } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Enter)) {
        hit = q.answers.first().map(|a| a.1);
    }
    shade(ctx, "question shade");
    let area =
        egui::Area::new(Id::unique("question")).order(Order::Tooltip).anchor(Align2::CENTER_CENTER, vec2(0.0, -60.0));
    area.show(ctx, |ui| {
        let f = Frame::new().fill(theme::popup()).corner_radius(12).stroke(Stroke::new(1.0, theme::rim()));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width(430.0);
            ui.label(strong(&q.title).size(15.0).color(theme::bright()));
            ui.add_space(4.0);
            ui.label(RichText::new(&q.text).color(theme::text()));
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (n, (t, f)) in q.answers.iter().enumerate() {
                    let b =
                        Button::new(RichText::new(*t).color(if n == 0 { theme::on_accent() } else { theme::text() }));
                    let b = if n == 0 { b.fill(theme::accent()) } else { b };
                    if ui.add(b.min_size(vec2(92.0, 28.0))).clicked() {
                        hit = Some(*f);
                    }
                }
            });
        });
    });
    match hit {
        Some(f) => f(cx),
        None => cx.ed.question = Some(q),
    }
}

fn go(cx: &mut Cx) {
    let then = cx.ed.projects.going.take().unwrap_or(Ask::Quit);
    cx.ed.ask(then);
}
impl Editor {
    pub fn unsaved_text(&self) -> String {
        const SHOWN: usize = 6;
        let all = self.docs.p.unsaved_files();
        let more = all.len().saturating_sub(SHOWN);
        let list = all.iter().take(SHOWN).map(String::as_str).collect::<Vec<_>>().join(", ");
        format!("Not saved yet: {list}{}", if more > 0 { format!(" and {more} more") } else { String::new() })
    }
    pub fn leave_for(&mut self, then: Ask) {
        if self.play.on() {
            self.play.leave = Some(then);
            return self.ask(Ask::Stop);
        }
        if !self.docs.p.is_dirty() {
            return self.ask(then);
        }
        let title = if then == Ask::Quit { "Save before quitting?" } else { "Save before this project closes?" };
        self.projects.going = Some(then);
        self.play.captured = false;
        self.question = Some(Question {
            title: title.into(),
            text: self.unsaved_text(),
            answers: vec![
                ("Save", |cx| {
                    cx.ed.save();
                    if !cx.ed.docs.p.is_dirty() {
                        go(cx);
                    }
                }),
                ("Don't save", |cx| {
                    cx.ed.docs.forget_unsaved();
                    go(cx);
                }),
                ("Cancel", |_| {}),
            ],
        });
    }
    pub fn offer_lost(&mut self) {
        self.docs.set_aside();
        self.offer_changes();
        self.ask_lost();
    }
    fn ask_lost(&mut self) {
        if self.docs.rescued().is_none() {
            return;
        }
        self.question = Some(Question {
            title: "Bring back unsaved work?".into(),
            text:
                "The editor did not close properly last time. Its backup holds changes that are not in the files yet."
                    .into(),
            answers: vec![
                ("Bring back", |cx| match cx.ed.docs.recover() {
                    Ok(f) => {
                        cx.ed.toasts.add(Tone::Good, format!("Brought back {}", f.join(", ")));
                        cx.ed.ask_lost();
                    }
                    Err(e) => {
                        log::error!("{e:#}");
                        cx.ed.toasts.add(Tone::Bad, format!("{e:#}. The backup stays for the next start"));
                    }
                }),
                ("Forget it", |cx| {
                    cx.ed.docs.forget_lost();
                    cx.ed.ask_lost();
                }),
                ("Ask next time", |_| {}),
            ],
        });
    }
}
