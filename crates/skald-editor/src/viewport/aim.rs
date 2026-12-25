use super::surface::{cast, near};
use crate::editor::Cx;
use egui::{Rect, pos2};
use glam::Vec3;
use skald_render::{Pick, Picked};

pub fn aim(cx: &Cx, p: Pick) -> Picked {
    let l = &cx.ed.look;
    let none = Picked { tag: p.tag, ..Default::default() };
    let Some(live) = cx.live.as_ref().filter(|_| !l.flat) else { return none };
    let k = l.rect.width() / l.size[0].max(1) as f32;
    let point = |q: [f32; 2]| pos2(l.rect.left() + q[0] * k, l.rect.top() + q[1] * k);
    let (proj, frame) = (l.world(), Rect::from_two_pos(point(p.from), point(p.to)));
    let w = live.game.world.borrow();
    let shown = || w.entities.iter().filter(|e| e.visible && !e.model.is_empty());
    let (o, d) = proj.ray(point(p.from));
    let mut best: Option<(f32, u32, Vec3)> = None;
    for id in shown().map(|e| e.id) {
        for (_, x, tris) in near(cx, o, d, 0.0, |i| i == id) {
            let inv = x.inverse();
            if let Some((t, n)) = cast(&tris, inv.transform_point3(o), inv.transform_vector3(d))
                && best.is_none_or(|b| t < b.0)
            {
                best = Some((t, id, inv.transpose().transform_vector3(n).normalize_or(Vec3::Y)));
            }
        }
    }
    let inside = shown().filter(|e| proj.at(e.pos).is_some_and(|a| frame.contains(a)));
    Picked {
        id: best.map(|b| b.1),
        at: best.map(|b| (o + d * b.0, if b.2.dot(d) > 0.0 { -b.2 } else { b.2 })),
        ids: inside.map(|e| e.id).collect(),
        ..none
    }
}
