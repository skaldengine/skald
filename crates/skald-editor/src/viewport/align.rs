use super::{Pivot, gizmo};
use crate::{
    action::Action,
    arrange,
    editor::Cx,
    pose::{Change, Pose},
    theme::icons,
};
use glam::{Quat, Vec3};
use skald_edit::Item;

const STEPS: [f32; 10] = [0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 50.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Follow {
    item: Item,
    at: Option<Vec3>,
}

fn movable(cx: &Cx) -> bool {
    !cx.ed.select.is_empty() && !cx.ed.play.on()
}
pub const ACTIONS: &[Action] = &[
    Action::new("tool.pivot", "Pivot or centre", "", |cx| cx.ed.look.pivot = cx.ed.look.pivot.other())
        .icon(icons::CROSSHAIR_SIMPLE)
        .menu("Edit/Tool")
        .toggle(|cx| cx.ed.look.pivot == Pivot::Centre),
    Action::new("tool.finer", "Smaller grid", "", |cx| step(cx, false)).menu("Edit/Tool"),
    Action::new("tool.coarser", "Larger grid", "", |cx| step(cx, true)).menu("Edit/Tool"),
    Action::new("edit.to_grid", "Push to the grid", "", to_grid)
        .icon(icons::GRID_FOUR)
        .menu("Object")
        .when(movable)
        .gap(),
    Action::new("edit.to_view", "Move to the view", "", to_view).icon(icons::CROSSHAIR).menu("Object").when(movable),
    Action::new("edit.like_view", "Align with the view", "", like_view)
        .icon(icons::VIDEO_CAMERA)
        .menu("Object")
        .when(|cx| movable(cx) && !cx.ed.look.flat),
    Action::new("view.follow", "Follow the selection", "", follow)
        .icon(icons::PERSON_SIMPLE_WALK)
        .menu("View")
        .toggle(|cx| cx.ed.look.follow.is_some())
        .when(|cx| cx.ed.look.follow.is_some() || !cx.ed.select.is_empty()),
];

pub fn next_step(now: f32, up: bool) -> f32 {
    let more = STEPS.into_iter().find(|s| *s > now * 1.001);
    let less = STEPS.into_iter().rev().find(|s| *s < now * 0.999);
    if up { more } else { less }.unwrap_or(now)
}
fn step(cx: &mut Cx, up: bool) {
    let p = &mut cx.ed.prefs;
    p.snap_move = next_step(p.snap_move, up);
    let text = format!("Grid of {} m", p.snap_move);
    cx.ed.toasts.add(crate::toast::Tone::Info, text);
}
fn poses(cx: &Cx) -> Vec<(Item, Pose)> {
    let all = cx.ed.select.items().iter().filter(|i| !cx.ed.select.locked.contains(&i.thing));
    all.filter_map(|i| Some((*i, gizmo::world(cx, *i)?))).collect()
}
fn to_grid(cx: &mut Cx) {
    let s = cx.ed.prefs.snap_move;
    let to = |p: Vec3| Vec3::new(gizmo::step(p.x, s), gizmo::step(p.y, s), gizmo::step(p.z, s));
    let shift = |p: Vec3| Change { shift: to(p) - p, ..Change::at(p, Quat::IDENTITY) };
    let moves = poses(cx).into_iter().map(|(i, p)| (i, shift(p.pos))).collect();
    arrange::change(cx, "Push to the grid", moves);
}
fn to_view(cx: &mut Cx) {
    let mut to = cx.ed.look.frame.into_axes(cx.ed.look.cam.pivot());
    let all = poses(cx);
    let Some((_, last)) = all.last() else { return };
    if cx.ed.look.flat {
        to.z = last.pos.z;
    }
    let by = Change { shift: to - last.pos, ..Change::at(last.pos, Quat::IDENTITY) };
    arrange::change(cx, "Move to the view", all.iter().map(|(i, _)| (*i, by)).collect());
}
fn like_view(cx: &mut Cx) {
    let cam = cx.ed.look.view();
    let all = poses(cx);
    let Some((_, last)) = all.last() else { return };
    let to = cx.ed.look.frame.pose_into(&Pose { pos: cam.pos, rot: cam.rot(), ..*last });
    let turn = (to.rot * last.rot.inverse()).normalize();
    let by = Change { shift: to.pos - last.pos, turn, ..Change::at(last.pos, Quat::IDENTITY) };
    arrange::change(cx, "Align with the view", all.iter().map(|(i, _)| (*i, by)).collect());
}
fn follow(cx: &mut Cx) {
    let first = cx.ed.select.primary().filter(|_| cx.ed.look.follow.is_none());
    cx.ed.look.follow = first.map(|item| Follow { item, at: None });
    if first.is_some() {
        super::fly::focus(cx);
    }
}
pub fn go_along(cx: &mut Cx) {
    let Some(f) = cx.ed.look.follow else { return };
    let id = cx.ed.docs.map.ids(f.item).into_iter().next();
    let now = cx.live.as_ref().and_then(|l| l.game.world.borrow().get(id?).map(|e| e.pos));
    let l = &mut cx.ed.look;
    if let (Some(was), Some(is)) = (f.at, now) {
        l.cam.pos += is - was;
        if let Some(g) = &mut l.goal {
            g.pos += is - was;
        }
    }
    l.follow = now.map(|_| Follow { at: now, ..f });
}

#[cfg(test)]
mod tests {
    use super::next_step;
    #[test]
    fn the_grid_grows_and_shrinks_in_steps() {
        assert_eq!((next_step(0.25, true), next_step(0.25, false)), (0.5, 0.1));
        assert_eq!((next_step(0.3, true), next_step(0.3, false)), (0.5, 0.25));
        assert_eq!((next_step(50.0, true), next_step(0.01, false)), (50.0, 0.01));
    }
}
