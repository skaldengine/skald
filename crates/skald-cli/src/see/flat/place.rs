//! `place` in 2D: Stellen auf dem Boden oder an einer freien Stelle der Ebene suchen, bewerten und in die Szene schreiben.
use super::middle;
use crate::{
    commands::Args,
    see::{
        hero::hero,
        name::{find, label, look},
        put::write,
        tell::r1,
    },
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
use serde_json::{Value, json};
use skald_core::world::{Entity, World};
use std::path::Path;

/// Ein Vorschlag
struct Spot {
    pos: Vec2,
    on: String,
    score: f32,
    why: Vec<String>,
}
/// Breite und Höhe dessen, was hingestellt wird, und ob es ein Prefab ist
struct Thing<'a> {
    name: &'a str,
    size: Vec2,
    own: Option<&'a Entity>,
    prefab: bool,
}

pub fn place(w: &World, game: &Path, a: &Args) -> Result<Value> {
    for k in ["against", "facing", "reachable"] {
        ensure!(a.text(k).is_none(), "place: --{k} only works in 3D scenes");
    }
    let what = a.need_text("what")?;
    let t = thing(w, what)?;
    let gravity = w.flat.as_ref().is_some_and(|f| f.desc.canvas.gravity > 0.0);
    let count = a.num("count").unwrap_or(3.0).clamp(1.0, 12.0) as usize;
    let apply = a.num("apply").map(|n| n as usize);
    let all = spots(w, a, &t, gravity, count.max(apply.unwrap_or(1)))?;
    let row = |s: &Spot| {
        json!({"pos": [n(s.pos.x), n(s.pos.y)], "on": s.on, "size": [r1(t.size.x), r1(t.size.y)],
               "score": r1(s.score * 10.0) / 10.0, "why": s.why.join(", ")})
    };
    let mut out = json!({"proposals": all.iter().take(count).map(row).collect::<Vec<_>>()});
    if let Some(k) = apply {
        ensure!(k >= 1, "apply: proposals are counted from 1");
        let s = all.get(k - 1).with_context(|| format!("apply: there are only {} proposals", all.len()))?;
        let pos = s.pos.extend(0.0);
        let (file, text) = match t.own {
            Some(e) => write::shift2(game, w, e, pos)?,
            None => write::add2(game, w, t.name, t.prefab, a.text("name").unwrap_or(""), pos)?,
        };
        out["written"] = json!({"proposal": k, "file": file, "toml": text, "next": "skald change"});
    }
    Ok(out)
}
fn n(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}
fn picture(w: &World, image: &str) -> Option<Vec2> {
    let f = w.flat.as_ref()?;
    let d = f.shelf.get(image).ok()?;
    Some(Vec2::from(d.sheet.size) / d.sheet.texels.unwrap_or(f.desc.canvas.texels))
}
fn thing<'a>(w: &'a World, what: &'a str) -> Result<Thing<'a>> {
    let own = w.find(what).and_then(|i| w.get(i)).or_else(|| find(w, what).filter(|_| what.contains('#')));
    let of = |e: &Entity| middle(e).map(|b| b.1 * 2.0).or_else(|| picture(w, look(e)));
    if let Some(e) = own {
        return Ok(Thing { name: what, size: of(e).unwrap_or(Vec2::ONE), own, prefab: false });
    }
    if let Some(p) = w.scene.prefabs.get(what) {
        let body = p.entity.iter().find_map(|e| e.body.as_ref()).map(|b| Vec2::from(b.size));
        let image = || p.entity.iter().find_map(|e| picture(w, &e.sprite.as_ref()?.image));
        return Ok(Thing { name: what, size: body.or_else(image).unwrap_or(Vec2::ONE), own: None, prefab: true });
    }
    let size = picture(w, what);
    let size = size
        .with_context(|| format!("place: '{what}' is no entity, no prefab of this scene and no picture in sprites/"))?;
    Ok(Thing { name: what, size, own: None, prefab: false })
}
fn spots(w: &World, a: &Args, t: &Thing, gravity: bool, most: usize) -> Result<Vec<Spot>> {
    let find = |key: &str, name: &str| find(w, name).with_context(|| format!("{key}: '{name}' does not exist"));
    let on = a.text("on").filter(|o| !["ground", "floor", "terrain"].contains(o)).map(|o| find("on", o)).transpose()?;
    let beside = a.text("beside").map(|b| b.rsplit_once(':').unwrap_or((b, "any")));
    let side = match beside.map(|b| b.1) {
        None | Some("any") => 0.0,
        Some("left") => -1.0,
        Some("right") => 1.0,
        Some(s) => bail!("beside: '{s}' is no side in 2D, expected left or right"),
    };
    let beside = beside.map(|b| find("beside", b.0)).transpose()?;
    let near = match (a.floats::<3>("near"), a.text("near")) {
        (Ok(Some(p)), _) => Vec2::new(p[0], p[1]),
        (_, Some(n)) if n.split([';', ',']).count() == 2 => {
            let v: Vec<f32> = n.split([';', ',']).filter_map(|v| v.trim().parse().ok()).collect();
            ensure!(v.len() == 2, "near: expected an entity or x;y");
            Vec2::new(v[0], v[1])
        }
        (_, Some(n)) => find("near", n)?.pos.truncate(),
        _ => {
            let first = beside.or(on).or(hero(w, None)?);
            first.map_or(w.cam.target.truncate(), |e| e.pos.truncate())
        }
    };
    let far = a.num("far").unwrap_or(8.0).clamp(0.5, 60.0);
    let gap = a.num("gap").unwrap_or(0.3);
    let own = t.own.map_or(0, |e| e.id);
    let half = t.size * 0.5;
    // Abstand der Mitten, wenn beide Kanten um `gap` auseinanderliegen
    let next = beside.map(|b| middle(b).map_or(0.5, |b| b.1.x) + half.x + gap);
    let (mut out, mut blocked) = (vec![], 0);
    let step = 0.25;
    let n = (far / step) as i32;
    let heights: Vec<i32> = if gravity { vec![0] } else { (-n..=n).collect() };
    for i in -n..=n {
        for j in &heights {
            let from = near + Vec2::new(i as f32, *j as f32) * step;
            let all = if gravity { floors(w, from, far, own) } else { vec![(from, 0)] };
            for (p, under) in all {
                if on.is_some_and(|o| o.id != under) {
                    continue;
                }
                let mid = p + Vec2::new(0.0, half.y + 0.02);
                let free =
                    w.flat.as_ref().is_some_and(|f| f.stage.solids.hit(mid - half + 0.01, mid + half, own).is_none());
                if !free {
                    blocked += 1;
                    continue;
                }
                let mut score = 1.0 - (p - near).length() / (far * 2.0);
                let mut why = vec![];
                if let (Some(b), Some(d)) = (beside, next) {
                    let x = p.x - b.pos.x;
                    if side != 0.0 && x * side <= 0.0 || (x.abs() - d).abs() > 0.5 || (p.y - b.pos.y).abs() > 1.5 {
                        continue;
                    }
                    score += 1.0 - (x.abs() - d).abs();
                    why.push(format!("{:.1} m beside {}", x.abs() - d + gap, label(w, b)));
                }
                if gravity {
                    let edge = |x: f32| w.ray2(Vec2::new(p.x + x, p.y + 0.2), Vec2::NEG_Y, 0.4, own);
                    let (l, r) = (edge(-half.x), edge(half.x));
                    let level = |h: &Option<(Vec2, Vec2, f32, u32)>| h.is_some_and(|h| (h.0.y - p.y).abs() < 0.05);
                    match (level(&l), level(&r)) {
                        (true, true) => why.push("level".into()),
                        _ if l.is_some() && r.is_some() => (score, _) = (score - 0.3, why.push("on a slope".into())),
                        _ => (score, _) = (score - 0.6, why.push("over an edge".into())),
                    }
                }
                if w.within(mid - half, mid + half, None).iter().any(|i| *i != own) {
                    (score, _) = (score - 0.5, why.push("overlaps something".into()));
                }
                let on = w.get(under).map_or(if gravity { "map".into() } else { "floor".into() }, |e| label(w, e));
                out.push(Spot { pos: p, on, score, why });
            }
        }
    }
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut best: Vec<Spot> = vec![];
    for s in out {
        if best.len() < most && best.iter().all(|o| o.pos.distance(s.pos) > t.size.x * 0.8 + 0.2) {
            best.push(s);
        }
    }
    let why =
        if blocked > 0 { format!("{blocked} places are inside something solid") } else { "there is no ground".into() };
    ensure!(!best.is_empty(), "place: no place fits, {why}. Try a larger --far, another side or less");
    Ok(best)
}
/// Jeder Boden unter und über einer Stelle, auf dem man stehen kann
fn floors(w: &World, from: Vec2, far: f32, own: u32) -> Vec<(Vec2, u32)> {
    let mut out = vec![];
    let (mut y, low) = (from.y + far.min(6.0), from.y - far.min(6.0));
    while y > low && out.len() < 6 {
        let Some(h) = w.ray2(Vec2::new(from.x, y), Vec2::NEG_Y, y - low, own) else { break };
        // Steckt der Anfang in etwas Festem, geht es darunter weiter
        if h.2 > 0.05 {
            out.push((h.0, h.3));
        }
        y = h.0.y - 0.5;
    }
    out
}
