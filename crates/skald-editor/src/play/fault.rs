use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{
    CursorIcon, FontId, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

const HIGH: f32 = 30.0;
const FOOT: f32 = 58.0;
const CLOSE: f32 = 28.0;
const MOST: f32 = 980.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, r: Rect) -> Option<Rect> {
    if !cx.ed.play.on() || cx.ed.play.error.is_some() || r.width() < 200.0 {
        return None;
    }
    let text = cx.ed.log.fault()?.text.clone();
    let mut job = LayoutJob::simple_singleline(
        format!("{}  {}", icons::WARNING, short(&text)),
        FontId::proportional(12.5),
        theme::bright(),
    );
    let room = (r.width() - 32.0).min(MOST) - CLOSE - 20.0;
    job.wrap = TextWrapping::truncate_at_width(room);
    let line = ui.fonts_mut(|f| f.layout_job(job));
    let size = vec2(line.size().x + CLOSE + 20.0, HIGH);
    let at = Rect::from_min_size(pos2(r.center().x - size.x / 2.0, r.bottom() - FOOT - HIGH), size);
    let (body, close) = at.split_left_right_at_x(at.right() - CLOSE);
    let edge = Stroke::new(1.0, theme::bad());
    ui.painter().rect(at, 6.0, theme::popup().gamma_multiply(0.96), edge, StrokeKind::Inside);
    ui.painter().galley(pos2(body.left() + 12.0, body.center().y - line.size().y / 2.0), line, theme::bright());
    let hit = ui.interact(body, ui.scope_id().with("fault"), Sense::click());
    hit.named(Role::Alert, short(&text));
    let hit = hit.on_hover_text(format!("{text}\n\nClick to go there")).on_hover_cursor(CursorIcon::PointingHand);
    let shut = UiBuilder::new().max_rect(close.shrink2(Vec2::splat(3.0)));
    let shut = ui.scope_builder(shut, |ui| widgets::mini(ui, icons::X, "Hide this message").clicked()).inner;
    if shut {
        cx.ed.log.hush();
    }
    if hit.clicked() {
        cx.ed.play.captured = false;
        match crate::console::place(&text) {
            Some(place) => crate::code::go(cx, &place),
            None => cx.ed.show.push("console".into()),
        }
    }
    Some(at)
}
fn short(text: &str) -> &str {
    let text = text.lines().next().unwrap_or_default();
    let from = crate::console::place(text).and_then(|p| text.find(&p));
    let rest = &text[from.unwrap_or(0)..];
    rest.strip_prefix("[script]").unwrap_or(rest).trim_start()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_mistake_is_told_in_one_line_that_begins_with_its_place() {
        let why = "scripts/components/coin.luau:12: attempt to index nil";
        let text = format!("[script] coin: the component 'coin' stopped in tick(): {why}\nstack: tick");
        assert_eq!(super::short(&text), why);
        assert_eq!(super::short("[script] nothing of that name"), "nothing of that name");
    }
}
