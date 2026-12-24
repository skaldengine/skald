//! Der Pinsel verteilt Modelle auf allem, was unter ihm liegt: Pflanzen, Steine, Trümmer. Ein Strich ist ein Schritt.
//! Es entstehen Zeilen eines `[[place]]`, die man auch von Hand schreiben könnte.
use super::{Mouse, near::Near, plane, under};
use crate::{
    dice::Dice,
    editor::Cx,
    pose, theme,
    toast::Tone,
    viewport::{Proj, place_of, shapes::Wire, surface},
};
use anyhow::Result;
use egui::{Key, Painter, Stroke, Ui};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use skald_edit::{Item, ThingId, ThingKind, Value, json};
use std::{collections::HashSet, time::Instant};

/// Gruppe, in der alles Gemalte landet
pub const GROUP: &str = "Painted";
const COLUMNS: &str = "model x y z yaw pitch roll scale variation";

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Set {
    pub models: Vec<String>,
    /// Meter
    pub radius: f32,
    /// Abstand zweier Dinge
    pub gap: f32,
    pub size: [f32; 2],
    /// 0 = steht senkrecht, 1 = lehnt sich ganz an die Fläche
    pub lean: f32,
    /// Zufällig gekippt, höchstens so viele Grad
    pub tilt: f32,
    /// So tief steckt es in der Fläche
    pub sink: f32,
    /// Steiler wird nichts gesetzt
    pub slope: f32,
    /// Figuren stoßen daran
    pub solid: bool,
    pub erase: bool,
    /// Für diese Modelle ist der Abstand schon gewählt
    #[serde(skip)]
    pub fit: Vec<String>,
}
impl Default for Set {
    fn default() -> Self {
        Self {
            models: vec![],
            radius: 2.0,
            gap: 0.8,
            size: [0.8, 1.25],
            lean: 0.3,
            tilt: 4.0,
            sink: 0.02,
            slope: 50.0,
            solid: false,
            erase: false,
            fit: vec![],
        }
    }
}
struct Line {
    erase: bool,
    /// `[[place]]`, in das die Zeilen kommen
    into: Option<ThingId>,
    near: Near,
    /// Was der Strahl nicht treffen soll: Gemaltes steht nicht auf Gemaltem
    skip: HashSet<u32>,
    dice: Dice,
    last: Option<Vec3>,
    count: usize,
    /// Zeilen zum Radieren mit ihrem Ort
    rows: Vec<(Item, Vec3)>,
}
#[derive(Default)]
pub struct Brush {
    line: Option<Line>,
}

