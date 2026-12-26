pub mod beside;
pub mod shapes;
pub mod steps;

use crate::{action::Action, editor::Cx, edits::objects, pose::round, theme::icons, toast::Tone, viewport};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_edit::{Item, ThingId, ThingKind, Value, json};

const fn new(
    id: &'static str,
    title: &'static str,
    menu: &'static str,
    icon: &'static str,
    run: fn(&mut Cx),
) -> Action {
    Action::new(id, title, "", run).menu(menu).icon(icon)
}
const LIGHT: &str = "Create/Light";
const AIR: &str = "Create/Air and space";
const PHYSICS: &str = "Create/Physics";

pub const ACTIONS: &[Action] = &[
    new("make.thing", "Invisible wall", "Create", icons::CUBE_TRANSPARENT, |cx| {
        plain(cx, ThingKind::Entity, "wall", 0.5, json!({ "collider": { "shape": "box", "size": [0.5, 0.5, 0.5] } }))
    }),
    new("make.point", "Point light", LIGHT, icons::LIGHTBULB, |cx| {
        plain(cx, ThingKind::Light, "", 1.8, json!({ "color": [1.0, 0.72, 0.45], "power": 12 }))
    }),
    new("make.spot", "Spot light", LIGHT, icons::FLASHLIGHT, |cx| {
        plain(cx, ThingKind::Light, "", 3.0, json!({ "kind": "spot", "dir": [0, -1, 0], "outer": 35, "power": 30 }))
    }),
    new("make.area", "Bright panel", LIGHT, icons::RECTANGLE, |cx| {
        let v = json!({ "kind": "rect", "dir": [0, -1, 0], "size": [1.2, 0.6], "power": 20, "visible": true });
        plain(cx, ThingKind::Light, "", 2.5, v)
    }),
    new("make.fire", "Fire", LIGHT, icons::FIRE, |cx| {
        plain(cx, ThingKind::Entity, "fire", 0.05, json!({ "fire": {} }))
    }),
    new("make.mist", "Mist", AIR, icons::CLOUD_FOG, |cx| {
        plain(cx, ThingKind::Mist, "", 0.6, json!({ "size": [5, 1.2, 5], "density": 0.12 }))
    }),
    new("make.wind", "Wind in a box", AIR, icons::WIND, |cx| {
        plain(cx, ThingKind::Volume, "wind", 2.0, json!({ "size": [3, 2, 3], "wind": [6, 0, 0] }))
    }),
    new("make.trigger", "Trigger: tells a script who comes and goes", AIR, icons::BOUNDING_BOX, |cx| {
        plain(cx, ThingKind::Volume, "trigger", 1.2, json!({ "size": [2, 1.2, 2] }))
    }),
    new("make.indoor", "Room without light of the sky", AIR, icons::HOUSE, |cx| {
        plain(cx, ThingKind::Indoor, "", 1.6, json!({ "size": [6, 3.2, 6] }))
    }),
    new("make.pool", "Still water", "Create/Water", icons::WAVES, |cx| {
        plain(cx, ThingKind::Water, "pool", 0.05, json!({ "size": [8, 8] }))
    }),
    new("make.river", "River", "Create/Water", icons::PATH, |cx| run(cx, "Create a river", river)),
    new("make.scatter", "Scatter the chosen models around", "Create", icons::TREE, |cx| {
        run(cx, "Scatter models", scatter)
    }),
    new("make.decal", "Decal on the surface ahead", "Create", icons::STICKER, |cx| {
        run(cx, "Create a decal", |cx| viewport::stick::before(cx, None))
    }),
    new("make.joint", "Joint between the chosen things", PHYSICS, icons::LINK, |cx| run(cx, "Create a joint", joint)),
    new("make.rope", "Rope, between two chosen things or free", PHYSICS, icons::LINE_SEGMENTS, |cx| {
        run(cx, "Create a rope", rope)
    }),
    new("make.cloth", "Cloth out of the chosen model", PHYSICS, icons::FLAG_BANNER, |cx| {
        run(cx, "Create cloth", cloth)
    }),
    new("make.vehicle", "Wheels under the chosen thing", PHYSICS, icons::CAR, |cx| run(cx, "Create wheels", vehicle)),
];

