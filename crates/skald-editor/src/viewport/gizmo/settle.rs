//! Ziehen auf den Flächen unter der Maus entlang.
use super::{Frame, snap};
use crate::{
    editor::Cx,
    pose::{self, Change, Pose},
    viewport::{Proj, surface},
};
use egui::{Modifiers, Pos2};
use glam::{Quat, Vec3};
use skald_edit::{Item, Kind, ThingKind};
use std::collections::HashSet;

/// `grid`: Weite des Rasters. Umschalt lehnt an die Fläche an, bei Aufklebern ist das umgekehrt: Sie liegen immer an
pub(super) fn settle(
    cx: &Cx,
    p: &Proj,
    m: Pos2,
    mods: Modifiers,
    (f, items, own): (&Frame, &[(Item, Pose)], &HashSet<u32>),
    grid: Option<f32>,
) -> Option<Change> {
    let (o, d) = p.ray(m);
    let hit = surface::ray(cx, o, d, own)?;
    let mut c = Change::at(f.foot, f.axes);
    c.shift = hit.pos - f.foot;
    if f.flat {
        c.shift = grid.map_or(c.shift, |s| snap::grid(f.foot, c.shift, [true, true, false], s));
        return Some(c);
    }
    if let Some(s) = grid {
        c.shift = snap::on_plane(hit.pos, hit.normal, s) - f.foot;
    }
    let (i, last) = items.last()?;
    let sticker = cx.ed.docs.p.info(i.thing).is_some_and(|x| x.kind == Kind::Thing(ThingKind::Decal));
    if sticker != mods.shift {
        c.turn = if sticker {
            pose::onto(last.rot, hit.normal) * last.rot.inverse()
        } else {
            Quat::from_rotation_arc((last.rot * Vec3::Y).normalize(), hit.normal)
        };
    }
    Some(c)
}
