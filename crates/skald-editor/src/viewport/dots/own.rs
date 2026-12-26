use super::{Dot, Means, find::shines_one_way};
use crate::{
    edits::objects::{self, component},
    inside::View,
    pose,
};
use glam::{Affine3A, Quat, Vec3};
use skald_edit::{Item, Project};

fn seat(w: &View, p: &Project, i: Item) -> Option<(Vec3, Quat, Vec3)> {
    let q = pose::get(p, i)?;
    let soil = p.world_place(i).and_then(|at| at.soil);
    let lift = soil.map_or(0.0, |s| w.rise(s.x as f32, s.y as f32));
    Some((q.pos + Vec3::Y * lift, q.rot, q.scale))
}
fn axes((at, rot, size): (Vec3, Quat, Vec3)) -> Affine3A {
    Affine3A::from_scale_rotation_translation(size, rot, at)
}
fn above(w: &View, p: &Project, i: Item) -> Option<Affine3A> {
    let (all, at) = p.object_at(i)?;
    match all.parent(at) {
        Some(up) => seat(w, p, p.object_item(&all, up)?).map(axes),
        None => Some(Affine3A::IDENTITY),
    }
}
pub fn of(w: &View, p: &Project, i: Item, out: &mut Vec<Dot>) {
    let mut put = |item: Item, path: &str, name: String, axes: Affine3A, own: Vec3| {
        let (at, path) = (axes.transform_point3(own), path.to_string());
        out.push(Dot { item, path, name, axes, at, flat: false, list: false, means: Means::Point });
    };
    if component(p, i, "light").is_some() {
        let read = |k: &str| p.value(i, k).as_ref().and_then(pose::vec3);
        let kind = p.value(i, "light.kind").and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
        if let Some(to) = read("light.target") {
            above(w, p, i).into_iter().for_each(|up| put(i, "light.target", "Points at".into(), up, to));
        } else if let (true, Some((at, rot, _))) = (shines_one_way(&kind), seat(w, p, i)) {
            let lamp = at + rot * read("light.pos").unwrap_or_default();
            let to = read("light.dir").unwrap_or(Vec3::NEG_Y);
            put(i, "light.dir", "Shines towards".into(), Affine3A::from_rotation_translation(rot, lamp), to);
        }
    }
    for (k, wheel) in objects::wheels_below(p, i).into_iter().enumerate() {
        let up = p.object_at(wheel).and_then(|(all, at)| p.object_item(&all, all.parent(at)?));
        let (Some(up), Some(own)) = (up.and_then(|up| seat(w, p, up)).map(axes), seat(w, p, wheel)) else {
            continue;
        };
        put(wheel, "pos", format!("Wheel {}", k + 1), up, up.inverse().transform_point3(own.0));
    }
}
