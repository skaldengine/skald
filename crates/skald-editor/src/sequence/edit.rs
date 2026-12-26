use super::cut::{Cut, Pick, t};
use crate::{
    editor::{Cx, Editor},
    toast::Tone,
};
use egui::Context;
use glam::Vec3;
use skald_edit::{Set, ThingId, Value, View, json};

const LEAST: f32 = 0.05;

pub fn secs(v: f32) -> Value {
    let v = (v as f64 * 100.0).round() / 100.0;
    if v == v.trunc() { json!(v as i64) } else { json!(v) }
}
pub fn key_here(cx: &mut Cx) {
    let c = cx.ed.cut();
    let time = cx.ed.sequence.time;
    let ed = &mut *cx.ed;
    let Some(s) = c.at(time).map(|i| &c.shots[i]) else {
        ed.toasts.add(Tone::Info, "Add a shot first".to_string());
        return;
    };
    let cam = ed.look.view();
    let (id, local) = (s.id, (time - s.start).clamp(0.0, s.secs));
    let at = |v: Vec3| v.to_array().map(f64::from);
    let view = View { pos: at(cam.pos), look: at(cam.pivot()), fov: Some(f64::from(cam.fov)) };
    if s.values.get("rig").is_some() {
        ed.toasts.add(Tone::Info, "This shot moves on a rig. Change its numbers, or add a flight".to_string());
        return;
    }
    if let Some(Set::Key(nr)) = ed.edit("Set a camera key", |p| p.set_view(id, f64::from(local), &view)) {
        ed.sequence.pick = Some(Pick { thing: id, list: "key", nr });
    }
}
pub fn shift(ed: &mut Editor, ctx: &Context, c: &Cut, k: Pick, to: f32) {
    let (start, times) = c.times(k.thing, k.list);
    let mut lo = k.nr.checked_sub(1).map_or(0.0, |i| times[i]);
    let mut hi = times.get(k.nr + 1).copied().unwrap_or(f32::MAX);
    if k.list == "key" {
        (lo, hi) = (if k.nr > 0 { lo + LEAST } else { 0.0 }, hi - LEAST);
    } else if c.shot(k.thing).is_some() && k.list != "focus_pull" {
        (lo, hi) = (0.0, f32::MAX);
    }
    let v = secs((to - start).clamp(lo, hi.max(lo)));
    ed.step(ctx, "Move a key", |p| p.set(k.thing, &format!("{}.{}.t", k.list, k.nr), v));
}
pub fn stretch(ed: &mut Editor, ctx: &Context, c: &Cut, id: ThingId, to: f32) {
    let Some(s) = c.shot(id) else { return };
    let new = (to - s.start).max(LEAST * 4.0);
    if !s.flies() {
        ed.step(ctx, "Length of the shot", |p| p.set(id, "time", secs(new)));
        return;
    }
    let times: Vec<f32> = s.list("key").iter().map(t).collect();
    let k = new / s.secs.max(1e-3);
    ed.step(ctx, "Length of the shot", |p| {
        times.iter().enumerate().try_for_each(|(i, t)| p.set(id, &format!("key.{i}.t"), secs(t * k)))
    });
}
pub fn delete(ed: &mut Editor) {
    let Some(k) = ed.sequence.pick else { return };
    let c = ed.cut();
    let n = c.times(k.thing, k.list).1.len();
    let least = if c.shot(k.thing).is_some() { if k.list == "key" { 2 } else { 0 } } else { 1 };
    let done = if k.list.is_empty() || n <= least {
        if k.list == "key" && c.shot(k.thing).is_some() {
            ed.toasts.add(Tone::Info, "A flight needs two keys. Delete the shot instead".to_string());
            return;
        }
        ed.edit("Delete from the cutscene", |p| p.delete(&[k.thing.into()]))
    } else {
        let path = if n == 1 { k.list.to_string() } else { format!("{}.{}", k.list, k.nr) };
        ed.edit("Delete a key", |p| p.unset(k.thing, &path))
    };
    if done.is_some() {
        ed.sequence.pick = None;
    }
}

#[cfg(test)]
mod tests {
    use super::super::cut::tests::project;
    use super::*;
    #[test]
    fn times_are_short_numbers() {
        assert_eq!((secs(1.200_04), secs(3.0)), (json!(1.2), json!(3)));
    }
    #[test]
    fn a_new_key_keeps_the_list_readable() {
        let (_d, mut p) =
            project("[[shot]]\nkey = [\n  { t = 0, pos = [0, 1, 0] }, # in\n  { t = 4, pos = [4, 1, 0] },\n]\n");
        let id = Cut::read(&p, "cutscenes/a.toml").shots[0].id;
        p.insert_item(id, "key", 1, json!({ "t": 2, "pos": [1, 1, 1] })).unwrap();
        let t = p.text("cutscenes/a.toml").unwrap();
        assert_eq!(t.lines().count(), 6, "{t}");
        assert!(t.contains("}, # in\n  { t = 2, pos = [1, 1, 1] },\n  { t = 4"), "{t}");
        assert_eq!(Cut::read(&p, "cutscenes/a.toml").shots[0].secs, 4.0);
    }
}
