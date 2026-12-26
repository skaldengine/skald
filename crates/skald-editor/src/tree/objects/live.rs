use crate::editor::Cx;
use skald_core::world::Entity;
use skald_edit::{Value, json};

pub fn list(cx: &Cx) -> Vec<u32> {
    let Some(live) = cx.live.as_ref().filter(|_| cx.ed.play.on()) else { return vec![] };
    let known = &cx.ed.docs.map.item;
    live.game.world.borrow().entities.iter().map(|e| e.id).filter(|id| !known.contains_key(id)).collect()
}
pub fn title(e: &Entity) -> String {
    match (e.name.is_empty(), e.model.is_empty()) {
        (false, _) => e.name.clone(),
        (_, false) => format!("{} {}", e.model, e.id),
        _ => format!("object {}", e.id),
    }
}
pub fn read<T>(cx: &Cx, id: u32, f: impl FnOnce(&Entity) -> T) -> Option<T> {
    let live = cx.live.as_ref()?;
    let w = live.game.world.borrow();
    w.get(id).map(f)
}
fn values(e: &Entity) -> Value {
    let short = |n: f32, by: f64| (n as f64 * by).round() / by;
    let turn = crate::pose::degrees(e.rot, glam::Vec3::ZERO);
    let mut with = json!({ "pos": crate::pose::round(e.pos, 1000.0) });
    if turn.length() > 0.01 {
        with["rot"] = crate::pose::round(turn, 100.0);
    }
    if e.scale != glam::Vec3::ONE {
        let one = e.scale.x == e.scale.y && e.scale.y == e.scale.z;
        with["scale"] = if one { json!(short(e.scale.x, 1000.0)) } else { crate::pose::round(e.scale, 1000.0) };
    }
    if !e.model.is_empty() {
        with["model"] = e.model.as_str().into();
    }
    with
}
pub fn keep(cx: &mut Cx, id: u32) {
    let Some((name, with)) = read(cx, id, |e| (e.name.clone(), values(e))) else { return };
    let file = cx.ed.docs.main();
    let made = cx.ed.edit("", |p| crate::edits::objects::add_free(p, &file, None, &name, with));
    if let Some(item) = made {
        cx.ed.select.only(item);
    }
}
