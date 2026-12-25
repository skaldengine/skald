use super::{Frame, Handle, SIZE, hit, sheet};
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
type Mark = (String, Handle, Vec<Pos2>);

fn axis(i: usize) -> &'static str {
    ["x", "y", "z"][i]
}
fn all(p: &Proj, f: &Frame) -> Vec<Mark> {
    let Some(mid) = p.at(f.at) else { return vec![] };
    match f.tool {
        Tool::Move => moves(p, f, mid),
        Tool::Rotate => turns(p, f, mid),
        Tool::Scale => scales(p, f, mid, &[0.8, 0.95, 0.6]),
        Tool::All => {
            let ends = scales(p, f, mid, &[hit::BOX]);
            moves(p, f, mid).into_iter().chain(turns(p, &hit::inner(f), mid)).chain(ends).collect()
        }
        Tool::Rect => f.sheet.map_or(vec![], |s| edges(p, f, &s)),
        _ => vec![],
    }
}
fn along(p: &Proj, f: &Frame, i: usize, at: &[f32]) -> Vec<Pos2> {
    at.iter().filter_map(|k| p.at(f.at + f.axis(i) * f.size * *k)).collect()
}
fn moves(p: &Proj, f: &Frame, mid: Pos2) -> Vec<Mark> {
    let line = |i: usize| (format!("Move along {}", axis(i)), Handle::Move(i), along(p, f, i, &[0.8, 0.95, 0.6]));
    let plane = |i: usize| {
        let mid = hit::corners(f, i).iter().sum::<Vec3>() / 4.0;
        let name = format!("Move along {} and {}", axis((i + 1) % 3), axis((i + 2) % 3));
        (name, Handle::Plane(i), p.at(mid).into_iter().collect())
    };
    let free = ("Move on the surfaces".into(), Handle::Surface, vec![mid]);
    (0..3).map(line).chain((0..3).map(plane)).chain([free]).collect()
}
fn turns(p: &Proj, f: &Frame, mid: Pos2) -> Vec<Mark> {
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
fn scales(p: &Proj, f: &Frame, mid: Pos2, at: &[f32]) -> Vec<Mark> {
    let line = |i: usize| (format!("Scale along {}", axis(i)), Handle::Scale(i), along(p, f, i, at));
    (0..3).map(line).chain([("Scale".into(), Handle::Grow, vec![mid])]).collect()
}
fn edges(p: &Proj, f: &Frame, s: &sheet::Sheet) -> Vec<Mark> {
    let spot = |e: [i8; 2]| -> Vec<Pos2> { p.at(f.at + f.axes * s.spot(e)).into_iter().collect() };
    let part = |(k, side): (usize, i8)| match side {
        0 => None,
        1 => Some(format!("+{}", axis(k))),
        _ => Some(format!("-{}", axis(k))),
    };
    let edge = |e: [i8; 2]| {
        let name: Vec<String> = s.sides().into_iter().zip(e).filter_map(part).collect();
        (format!("Stretch to {}", name.join(" ")), Handle::Edge(e), spot(e))
    };
    let inside = ("Move in the rectangle".into(), Handle::Plane(s.normal), spot([0, 0]));
    sheet::EDGES.into_iter().map(edge).chain([inside]).collect()
}
