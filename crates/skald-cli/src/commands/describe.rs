//! `describe`: das Bild in Worten, gemessen und nicht geraten. Kostet einen Agenten weniger als das Bild selbst.
use super::{
    Command,
    args::{Args, Kind::*, may},
    cost,
    view::view,
};
use crate::{
    dev::Dev,
    see::{
        around::{FAR, around, yaw_of},
        flat,
        hero::hero,
        name::{find, label},
        scan::Scan,
        space::Space,
        tell,
    },
    session::Session,
};
use anyhow::Result;
use glam::Vec2;
use serde_json::{Value, json};
use skald_core::world::{Entity, World};

pub const DESCRIBE: Command = Command::new(
    "describe",
    "The picture in words, measured, not guessed: what is visible with its share, place, distance, light, contrast \
     and what hides it; then the surroundings: ways, empty places, things nearby, lamps.",
    &[
        may("budget", Num, "Longest answer in tokens, default 500. The least important is left out first"),
        may("around", Text, "Describe the surroundings of this entity, default: 'at', else the hero, else the camera"),
        may("only", Text, "Only 'visible' or only 'around'"),
        may("full", Bool, "Every row as an object with named fields, for programs. Longer"),
        may("picture", Bool, "Also save the picture, cache/dev/describe.png"),
        may("frames", Num, "Frames for the picture to settle, default 12"),
    ],
    describe,
)
.with_view();

fn describe(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let eye = view(&s.e, a)?.unwrap_or(d.eye);
    let only = a.text("only");
    anyhow::ensure!(only.is_none_or(|o| ["visible", "around"].contains(&o)), "only: expected visible or around");
    let scan = Scan::new(&mut s.e, &eye, a.num("frames").unwrap_or(12.0) as u32)?;
    let w = s.e.game.world.borrow();
    let target = eye.target.unwrap_or(w.cam.target);
    let me = match a.text("around").or(a.text("at").map(|t| t.split(':').next().unwrap())) {
        Some(n) => find(&w, n),
        None => hero(&w, None)?.filter(|h| h.pos.distance(target) < FAR),
    };
    if w.is_flat() {
        return flat(d, a, &scan, &w, me, target.truncate());
    }
    let far = scan.seen.depth.iter().filter(|d| d.is_finite()).fold(FAR, |a, b| a.max(*b)) + 5.0;
    let space = Space::new(&s.e.a, &w, &mut d.shelf, scan.seen.cam, far.min(400.0))?;
    let mut out = json!({
        "scene": w.scene_name, "time": (w.time as f64 * 100.0).round() / 100.0, "sky_percent": tell::percent(scan.sky()), "picture": tell::tone(&scan),
        "camera": {"pos": scan.seen.cam.to_array().map(tell::r1), "target": target.to_array().map(tell::r1)},
    });
    // Das Spiel blendet gerade ab: Beschrieben wird trotzdem die Szene
    if eye.pos.is_none() && w.fade < 0.99 {
        out["fade"] = tell::r1(w.fade).into();
    }
    if let Some(e) = me {
        out["looking_at"] = label(&w, e).into();
    }
    if only != Some("visible") {
        let v = w.view(&s.e.r.res.mesh_ids, &s.e.slots.map);
        out["around"] = around(&w, &space, &v, me, me.map_or(target, |e| e.pos), yaw_of(scan.ahead)).into();
    }
    if only != Some("around") {
        let hidden = tell::covered(&scan, &space, &w);
        out["visible"] = tell::visible(&scan, &space, &w).into();
        out["hidden"] = hidden.into();
    }
    tell::whole(&mut out);
    if !a.yes("full")
        && let Some(o) = out.as_object_mut()
    {
        tell::shorten(o);
    }
    if a.yes("picture") {
        let p = d.dir.join("describe.png");
        scan.img.save(&p)?;
        out["images"] = json!([p]);
    }
    fit(&mut out, a.num("budget").unwrap_or(500.0) as usize);
    Ok(out)
}
/// Eine 2D-Szene. Entfernungen zählen ab der Mitte des Bildes
fn flat(d: &Dev, a: &Args, scan: &Scan, w: &World, me: Option<&Entity>, target: Vec2) -> Result<Value> {
    let only = a.text("only");
    let mut out = json!({
        "scene": w.scene_name, "time": (w.time as f64 * 100.0).round() / 100.0, "background_percent": tell::percent(scan.sky()),
        "picture": tell::tone(scan), "camera": {"at": target.to_array().map(tell::r1), "height": tell::r1(scan.high())},
    });
    if only != Some("visible") {
        out["around"] = flat::around::around(w, me, me.map_or(target, |e| e.pos.truncate())).into();
    }
    if only != Some("around") {
        out["visible"] = tell::visible(scan, &Space::empty(), w).into();
    }
    tell::whole(&mut out);
    if !a.yes("full")
        && let Some(o) = out.as_object_mut()
    {
        tell::shorten(o);
    }
    if a.yes("picture") {
        let p = d.dir.join("describe.png");
        scan.img.save(&p)?;
        out["images"] = json!([p]);
    }
    fit(&mut out, a.num("budget").unwrap_or(500.0) as usize);
    Ok(out)
}
/// Kürzen, bis die Antwort in ihr Budget passt: reihum die unwichtigste Zeile der längsten Liste
fn fit(v: &mut Value, budget: usize) {
    const LISTS: [(&str, usize); 4] = [("/visible", 3), ("/around/near", 2), ("/hidden", 1), ("/around/empty", 1)];
    let mut cut = 0;
    while cost::text(v) + 12 > budget {
        let size = |v: &Value, p: &str| v.pointer(p).and_then(|l| l.as_array()).map_or(0, |l| l.len());
        let long = LISTS.iter().filter(|(p, least)| size(v, p) > *least).max_by_key(|(p, _)| {
            // Sichtbares zählt doppelt so viel wie der Rest
            if *p == "/visible" { size(v, p) } else { size(v, p) * 2 }
        });
        let Some((p, _)) = long else { break };
        v.pointer_mut(p).and_then(|l| l.as_array_mut()).map(|l| l.pop());
        cut += 1;
    }
    if cut > 0 {
        v["left_out"] = cut.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_answers_shrink_to_their_budget() {
        let row = json!({"id": "a_thing_with_a_name", "percent": 1.0, "at": "left, top"});
        let mut v = json!({"visible": vec![row.clone(); 90], "around": {"near": vec![row; 20]}});
        fit(&mut v, 300);
        assert!(cost::text(&v) < 300 && v["visible"].as_array().unwrap().len() > 5, "{v}");
        assert!(v["left_out"].as_u64().unwrap() > 50);
    }
}