fn plain(cx: &mut Cx, kind: ThingKind, name: &str, up: f32, mut v: Value) {
    let what = if name.is_empty() { kind.key() } else { name };
    run(cx, &format!("Create {what}"), |cx| {
        let at = viewport::ahead(cx) + Vec3::Y * up;
        v["pos"] = round(at, 100.0);
        add(cx, kind, name, v)
    });
}
fn run(cx: &mut Cx, label: &str, f: impl FnOnce(&mut Cx) -> Result<ThingId>) {
    cx.ed.docs.p.begin(label);
    match f(cx) {
        Ok(id) => {
            cx.ed.docs.p.commit();
            cx.ed.select.only(id);
            cx.ed.show.push("inspector".into());
        }
        Err(e) => {
            cx.ed.docs.p.cancel();
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
        }
    }
}
fn add(cx: &mut Cx, kind: ThingKind, name: &str, mut v: Value) -> Result<ThingId> {
    let docs = &mut cx.ed.docs;
    ensure!(kind != ThingKind::Zone || docs.inside.is_none(), "A prefab cannot contain a zone. Leave it first");
    let (file, after) = docs.target(cx.ed.select.primary());
    if !name.is_empty() {
        v["name"] = docs.p.free_name(&file, name).into();
    }
    docs.p.add(&file, kind, v, after)
}
fn river(cx: &mut Cx) -> Result<ThingId> {
    let at = viewport::ahead(cx) + Vec3::Y * 0.1;
    let p = |k: f32| {
        let q = round(at + Vec3::new(k * 6.0, k * -0.15, (k * 2.0).sin() * 1.5), 100.0);
        json!([q[0], q[1], q[2], 3])
    };
    add(cx, ThingKind::Water, "river", json!({ "path": [p(-1.0), p(0.0), p(1.0)], "flow": 1.2 }))
}
fn scatter(cx: &mut Cx) -> Result<ThingId> {
    let mut all: Vec<String> = vec![];
    for i in cx.ed.select.items() {
        let m = model(cx, *i);
        all.extend(m.filter(|m| !m.is_empty() && !all.contains(m)));
    }
    if all.is_empty() {
        all.clone_from(&cx.ed.look.craft.brush.models);
    }
    ensure!(!all.is_empty(), "Select one or more things first: their models are scattered");
    let at = round(viewport::ahead(cx), 10.0);
    add(cx, ThingKind::Scatter, "", json!({ "models": all, "count": 60, "center": [at[0], at[2]], "radius": [0, 8] }))
}
fn model(cx: &Cx, i: Item) -> Option<String> {
    let p = &cx.ed.docs.p;
    let written = || p.get(i, "model").and_then(|m| m.as_str().map(String::from));
    let Some((all, at)) = p.object_at(i) else { return written() };
    p.object_values(&all, at).get("model.name")?.as_str().map(String::from)
}
fn named(cx: &mut Cx, most: usize) -> Result<Vec<(Item, String)>> {
    let old = |i: &Item| i.row.is_none() && cx.ed.docs.p.sort(i.thing).is_some_and(|x| x.key == "entity");
    let of = |i: &&Item| old(i) || objects::is_object(&cx.ed.docs.p, **i);
    let items: Vec<Item> = cx.ed.select.items().iter().rev().filter(of).take(most).copied().collect();
    let p = &mut cx.ed.docs.p;
    let mut name = |i: Item| match objects::is_object(p, i) {
        true => objects::named(p, i).map(|(_, path)| path),
        false => p.part_name(i.thing),
    };
    items.into_iter().map(|i| Ok((i, name(i)?))).collect()
}
fn joint(cx: &mut Cx) -> Result<ThingId> {
    let all = named(cx, 2)?;
    let (_, a) = all.first().context("Select what moves, or first what it hangs from and then what moves")?;
    let mut v = json!({ "kind": "hinge", "a": a, "axis": [0, 1, 0] });
    if let Some((_, b)) = all.get(1) {
        v["b"] = b.as_str().into();
    }
    add(cx, ThingKind::Joint, "joint", v)
}
fn rope(cx: &mut Cx) -> Result<ThingId> {
    let all = named(cx, 2)?;
    let v = match &all[..] {
        [(_, b), (_, a)] => json!({ "a": a, "b": b, "slack": 1.1 }),
        _ => {
            let at = viewport::ahead(cx) + Vec3::Y * 2.0;
            let side = cx.ed.look.proj().cam.right() * 1.5;
            json!({ "from": round(at - side, 100.0), "to": round(at + side, 100.0), "slack": 1.1 })
        }
    };
    let mut v = v;
    let list = cx.ed.docs.list();
    let model = list.iter().filter(|i| i.key == "rope").find_map(|i| cx.ed.docs.p.get(i.id, "model"));
    match model {
        Some(m) => v["model"] = m,
        None => cx.ed.toasts.add(Tone::Info, "Choose a model for the links: without one the rope is invisible"),
    }
    add(cx, ThingKind::Rope, "rope", v)
}
fn cloth(cx: &mut Cx) -> Result<ThingId> {
    let model =
        cx.ed.select.primary().and_then(|i| model(cx, i)).context("Select a thing whose model becomes cloth")?;
    let l = cx.live.as_ref().context("The game is still loading")?;
    let known = l.game.world.borrow().cloths.kinds.contains_key(&model);
    ensure!(known, "'{model}' is not listed in fabrics.toml. Add [{model}] there: it says how heavy and stiff it is");
    let at = viewport::ahead(cx) + Vec3::Y * 2.5;
    let v = json!({ "model": model, "pos": round(at, 100.0), "pin": [{ "edge": "top" }] });
    add(cx, ThingKind::Cloth, "cloth", v)
}
fn vehicle(cx: &mut Cx) -> Result<ThingId> {
    let all = named(cx, 1)?;
    let (i, body) = all.first().context("Select the thing that shall drive")?;
    let p = &mut cx.ed.docs.p;
    if objects::is_object(p, *i) {
        return objects::wheels(p, *i).map(|i| i.thing);
    }
    if p.get(*i, "collider").is_none() {
        p.set(*i, "collider", json!({ "shape": "box", "size": [0.8, 0.4, 1.6], "offset": [0, 0.8, 0] }))?;
    }
    if p.value(*i, "mass").and_then(|m| m.as_f64()).unwrap_or(0.0) <= 0.0 {
        p.set(*i, "mass", json!(400))?;
    }
    let wheel = |x: f32, z: f32| json!({ "at": [x, 0.35, z], "steer": z < 0.0 });
    let v = json!({ "body": body, "wheel": [wheel(-0.8, -1.1), wheel(0.8, -1.1), wheel(-0.8, 1.1), wheel(0.8, 1.1)] });
    add(cx, ThingKind::Vehicle, "vehicle", v)
}
