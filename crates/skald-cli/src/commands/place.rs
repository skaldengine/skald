//! `place`: ein Ding nach Beziehungen hinstellen statt nach Koordinaten. Mehrere Vorschläge, einer lässt sich schreiben.
use super::{
    Command,
    args::{Args, Kind::*, may, must},
    view::{frame, view},
};
use crate::{
    dev::Dev,
    engine::{Eye, Img},
    see::{
        clear::clear,
        draw, flat,
        hero::hero,
        name::{find, label},
        put::{Facing, On, Side, Spot, Wish, spots, write},
        space::{Shape, Space},
        tell::r1,
        walk::{Walk, Walker},
    },
    session::Session,
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec3;
use serde_json::{Value, json};
use skald_core::{scene::EntityDesc, world::World};
use std::{sync::Arc, time::Duration};

pub const PLACE: Command = Command::new(
    "place",
    "Put a thing somewhere by relations instead of coordinates: on, against, beside, facing, reachable from. \
     Answers with several places that are level, free and visible. --apply 1 writes the first into the scene file.",
    &[
        must("what", Text, "A model (in 2D a prefab or a picture), or the name of an entity of the scene to move it"),
        may("on", Text, "What it stands on: ground (default) or an entity"),
        may("against", Text, "Its back touches this wall, rock or building"),
        may("beside", Text, "Next to this entity, also with a side as seen by it: altar:left, right, front, back"),
        may("facing", Text, "Where its front looks: an entity, camera, or degrees. Default: away from the wall"),
        may("reachable", Text, "This character must be able to walk there, for example hero"),
        may("near", Text, "Centre of the search: an entity or x;y;z. Default: 'beside', 'against', 'on', the hero"),
        may("far", Num, "How far to search from there, metres, default 8"),
        may("gap", Num, "Free space to 'beside', metres, default 0.3"),
        may("scale", Num, "Size of a new thing, default 1"),
        may("name", Text, "Name of a new thing"),
        may("count", Num, "Number of proposals, default 3"),
        may("apply", Num, "Write this proposal into the scene file"),
        may("picture", Bool, "Also show every proposal, cache/dev/place.png"),
    ],
    place,
)
.with_view();

fn place(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    if s.e.game.world.borrow().is_flat() {
        return flat::place::place(&s.e.game.world.borrow(), &s.e.a.game, a);
    }
    let what = a.need_text("what")?;
    let eye = view(&s.e, a)?.unwrap_or(d.eye);
    let count = a.num("count").unwrap_or(3.0).clamp(1.0, 12.0) as usize;
    let apply = a.num("apply").map(|n| n as usize);
    ensure!(apply.is_none_or(|n| n >= 1), "apply: proposals are counted from 1");
    let (all, own, model, shape, scale) = {
        let w = s.e.game.world.borrow();
        let own = w.find(what).and_then(|i| w.get(i)).or_else(|| find(&w, what).filter(|_| what.contains('#')));
        let model = own.map_or(what, |e| e.model.as_str());
        ensure!(own.is_none_or(|e| e.char.is_none()), "place: '{what}' is a character. Set its pos in the scene file");
        ensure!(s.e.a.cook.has_mesh(model), "place: there is neither an entity nor a model called '{what}'");
        let shape = Arc::new(Shape::new(&s.e.a.mesh(model)?)?);
        let scale = own.map_or(Vec3::splat(a.num("scale").unwrap_or(1.0)), |e| e.scale);
        let (id, model) = (own.map_or(0, |e| e.id), model.to_string());
        let all = search(d, s, &w, a, &eye, (shape.clone(), scale, id), count.max(apply.unwrap_or(1)))?;
        (all, id, model, shape, scale)
    };
    let mut out = json!({"proposals": all.iter().take(count).map(|p| row(s, p, &shape, scale)).collect::<Vec<_>>()});
    if a.yes("picture") {
        let mid = all.first().map_or(Vec3::ZERO, |p| p.pos);
        let space = Space::new(&s.e.a, &s.e.game.world.borrow(), &mut d.shelf, mid, 80.0)?;
        let pics = photos(s, &space, &eye, own, &model, scale, &all[..all.len().min(count)])?;
        let p = d.dir.join("place.png");
        Img::sheet(&pics, 3).save(&p)?;
        out["images"] = json!([p]);
    }
    if let Some(k) = apply {
        let p = all.get(k - 1).with_context(|| format!("apply: there are only {} proposals", all.len()))?;
        let (file, text) = written(s, a, own, &model, p, (&shape, scale))?;
        out["written"] = json!({"proposal": k, "file": file, "toml": text, "next": "skald change"});
    }
    Ok(out)
}
/// Beziehungen in Dinge übersetzen und suchen
fn search(
    d: &mut Dev,
    s: &Session,
    w: &World,
    a: &Args,
    eye: &Eye,
    (shape, scale, own): (Arc<Shape>, Vec3, u32),
    n: usize,
) -> Result<Vec<Spot>> {
    let thing = |key: &str, name: &str| find(w, name).with_context(|| format!("{key}: '{name}' does not exist"));
    let on = match a.text("on") {
        None | Some("ground" | "terrain" | "floor") => On::Ground,
        Some(n) => On::Thing(thing("on", n)?.id),
    };
    let against = a.text("against").map(|n| thing("against", n)).transpose()?;
    let beside = a.text("beside").map(|n| -> Result<_> {
        let (n, side) = n.rsplit_once(':').unwrap_or((n, "any"));
        let side = match side {
            "any" => Side::Any,
            "left" => Side::Left,
            "right" => Side::Right,
            "front" => Side::Front,
            "back" => Side::Back,
            _ => bail!("beside: '{side}' is no side, expected left, right, front or back"),
        };
        Ok((thing("beside", n)?, side))
    });
    let beside = beside.transpose()?;
    let facing = match a.text("facing") {
        None => Facing::Free,
        Some("camera") => Facing::Camera,
        Some(t) => match t.parse() {
            Ok(y) => Facing::Yaw(y),
            Err(_) => Facing::Point(thing("facing", t)?.pos),
        },
    };
    let near = match a.floats::<3>("near") {
        Ok(Some(p)) => p.into(),
        _ => match a.text("near") {
            Some(n) => thing("near", n)?.pos,
            None => {
                let on = if let On::Thing(id) = on { w.get(id) } else { None };
                let first = beside.map(|b| b.0).or(against).or(on);
                first.map_or_else(|| hero(w, None).ok().flatten().map_or(w.cam.target, |h| h.pos), |e| e.pos)
            }
        },
    };
    let far = a.num("far").unwrap_or(8.0).clamp(0.5, 60.0);
    let walk = a.text("reachable").map(|n| thing("reachable", n)).transpose()?.map(|e| {
        let who = e.char.as_ref().map_or_else(Walker::default, |c| Walker::of(e.id, c, e.scale.x));
        Walk::new(w, who, e.pos, (e.pos.distance(near) + far + 6.0).min(80.0))
    });
    let mut cam = w.cam;
    (cam.pos, cam.target) = (eye.pos.unwrap_or(cam.pos), eye.target.unwrap_or(cam.target));
    cam.fov = eye.fov.unwrap_or(cam.fov);
    let reach = far + shape.max.distance(shape.min) * scale.max_element() + 30.0;
    let space = Space::new(&s.e.a, w, &mut d.shelf, near, reach.max(cam.pos.distance(near) + 5.0))?;
    let q = Wish {
        w,
        space: &space,
        shape,
        scale,
        own,
        on,
        against: against.map(|e| e.id),
        beside: beside.map(|b| (b.0.id, b.1)),
        facing,
        gap: a.num("gap").unwrap_or(0.3),
        walk,
        near,
        far,
        cam,
    };
    spots(&q, n).map_err(|why| anyhow::anyhow!("place: no place fits, {why}. Try a larger --far, another side or less"))
}
fn row(s: &Session, p: &Spot, shape: &Shape, scale: Vec3) -> Value {
    let w = s.e.game.world.borrow();
    let on = w.get(p.on).map_or_else(|| "ground".into(), |e| label(&w, e));
    let size = ((shape.max - shape.min) * scale).to_array().map(r1);
    json!({"pos": write::list(p.pos), "yaw": p.yaw.round(), "on": on, "size": size, "score": r1(p.score * 10.0) / 10.0,
           "why": p.why.join(", ")})
}
/// Rückgabe: Datei und was darin steht
fn written(s: &Session, a: &Args, own: u32, model: &str, p: &Spot, size: (&Shape, Vec3)) -> Result<(String, String)> {
    let w = s.e.game.world.borrow();
    let game = &s.e.a.game;
    if let Some(e) = w.get(own) {
        return write::shift(game, &w, e, p.pos, p.yaw.round());
    }
    let (shape, scale) = size;
    let name = a.text("name").unwrap_or("");
    ensure!(name.is_empty() || w.find(name).is_none(), "name: '{name}' is already used in this scene");
    let solid = ((shape.max - shape.min) * 0.5, shape.max.midpoint(shape.min));
    let ground = p.on == 0 && w.height.is_some();
    write::add(game, &w, &write::New { name, model, pos: p.pos, yaw: p.yaw.round(), scale, ground, solid })
}
/// Jeden Vorschlag zeigen: aus der gemerkten Ansicht, sonst aus der Nähe. Danach ist alles wie vorher.
fn photos(
    s: &mut Session,
    space: &Space,
    eye: &Eye,
    own: u32,
    model: &str,
    scale: Vec3,
    all: &[Spot],
) -> Result<Vec<Img>> {
    let evals = s.e.game.replay.evals.clone();
    let start = s.e.game.replay.frames.len();
    let id = if own == 0 {
        ensure!(
            s.e.r.res.mesh_ids.contains_key(model),
            "place: no picture, because this scene does not load the model '{model}' yet. Write it with --apply 1"
        );
        let d = EntityDesc { model: model.into(), ..Default::default() };
        s.e.game.world.borrow_mut().spawn(&d)?
    } else {
        own
    };
    let mut pics = vec![];
    for (i, p) in all.iter().enumerate() {
        if let Some(e) = s.e.game.world.borrow_mut().get_mut(id) {
            (e.pos, e.scale) = (p.pos, scale);
            e.rot = glam::Quat::from_rotation_y(p.yaw.to_radians());
            e.prev = e.xform();
        }
        let eye = if eye.free() { *eye } else { clear(space, frame(&s.e, &format!("#{id}"), 3.0)?, id) };
        let mut img = s.e.settle(&eye, 16, true)?.half(2);
        draw::tag(&mut img, 0, 0, 5, &(i + 1).to_string(), [255, 220, 90]);
        pics.push(img);
    }
    s.e.game.replay.evals = evals;
    let g = s.e.game.resimulate(&s.e.a, start, Duration::from_secs(60))?;
    s.e.replace(g)?;
    Ok(pics)
}
