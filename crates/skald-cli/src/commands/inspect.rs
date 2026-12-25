//! `inspect`: Fehler suchen, die man im Bild leicht übersieht. Jeder Befund nennt Ding, Zahl, Grenze und Abhilfe.
use super::{
    Command,
    args::{Args, Kind::*, may},
    view::{frame, view},
};
use crate::{
    dev::Dev,
    engine::{Engine, Eye, idle},
    see::{
        clear::clear,
        find::{Finding, Ground, KINDS, accept, cross, feet::Feet, floor, light, noise, plane, reach, sheet, stand},
        find::{surface, void},
        flat::{faults, tiles},
        hero::hero,
        name::{label, look, named},
        put::write::Lines,
        scan::Scan,
        space::Space,
        walk::{Walk, Walker},
    },
    session::Session,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_core::world::World;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

pub const INSPECT: Command = Command::new(
    "inspect",
    "Find mistakes in the scene and in the picture: floating, sunk, doubled, overlapping or unreachable things, \
     surfaces in the same plane, holes, missing colliders, sliding feet, black or burnt areas, a hero without \
     contrast, noise, flicker, repeated or coarse textures. Each with a number, its limit and a fix.",
    &[
        may("only", List, "Only these kinds, for example floats,z_fighting. 'inspect --only list' prints all kinds"),
        may("radius", Num, "Check things up to this far from the camera, metres, default 60"),
        may("hero", Text, "The character the scene is about, default: held, hero, player or who the camera follows"),
        may("reach", List, "Also report these things if the hero cannot walk there"),
        may("seconds", Num, "Let the game run this long to look for sliding feet, then rewind, default 0"),
        may("move", Text, "Stick while it runs, x;y, for example 0;1 for forwards"),
        may("picture", Bool, "Also save a sheet with one small picture per finding, cache/dev/inspect.png"),
        may("accepted", Bool, "Also list what [[accept]] in the scene file allows"),
        may("most", Num, "Longest list of findings, default 20"),
    ],
    inspect,
)
.with_view();

fn inspect(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let only = a.list("only");
    if only.iter().any(|k| k == "list") {
        return Ok(json!({"kinds": KINDS.iter().map(|(k, t)| format!("{k}: {t}")).collect::<Vec<_>>()}));
    }
    for k in &only {
        let all = KINDS.map(|k| k.0).join(", ");
        ensure!(KINDS.iter().any(|x| x.0 == k), "only: '{k}' is unknown. Available: {all}");
    }
    let eye = view(&s.e, a)?.unwrap_or(d.eye);
    let feet = a.num("seconds").filter(|t| *t > 0.0).map(|t| watch(s, t, a.floats("move")?)).transpose()?;
    let scan = Scan::new(&mut s.e, &eye, 32)?;
    let flat = s.e.game.world.borrow().is_flat();
    // In 2D ist jedes Bild desselben Moments gleich, da rauscht nichts
    let calm = if flat { None } else { Some(noise::frames(&mut s.e, &eye)?) };
    let (mut all, checked) = if flat { plane2(&s.e, &scan, a)? } else { search(d, &s.e, &scan, a)? };
    if let Some(calm) = calm {
        let w = s.e.game.world.borrow();
        let space = Space::new(&s.e.a, &w, &mut d.shelf, scan.seen.cam, 0.0)?;
        all.extend(noise::noise(&Ground { w: &w, space: &space, moving: &s.e.moving.1 }, &scan, &calm));
        all.extend(feet.iter().flat_map(|f| f.findings(&w)));
    }
    name_by_path(&s.e.game.world.borrow(), &mut all);
    all.retain(|f| only.is_empty() || only.iter().any(|k| k == f.kind));
    all.sort_by(|a, b| {
        a.rank().cmp(&b.rank()).then((b.value / b.limit.max(1e-6)).total_cmp(&(a.value / a.limit.max(1e-6))))
    });
    let (all, ok) = accept::split(&s.e.game.world.borrow(), all)?;
    let total = all.len();
    let mut rows = together(&s.e, all);
    let more = rows.split_off(rows.len().min(a.num("most").unwrap_or(20.0) as usize));
    let list: Vec<Value> = {
        let w = s.e.game.world.borrow();
        let lines = Lines::new(&s.e.a.game, &w.scene_name);
        rows.iter().map(|(f, n)| row(f, *n, &w, &lines)).collect()
    };
    let mut out = json!({
        "findings": list, "count": total, "accepted": ok.len(),
        "checked": checked,
    });
    if !more.is_empty() {
        out["not_listed"] = more.iter().map(|m| format!("{} {}", m.0.kind, m.0.id)).take(30).collect();
    }
    if a.yes("accepted") {
        out["accepted"] = ok.iter().map(|f| json!({"kind": f.kind, "id": f.id})).collect();
    }
    if a.yes("picture") && !rows.is_empty() {
        let p = d.dir.join("inspect.png");
        let list: Vec<Finding> = rows.into_iter().map(|r| r.0).collect();
        let space = Space::new(&s.e.a, &s.e.game.world.borrow(), &mut d.shelf, scan.seen.cam, 60.0)?;
        sheet::sheet(&mut s.e, &scan, &list, |e, f| close(e, f).map(|eye| clear(&space, eye, f.thing)))?.save(&p)?;
        out["images"] = json!([p]);
    }
    Ok(out)
}
/// Alles, was Welt und Bild ohne weitere Aufnahmen hergeben. Dazu, wie viel geprüft wurde
fn search(d: &mut Dev, e: &Engine, scan: &Scan, a: &Args) -> Result<(Vec<Finding>, Value)> {
    /// So weit läuft der Held die Umgebung ab
    const WALK: f32 = 60.0;
    let w = e.game.world.borrow();
    let far = a.num("radius").unwrap_or(60.0);
    let space = Space::new(&e.a, &w, &mut d.shelf, scan.seen.cam, far)?;
    let g = Ground { w: &w, space: &space, moving: &e.moving.1 };
    let hero = hero(&w, a.text("hero"))?;
    let mut all = stand::floats(&g);
    all.extend(stand::sunk(&g));
    all.extend(stand::figures(&g));
    all.extend(cross::doubled(&g));
    all.extend(cross::overlaps(&g));
    // Doppelte Dinge haben jede Fläche gemeinsam, das ist kein zweiter Fehler
    let twins: Vec<u32> = all.iter().filter(|f| f.kind == "doubled").map(|f| f.thing).collect();
    all.extend(plane::z_fighting(&g).into_iter().filter(|f| !twins.contains(&f.thing)));
    let mut area = Value::Null;
    if let Some((h, c)) = hero.and_then(|h| Some((h, h.char.as_ref()?))) {
        let walk = Walk::new(&w, Walker::of(h.id, c, h.scale.x), h.pos, WALK);
        all.extend(reach::unreachable(&g, &walk, h.id, &a.list("reach"))?);
        // Weiter weg als `far` fehlen die Oberflächen
        if h.pos.distance(scan.seen.cam) + WALK * 0.5 < far {
            all.extend(floor::floor(&g, &walk, WALK * 0.5));
        }
        area = walk.area().round().into();
    }
    // Was im Bild ist, ist nicht vergraben: Ein Loch in der Hülle darüber hat den Strahl getäuscht
    all.retain(|f| f.kind != "buried" || !scan.things.contains_key(&f.thing));
    all.extend(light::light(&g, scan, hero));
    all.extend(void::holes(&g, scan, &d.mats));
    all.extend(surface::surface(&g, scan, &d.mats, |set| d.shelf.edge(&e.a, set)));
    let hero = hero.map(|h| label(&w, h));
    Ok((all, json!({"things": space.bodies.len(), "visible": scan.things.len(), "hero": hero, "walkable_m2": area})))
}
fn name_by_path(w: &World, all: &mut [Finding]) {
    for f in all {
        if let Some(e) = w.get(f.thing) {
            f.id = label(w, e);
        }
    }
}
/// Dasselbe für eine 2D-Szene
fn plane2(e: &Engine, scan: &Scan, a: &Args) -> Result<(Vec<Finding>, Value)> {
    let w = e.game.world.borrow();
    let space = Space::empty();
    let g = Ground { w: &w, space: &space, moving: &e.moving.1 };
    let hero = hero(&w, a.text("hero"))?;
    let mut all = faults::faults(&w, |id| !e.moving.1.contains(&id));
    all.extend(tiles::tiles(&w));
    all.extend(light::light(&g, scan, hero));
    for f in &mut all {
        f.fix = f.fix.replace("ambient light or exposure in [env]", "ambient in [canvas]");
        f.fix = f.fix.replace("'sky' or exposure in [env]", "ambient or look.exposure in [canvas]");
    }
    let hero = hero.map(|h| label(&w, h));
    let maps = w.flat.as_ref().map_or(0, |f| f.stage.maps.len());
    Ok((all, json!({"things": w.entities.len(), "maps": maps, "visible": scan.things.len(), "hero": hero})))
}
/// Das Spiel laufen lassen, die Füße beobachten, dann zurück
fn watch(s: &mut Session, seconds: f32, stick: Option<[f32; 2]>) -> Result<Feet> {
    let start = s.e.game.replay.frames.len();
    let evals = s.e.game.replay.evals.clone();
    let (mut feet, mut moving) = (Feet::default(), BTreeSet::new());
    let mut input = idle();
    if let Some([x, y]) = stick {
        input.mv = [x, y].into();
    }
    for _ in 0..(seconds * 60.0) as u32 {
        s.e.tick(input.clone())?;
        feet.watch(&s.e.game.world.borrow());
        moving.extend(s.e.in_motion());
    }
    s.e.game.replay.evals = evals;
    let g = s.e.game.resimulate(&s.e.a, start, Duration::from_secs(60))?;
    s.e.replace(g)?;
    // Wer sich in dieser Zeit bewegt hat, darf auch gerade stillstehen
    moving.extend(s.e.in_motion());
    s.e.moving = (s.e.game.world.borrow().time, moving);
    Ok(feet)
}
/// Gleiche Befunde an Dingen desselben Modells stehen in einer Zeile: der schlimmste und wie viele es sind
fn together(e: &Engine, all: Vec<Finding>) -> Vec<(Finding, usize)> {
    let w = e.game.world.borrow();
    let mut out: Vec<(Finding, usize)> = vec![];
    let mut at = BTreeMap::new();
    for f in all {
        let model = w.get(f.thing).filter(|e| !named(e)).map(|e| look(e).to_string());
        let Some(m) = model else {
            out.push((f, 1));
            continue;
        };
        // Vergrabenes ist überall dasselbe, da genügt eine Zeile für alles
        let m = if f.kind == "buried" { String::new() } else { m };
        match at.entry((f.kind, m)) {
            std::collections::btree_map::Entry::Occupied(k) => {
                let k: &usize = k.get();
                out[*k].1 += 1;
            }
            std::collections::btree_map::Entry::Vacant(k) => {
                k.insert(out.len());
                out.push((f, 1));
            }
        }
    }
    out
}
fn row(f: &Finding, n: usize, w: &World, lines: &Lines) -> Value {
    let mut j = f.json();
    if let Some(at) = w.get(f.thing).and_then(|e| lines.of(e)) {
        j["file"] = at.into();
    }
    if n > 1 {
        let what = if f.kind == "buried" { "more things" } else { "more like it" };
        j["also"] = format!("{} {what}", n - 1).into();
    }
    j
}
/// Ansicht, die ein Ding ins Bild setzt
fn close(e: &Engine, f: &Finding) -> Option<Eye> {
    if f.thing != 0 {
        return frame(e, &f.id, 2.2).ok();
    }
    let p = f.pos?;
    Some(Eye { pos: Some(p + glam::Vec3::new(3.0, 3.0, 4.0)), target: Some(p), fov: Some(45.0), debug: 0 })
}
