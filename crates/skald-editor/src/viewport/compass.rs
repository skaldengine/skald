use super::{Side, fly};
use crate::{editor::Cx, named::Named, theme};
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2, vec2};
use glam::Vec3;

const SIZE: f32 = 74.0;
const ARM: f32 = 25.0;

pub fn ends(rot: glam::Quat) -> [(Side, Vec2, f32); 6] {
    let list = [
        (Side::Right, Vec3::X),
        (Side::Top, Vec3::Y),
        (Side::Front, Vec3::Z),
        (Side::Left, Vec3::NEG_X),
        (Side::Bottom, Vec3::NEG_Y),
        (Side::Back, Vec3::NEG_Z),
    ];
    list.map(|(side, axis)| {
        let v = rot.inverse() * axis;
        (side, vec2(v.x, -v.y) * ARM, v.z)
    })
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let all = Rect::from_min_size(r.right_top() + vec2(-SIZE - 8.0, super::bar::TOP + 14.0), Vec2::splat(SIZE));
    if cx.ed.look.flat || r.height() < 220.0 {
        return;
    }
    cx.ed.look.over.push(all);
    let mid = all.center();
    let whole = ui.interact(all, ui.scope_id().with("compass"), Sense::click());
    let now = cx.ed.look.side.map_or("Perspective".into(), |s| format!("{s:?}"));
    whole.named(egui::Role::Canvas, "Compass").holds(&now);
    let mouse = whole.hover_pos();
    if whole.hovered() {
        ui.painter().circle_filled(mid, SIZE * 0.5, theme::shade(90));
    }
    let mut list = ends(cx.ed.look.view().rot());
    list.sort_by(|a, b| a.2.total_cmp(&b.2));
    let near = |at: Pos2| mouse.is_some_and(|m| m.distance(at) < 9.0);
    let over = list.iter().rev().find(|e| near(mid + e.1)).map(|e| e.0);
    for (side, at, _) in list {
        draw(ui, mid, mid + at, side, over == Some(side));
    }
    ui.painter().circle_filled(mid, 4.0, if over.is_none() && near(mid) { theme::accent() } else { theme::weak() });
    let tip = over.map_or("Click an axis to look along it, the middle for perspective".into(), |s| format!("{s:?}"));
    if whole.on_hover_text(tip).clicked() {
        match over {
            Some(s) => fly::side(&mut cx.ed.look, Some(s)),
            None => cx.ed.look.own_view(),
        }
    }
}
fn draw(ui: &Ui, mid: Pos2, at: Pos2, side: Side, over: bool) {
    let axis = side.axis();
    let ink = if over { theme::accent() } else { theme::axes()[axis] };
    let g = ui.painter();
    if matches!(side, Side::Right | Side::Top | Side::Front) {
        g.line_segment([mid, at], Stroke::new(2.0, ink));
        g.circle_filled(at, 8.0, ink);
        g.text(at, Align2::CENTER_CENTER, ["X", "Y", "Z"][axis], FontId::proportional(10.5), Color32::BLACK);
    } else {
        g.circle(at, 5.5, ink.gamma_multiply(0.35), Stroke::new(1.2, ink));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::Cam;
    #[test]
    fn the_axes_point_where_they_do_in_the_picture() {
        let cam = Cam::looking(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, 50.0);
        let all = ends(cam.rot());
        let of = |s: Side| all.iter().find(|e| e.0 == s).unwrap();
        assert!(of(Side::Right).1.x > ARM * 0.99 && of(Side::Top).1.y < -ARM * 0.99);
        assert!(of(Side::Front).2 > 0.99 && of(Side::Back).2 < -0.99);
    }
}