impl Brush {
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, m: &Mouse) -> bool {
        let set = cx.ed.look.craft.brush.clone();
        cx.ed.look.hint =
            Some("Drag to paint   Shift erases   Ctrl + wheel changes the size   Escape takes it back".into());
        let hit = m.at.and_then(|at| under(cx, p, at));
        let erase = set.erase != m.mods.shift;
        if let Some(h) = hit {
            ring(g, p, &h, &set, erase);
        }
        self.wheel(ui, cx, m);
        if m.press {
            if set.models.is_empty() && !erase {
                cx.ed
                    .toasts
                    .add(Tone::Info, "Choose models for the brush first, on the left of the picture".to_string());
            } else {
                self.begin(cx, &set, erase);
            }
        }
        let Some(l) = &mut self.line else { return false };
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            cx.ed.docs.p.cancel();
            self.line = None;
            return false;
        }
        let far = |l: &Line, h: &surface::Hit| l.last.is_none_or(|x| x.distance(h.pos) > set.radius * 0.15);
        if m.down
            && let Some(h) = hit.filter(|h| far(l, h))
        {
            l.last = Some(h.pos);
            let r = if l.erase { rub(cx, l, h.pos, set.radius) } else { dab(cx, l, &h, &set) };
            if let Err(e) = r {
                cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
                cx.ed.docs.p.cancel();
                self.line = None;
                return false;
            }
        }
        if m.up || !m.down {
            self.end(cx);
        }
        ui.ctx().request_repaint();
        self.line.is_some()
    }
    fn wheel(&self, ui: &Ui, cx: &mut Cx, m: &Mouse) {
        if m.at.is_none() || !m.mods.command {
            return;
        }
        // Mit Strg macht egui aus dem Rad einen Zoom
        let k = ui.input(|i| i.zoom_delta());
        let r = &mut cx.ed.look.craft.brush.radius;
        *r = (*r * k).clamp(0.1, 60.0);
    }
    fn begin(&mut self, cx: &mut Cx, set: &Set, erase: bool) {
        let mut l = Line {
            erase,
            into: None,
            near: Near::new(set.gap),
            skip: HashSet::new(),
            dice: Dice::new(cx.ed.docs.p.revision()),
            last: None,
            count: 0,
            rows: vec![],
        };
        if let Some(live) = &cx.live {
            for e in live.game.world.borrow().entities.iter().filter(|e| set.models.contains(&e.model)) {
                l.near.add(cx.ed.look.frame.into_axes(e.pos));
                l.skip.insert(e.id);
            }
        }
        if erase {
            l.rows = rows(cx, set);
        }
        cx.ed.docs.p.begin(if erase { "Erase with the brush" } else { "Paint" });
        self.line = Some(l);
    }
    /// Der Strich ist fertig
    pub fn end(&mut self, cx: &mut Cx) {
        let Some(l) = self.line.take() else { return };
        if l.count == 0 { cx.ed.docs.p.cancel() } else { cx.ed.docs.p.commit() }
    }
}
/// Einmal tupfen: einige Orte würfeln und setzen, was passt
fn dab(cx: &mut Cx, l: &mut Line, h: &surface::Hit, set: &Set) -> Result<()> {
    let start = Instant::now();
    let tries = ((set.radius / set.gap.max(0.02)).powi(2) * 1.5).clamp(1.0, 60.0) as usize;
    let (u, v) = plane(h.normal);
    let mut new: Vec<Vec<Value>> = vec![];
    for k in 0..tries {
        let (a, r) = (l.dice.range(0.0, std::f32::consts::TAU), set.radius * l.dice.f().sqrt());
        // Der erste Tupfer trifft die Mitte: Ein Klick setzt immer etwas
        let r = if k == 0 && l.count == 0 { 0.0 } else { r };
        let above = h.pos + (u * a.cos() + v * a.sin()) * r + h.normal * (set.radius + 0.5);
        let on = surface::ray(cx, above, -h.normal, &l.skip).filter(|x| x.dist < 2.0 * set.radius + 1.5);
        let Some(on) = on.filter(|x| x.normal.y >= set.slope.to_radians().cos() - 1e-4 && l.near.free(x.pos)) else {
            continue;
        };
        l.near.add(on.pos);
        new.push(row(&mut l.dice, &on, set));
        // Bei feinen Modellen kostet jeder Strahl, das Bild soll trotzdem fließen
        if start.elapsed().as_millis() > 5 {
            break;
        }
    }
    if new.is_empty() {
        return Ok(());
    }
    let into = match l.into {
        Some(t) => t,
        None => *l.into.insert(home(cx, set)?),
    };
    l.count += new.len();
    cx.ed.docs.p.add_rows(into, None, &new)?;
    Ok(())
}
fn row(d: &mut Dice, on: &surface::Hit, set: &Set) -> Vec<Value> {
    let up = Vec3::Y.lerp(on.normal, set.lean).normalize_or(Vec3::Y);
    let side = Quat::from_rotation_y(d.range(0.0, std::f32::consts::TAU));
    let tilt = Quat::from_rotation_x(d.range(-1.0, 1.0) * set.tilt.to_radians());
    let turn =
        Quat::from_rotation_arc(Vec3::Y, up) * side * tilt * Quat::from_rotation_y(d.range(0.0, std::f32::consts::TAU));
    let size = d.range(set.size[0].min(set.size[1]), set.size[0].max(set.size[1]));
    let r = pose::round(pose::degrees(turn, Vec3::ZERO), 10.0);
    let at = pose::round(on.pos - up * set.sink * size, 1000.0);
    let two = |x: f32| json!((x as f64 * 100.0).round() / 100.0);
    let model = set.models[d.pick(set.models.len())].as_str();
    vec![
        model.into(),
        at[0].clone(),
        at[1].clone(),
        at[2].clone(),
        r[0].clone(),
        r[1].clone(),
        r[2].clone(),
        two(size),
        two(d.f()),
    ]
}
/// Das `[[place]]` für diese Einstellung, neu, wenn es noch keines gibt
fn home(cx: &mut Cx, set: &Set) -> Result<ThingId> {
    let (file, after) = cx.ed.docs.target(cx.ed.select.primary());
    let p = &mut cx.ed.docs.p;
    let fits = |t: &ThingId| {
        p.info(*t).is_some_and(|i| i.key == "place" && i.group == GROUP)
            && p.get(*t, "columns").is_some_and(|c| c == COLUMNS)
            && p.get(*t, "collider").is_some() == set.solid
            // Dort zählte die Höhe vom Boden, gemalt wird mit der in der Welt
            && p.get(*t, "ground").is_none_or(|g| g != true)
    };
    if let Some(t) = p.things(&file).into_iter().find(fits) {
        return Ok(t);
    }
    let mut v = json!({ "columns": COLUMNS });
    if set.solid {
        v["collider"] = json!({ "shape": "mesh" });
    }
    let t = p.add(&file, ThingKind::Place, v, after)?;
    p.set_group(&[t], GROUP)?;
    Ok(t)
}
/// Alle Zeilen, die der Radierer nehmen darf: die Modelle des Pinsels, ohne Auswahl alles Gemalte
fn rows(cx: &mut Cx, set: &Set) -> Vec<(Item, Vec3)> {
    let list = cx.ed.docs.list();
    let p = &cx.ed.docs.p;
    let mut out = vec![];
    for t in list.iter().filter(|t| t.rows > 0) {
        for i in p.rows(t.id).into_iter().map(|r| Item::row(t.id, r)) {
            let ok = match p.value(i, "model") {
                Some(m) if !set.models.is_empty() => m.as_str().is_some_and(|m| set.models.iter().any(|x| x == m)),
                _ => t.group == GROUP,
            };
            if ok && let Some(w) = place_of(cx, i) {
                out.push((i, w.pos));
            }
        }
    }
    out
}
fn rub(cx: &mut Cx, l: &mut Line, at: Vec3, r: f32) -> Result<()> {
    let (gone, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut l.rows).into_iter().partition(|x| x.1.distance(at) < r);
    l.rows = rest;
    if gone.is_empty() {
        return Ok(());
    }
    l.count += gone.len();
    cx.ed.docs.p.delete(&gone.into_iter().map(|g| g.0).collect::<Vec<_>>())
}
fn ring(g: &Painter, p: &Proj, h: &surface::Hit, set: &Set, erase: bool) {
    let (u, v) = plane(h.normal);
    let steep = h.normal.y < set.slope.to_radians().cos() - 1e-4;
    let c = if erase || steep { theme::BAD } else { theme::ACCENT };
    let at = h.pos + h.normal * 0.02;
    for (w, c) in [(3.5, theme::shade(120)), (1.7, c)] {
        let w = Wire { g, p, stroke: Stroke::new(w, c) };
        w.circle(at, u * set.radius, v * set.radius);
        w.line(at, at + h.normal * (set.radius * 0.35).min(1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_row_fits_the_columns() {
        let set = Set { models: vec!["fern".into()], tilt: 0.0, lean: 1.0, sink: 0.0, ..Default::default() };
        let on = surface::Hit { pos: Vec3::new(1.0, 2.0, 3.0), normal: Vec3::X, dist: 1.0 };
        let r = row(&mut Dice::new(1), &on, &set);
        assert_eq!(r.len(), COLUMNS.split(' ').count());
        assert_eq!((r[0].as_str(), r[1].as_f64(), r[3].as_f64()), (Some("fern"), Some(1.0), Some(3.0)));
        // Ganz angelehnt zeigt oben zur Seite
        let a = |k: usize| (r[k].as_f64().unwrap() as f32).to_radians();
        let q = Quat::from_euler(glam::EulerRot::YXZ, a(4), a(5), a(6));
        assert!((q * Vec3::Y).distance(Vec3::X) < 0.01);
    }
}
