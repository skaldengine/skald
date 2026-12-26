use crate::{
    editor::Cx,
    inspector::slide::select_all,
    theme::{self, strong},
};
use egui::{Align2, Button, Context, Frame, Id, Key, Margin, Order, RichText, Stroke, TextEdit, vec2};

pub struct Prompt {
    title: String,
    hint: String,
    text: String,
    run: fn(&mut Cx, &str),
    fresh: bool,
}
impl Prompt {
    pub fn new(title: &str, hint: &str, text: &str, run: fn(&mut Cx, &str)) -> Self {
        Self { title: title.into(), hint: hint.into(), text: text.into(), run, fresh: true }
    }
}
pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut p) = cx.ed.prompt.take() else { return };
    let (mut yes, mut no) = (false, ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)));
    let area =
        egui::Area::new(Id::unique("prompt")).order(Order::Foreground).anchor(Align2::CENTER_TOP, vec2(0.0, 140.0));
    area.show(ctx, |ui| {
        let f = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, theme::EDGE));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.set_width(400.0);
            ui.label(strong(&p.title).size(14.0).color(theme::BRIGHT));
            ui.add_space(4.0);
            let r =
                ui.add(TextEdit::singleline(&mut p.text).desired_width(f32::INFINITY).margin(Margin::symmetric(8, 6)));
            if std::mem::take(&mut p.fresh) {
                r.request_focus();
                select_all(ui, r.id, p.text.chars().count());
            }
            yes |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            ui.label(RichText::new(&p.hint).size(11.5).color(theme::WEAK));
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ok = RichText::new("OK").color(theme::ON_ACCENT);
                yes |= ui.add(Button::new(ok).fill(theme::ACCENT).min_size(vec2(84.0, 26.0))).clicked();
                no |= ui.add(Button::new("Cancel").min_size(vec2(84.0, 26.0))).clicked();
            });
        });
    });
    if yes {
        (p.run)(cx, &p.text);
    } else if !no {
        cx.ed.prompt = Some(p);
    }
}
