use super::{Frame, Handle, SIZE, hit};
use crate::{
    editor::Cx,
    named::Named,
    viewport::{Proj, Tool},
};
use egui::{Pos2, Rect, Role, Sense, Ui, UiBuilder, Vec2};
use glam::Vec3;

pub fn ui(ui: &mut Ui, cx: &Cx) {
    let p = cx.ed.look.proj();
    let Some(f) = super::frame(cx, &p) else { return };
    if ui.ctx().accesskit_node_builder(ui.unique_id(), |_| ()).is_none() {
        return;
    }
    let c = ui.new_child(UiBuilder::new().max_rect(p.rect).id_salt("handles"));
    c.named(Role::Group, "Handles");
    for (name, handle, places) in all(&p, &f) {
        if let Some(at) = places.into_iter().find(|m| hit::find(&p, &f, *m) == Some(handle)) {
            let r = Rect::from_center_size(at, Vec2::splat(8.0));
            c.interact(r, c.scope_id().with(&name), Sense::hover()).named(Role::GraphicsSymbol, &name);
        }
    }
}
fn all(p: &Proj, f: &Frame) -> Vec<(String, Handle, Vec<Pos2>)> {
    let Some(mid) = p.at(f.at) else { return vec![] };
    let axis = |i: usize| ["x", "y", "z"][i];
    let along = |i: usize| -> Vec<Pos2> {
        [0.8, 0.95, 0.6].iter().filter_map(|k| p.at(f.at + f.axis(i) * f.size * *k)).collect()
    };
    match f.tool {
        Tool::Move => {
            let line = |i: usize| (format!("Move along {}", axis(i)), Handle::Move(i), along(i));
            let plane = |i: usize| {
                let mid = hit::corners(f, i).iter().sum::<Vec3>() / 4.0;
                let name = format!("Move along {} and {}", axis((i + 1) % 3), axis((i + 2) % 3));
                (name, Handle::Plane(i), p.at(mid).into_iter().collect())
            };
            let free = ("Move on the surfaces".into(), Handle::Surface, vec![mid]);
            (0..3).map(line).chain((0..3).map(plane)).chain([free]).collect()
        }
        Tool::Rotate => {
            let ring = |i: usize| {
                let mut all = hit::arc(p, f, i);
                let half = all.len() / 2;
                all.rotate_left(half);
                (format!("Turn around {}", axis(i)), Handle::Turn(i), all)
            };
            let out = [(1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
            let out = out.map(|(x, y)| mid + Vec2::new(x, y).normalized() * SIZE * 1.18);
            let roll = ("Turn around the view".into(), Handle::Roll, out.to_vec());
            f.turns().map(ring).chain([roll]).collect()
        }
        Tool::Scale => {
            let line = |i: usize| (format!("Scale along {}", axis(i)), Handle::Scale(i), along(i));
            (0..3).map(line).chain([("Scale".into(), Handle::Grow, vec![mid])]).collect()
        }
        _ => vec![],
    }
}
