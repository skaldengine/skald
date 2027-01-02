use crate::{
    named::Named,
    theme::{self, logo},
};
use egui::{
    Area, Color32, Context, Frame, Id, Order, Painter, Panel, Popup, Rangef, Rect, Response, Sense, Stroke, StrokeKind,
    Ui, emath::GuiRounding, pos2, vec2,
};

pub const HIGH: f32 = 38.0;
pub const LOW: f32 = 32.0;
pub const BUTTON: f32 = 46.0;
const RED: Color32 = Color32::from_rgb(0xc4, 0x2b, 0x1c);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Small,
    Large,
    Close,
}

#[derive(Default)]
pub struct Bar {
    pub own: bool,
    pub hot: Option<bool>,
    pub high: f32,
    pub free: Vec<Rangef>,
    pub press: Option<Press>,
}
impl Bar {
    pub fn room(&self) -> f32 {
        if self.own { 3.0 * BUTTON } else { 0.0 }
    }
    pub fn strip(&mut self, ui: &mut Ui, title: &str) {
        if !self.own {
            return;
        }
        Panel::top("bar").exact_size(LOW).show_separator_line(false).frame(Frame::new().fill(theme::GAP)).show(
            ui,
            |ui| {
                let r = ui.max_rect();
                logo::paint(ui, Rect::from_center_size(r.left_center() + vec2(18.0, 0.0), vec2(16.0, 16.0)));
                let wide = r.width() - 34.0 - self.room();
                let text = theme::widgets::cut(ui, title, 12.0, ink(ui), wide);
                ui.painter().galley(r.left_center() + vec2(34.0, -text.size().y / 2.0), text, theme::TEXT);
            },
        );
        self.whole(ui.ctx(), LOW);
    }
    pub fn whole(&mut self, ctx: &Context, high: f32) {
        let all = ctx.content_rect();
        self.over(ctx, high, &[Rangef::new(all.left(), all.right() - self.room())]);
    }
    pub fn over(&mut self, ctx: &Context, high: f32, free: &[Rangef]) {
        self.high = high;
        self.free.clear();
        if !self.own {
            return;
        }
        if !Popup::is_any_open(ctx) {
            self.free.extend(free.iter().filter(|r| r.span() > 0.0));
        }
        let all = ctx.content_rect();
        let at = pos2(all.right() - self.room(), all.top());
        let area = Area::new(Id::unique("window buttons")).order(Order::Tooltip).fixed_pos(at).constrain(false);
        let shown = area.show(ctx, |ui| {
            let is_large = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.horizontal(|ui| {
                for (press, name) in [
                    (Press::Small, "Minimize"),
                    (Press::Large, if is_large { "Restore" } else { "Maximize" }),
                    (Press::Close, "Close window"),
                ] {
                    let hot = self.hot.filter(|_| press == Press::Large);
                    if button(ui, press, name, vec2(BUTTON, high - 2.0), hot, is_large).clicked() {
                        self.press = Some(press);
                    }
                }
            });
        });
        ctx.move_to_top(shown.response.layer_id);
    }
}
pub(super) fn ink(ui: &Ui) -> Color32 {
    if ui.input(|i| i.focused) { theme::WEAK } else { theme::FAINT }
}
pub(super) fn title(ui: &Ui, text: &str, room: Rangef, y: f32) {
    if room.span() > 90.0 {
        let p = ui.painter().with_clip_rect(ui.max_rect());
        let text = theme::widgets::cut(ui, text, 12.0, ink(ui), room.span());
        p.galley(pos2(room.min, y - text.size().y / 2.0), text, theme::WEAK);
    }
}

fn button(ui: &mut Ui, press: Press, name: &str, size: egui::Vec2, told: Option<bool>, is_large: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::CLICK);
    resp.named(egui::Role::Button, name);
    let down = resp.is_pointer_button_down_on() || told == Some(true);
    let hot = resp.hovered() || told.is_some();
    let fill = match (press, down, hot) {
        (Press::Close, true, _) => RED.gamma_multiply(0.85),
        (Press::Close, _, true) => RED,
        (_, true, _) => theme::PRESSED,
        (_, _, true) => theme::HOVER,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(r, 0.0, fill);
    let ink = match (press, down || hot) {
        (Press::Close, true) => Color32::WHITE,
        (_, true) => theme::BRIGHT,
        _ if ui.input(|i| i.focused) => theme::TEXT,
        _ => theme::WEAK,
    };
    sign(ui.painter(), press, r, ink, is_large);
    resp
}
fn sign(p: &Painter, press: Press, r: Rect, ink: Color32, is_large: bool) {
    let line = Stroke::new(1.0, ink);
    let middle = r.center().round_to_pixel_center(p.pixels_per_point());
    let square = Rect::from_center_size(middle, vec2(10.0, 10.0));
    match press {
        Press::Small => {
            p.hline(square.x_range(), middle.y, line);
        }
        Press::Large if is_large => {
            let front = Rect::from_min_max(square.min + vec2(0.0, 2.0), square.max - vec2(2.0, 0.0));
            p.rect_stroke(front, 1.5, line, StrokeKind::Middle);
            let back = [square.left_top() + vec2(2.5, 0.0), square.right_top(), square.right_bottom() - vec2(0.0, 2.5)];
            p.line(back.to_vec(), line);
        }
        Press::Large => {
            p.rect_stroke(square, 1.5, line, StrokeKind::Middle);
        }
        Press::Close => {
            p.line_segment([square.left_top(), square.right_bottom()], line);
            p.line_segment([square.right_top(), square.left_bottom()], line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput};

    fn frame(ctx: &Context, bar: &mut Bar, events: Vec<Event>) {
        let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)));
        let _ = ctx.run_ui(RawInput { screen_rect, events, ..Default::default() }, |ui| bar.strip(ui, "Console"));
    }
    fn click(ctx: &Context, bar: &mut Bar, pos: Pos2) -> Option<Press> {
        frame(ctx, bar, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            let (button, modifiers) = (PointerButton::Primary, Default::default());
            frame(ctx, bar, vec![Event::PointerButton { pos, button, pressed, modifiers }]);
        }
        bar.press.take()
    }
    #[test]
    fn the_three_buttons_stand_in_the_corner_and_the_rest_moves_the_window() {
        let (ctx, mut bar) = (Context::default(), Bar { own: true, ..Default::default() });
        theme::apply(&ctx);
        (0..3).for_each(|_| frame(&ctx, &mut bar, vec![]));
        assert_eq!((bar.high, bar.free.as_slice()), (LOW, [Rangef::new(0.0, 800.0 - 3.0 * BUTTON)].as_slice()));
        for (x, press) in [(799.0, Press::Close), (731.0, Press::Large), (685.0, Press::Small)] {
            assert_eq!(click(&ctx, &mut bar, pos2(x, 2.0)), Some(press));
        }
        assert_eq!(click(&ctx, &mut bar, pos2(400.0, 10.0)), None);
    }
    #[test]
    fn with_a_bar_of_the_system_there_is_no_second_one() {
        let (ctx, mut bar) = (Context::default(), Bar::default());
        theme::apply(&ctx);
        (0..3).for_each(|_| frame(&ctx, &mut bar, vec![]));
        assert!(bar.free.is_empty() && bar.room() == 0.0);
        assert_eq!(click(&ctx, &mut bar, pos2(799.0, 2.0)), None);
    }
}
