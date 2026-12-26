use crate::{
    editor::Cx,
    pose::{Can, Change, Pose, degrees},
};
use anyhow::Result;
use glam::{DVec3, EulerRot, Quat, Vec3};
use skald_edit::{Item, Project, ThingId, WorldPlace};

pub fn can(p: &Project, item: Item) -> Option<Can> {
    let (all, i) = p.object_at(item)?;
    let free = !all.is_root(i) && !p.world_place(item)?.carried;
    free.then_some(Can { turn: true, scale: true })
}
fn turn(deg: DVec3) -> Quat {
    let r = deg.as_vec3();
    Quat::from_euler(EulerRot::YXZ, r.x.to_radians(), r.y.to_radians(), r.z.to_radians())
}
pub fn get(p: &Project, item: Item) -> Option<Pose> {
    let at = p.world_place(item).filter(|at| !at.carried)?;
    let ground = at.soil.is_some();
    Some(Pose { pos: at.pos.as_vec3(), rot: turn(at.deg), scale: at.scale.as_vec3(), ground })
}
fn short(v: Vec3, n: f64) -> DVec3 {
    (v.as_dvec3() * n).round() / n
}
pub fn apply(p: &mut Project, item: Item, from: &Pose, by: &Change, ground: &dyn Fn(f32, f32) -> f32) -> Result<()> {
    if can(p, item).is_none() {
        return Ok(());
    }
    let Some(at) = p.world_place(item) else { return Ok(()) };
    let lift = if from.ground { ground(from.pos.x, from.pos.z) } else { 0.0 };
    let mut pos = by.point(from.pos + Vec3::Y * lift);
    pos.y -= if at.ground { ground(pos.x, pos.z) } else { lift };
    let pos = Some(short(pos, 1000.0)).filter(|new| !new.abs_diff_eq(at.pos, 5e-4));
    let turned = !by.turn.abs_diff_eq(Quat::IDENTITY, 1e-6);
    let deg = turned.then(|| short(degrees((by.turn * from.rot).normalize(), at.deg.as_vec3()), 100.0));
    let grown = !by.scale.abs_diff_eq(Vec3::ONE, 1e-5);
    let scale = grown.then(|| short(from.scale * by.scale, 1000.0));
    p.place_in_world(item, pos, deg, scale)
}
pub fn settle(cx: &mut Cx, items: &[Item]) {
    let mut moves = vec![];
    for item in items {
        let own = cx.ed.docs.map.ids(*item).into_iter().collect();
        let Some(w) = crate::viewport::place_of(cx, *item) else { continue };
        if let Some(hit) = crate::viewport::below(cx, w.pos + Vec3::Y * 0.5, &own) {
            moves.push((*item, (hit.y - w.pos.y) as f64));
        }
    }
    let label = format!("Set down {}", crate::edits::count(moves.len()));
    cx.ed.edit(&label, |p| {
        for (item, by) in moves {
            if let Some(at) = p.world_place(item) {
                p.place_in_world(item, Some(at.pos + DVec3::Y * by), None, None)?;
            }
        }
        Ok(())
    });
}
pub fn seat(p: &Project, way: &[ThingId]) -> Option<WorldPlace> {
    let first = p.object_at(*way.first()?)?;
    let at = first.0.along(way)?;
    p.world_place(p.object_item(&first.0, at)?)
}
