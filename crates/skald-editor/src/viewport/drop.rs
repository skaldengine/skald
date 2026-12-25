//! Etwas aus der Bibliothek ins Bild ziehen: Es steht schon beim Ziehen in voller Grafik auf der Fläche unter der Maus.
use super::{
    Proj,
    gizmo::{on_plane, step},
    stick::{Stick, sticks},
    surface,
};
use crate::{
    asset::{Asset, AssetKind},
    editor::Cx,
    theme,
    toast::Tone,
};
use anyhow::Result;
use egui::{Align2, DragAndDrop, FontId, Pos2, Response, Stroke, Ui};
use glam::{Quat, Vec3};
use skald_edit::{Item, ThingId, ThingKind, Value, json};
use std::collections::HashSet;

#[derive(Default)]
pub struct Drop {
    /// Steht zur Probe in der Welt, der Schritt ist noch offen
    ghost: Option<(Asset, ThingId)>,
    /// Es ist schon in der Welt und steht bei `at`. Vorher steht es am Nullpunkt
    shown: bool,
    at: Vec3,
    up: Vec3,
    stick: Stick,
}
impl Drop {
    /// Rückgabe: Gerade wird etwas hereingezogen
    pub fn ui(&mut self, ui: &Ui, cx: &mut Cx, p: &Proj, r: &Response) -> bool {
        let load = DragAndDrop::payload::<Asset>(ui.ctx());
        let mouse = ui.ctx().pointer_latest_pos().filter(|m| r.rect.contains(*m));
        let (Some(asset), Some(m)) = (load, mouse) else {
            self.leave(cx);
            self.stick.leave(cx);
            return false;
        };
        let done = ui.input(|i| i.pointer.any_released());
        let mods = ui.input(|i| i.modifiers);
        if asset.kind == AssetKind::Material {
            self.leave(cx);
            if sticks(cx, &asset.name) {
                self.stick.hold(cx, p, m, &asset.name, done);
                ui.ctx().request_repaint();
            } else {
                paint(ui, cx, &asset, m, done);
            }
            return true;
        }
        if !asset.kind.stands() {
            if done {
                cx.ed.toasts.add(Tone::Info, format!("{} cannot stand in the scene by themselves", asset.kind.title()));
            }
            return true;
        }
        if let Err(t) = fits(cx, &asset) {
            if done {
                cx.ed.toasts.add(Tone::Info, t);
            }
            return true;
        }
        self.hold(cx, p, m, &asset, mods);
        ui.ctx().request_repaint();
        if done {
            self.put(cx);
        }
        true
    }
    fn hold(&mut self, cx: &mut Cx, p: &Proj, m: Pos2, a: &Asset, mods: egui::Modifiers) {
        if self.ghost.as_ref().is_none_or(|g| g.0 != *a) {
            self.leave(cx);
            cx.ed.docs.p.begin(&format!("Place {}", a.name));
            match create(cx, a) {
                Ok(id) => self.ghost = Some((a.clone(), id)),
                Err(e) => {
                    cx.ed.docs.p.cancel();
                    log::error!("{e:#}");
                    return;
                }
            }
        }
        let id = self.ghost.as_ref().unwrap().1;
        let ids = cx.ed.docs.map.ids(id.into());
        let own: HashSet<u32> = ids.iter().copied().collect();
        let (o, d) = p.ray(m);
        let Some(h) = surface::ray(cx, o, d, &own) else { return };
        let old = self.at;
        (self.at, self.up) = (h.pos, h.normal);
        if cx.ed.prefs.snap != mods.command {
            let s = cx.ed.prefs.snap_move;
            self.at = match cx.ed.look.flat {
                true => Vec3::new(step(self.at.x, s), step(self.at.y, s), self.at.z),
                false => on_plane(h.pos, h.normal, s),
            };
        }
        let Some(l) = &cx.live else { return };
        let mut w = l.game.world.borrow_mut();
        // Teile eines Prefabs wandern gemeinsam
        let f = cx.ed.look.frame;
        let by = f.out(self.at) - f.out(if self.shown { old } else { Vec3::ZERO });
        self.shown = !own.is_empty();
        let turns = matches!(a.kind, AssetKind::Model | AssetKind::Effect);
        for id in own {
            if let Some(e) = w.get_mut(id) {
                e.pos += by;
                if mods.shift && turns {
                    e.rot = f.turn_out(Quat::from_rotation_arc(Vec3::Y, self.up));
                } else if turns {
                    (e.rot, self.up) = (f.turn_out(Quat::IDENTITY), Vec3::Y);
                }
            }
        }
    }
    fn put(&mut self, cx: &mut Cx) {
        let Some((a, id)) = self.ghost.take() else { return };
        self.shown = false;
        let turn = Quat::from_rotation_arc(Vec3::Y, self.up);
        let at = spot(cx, self.at);
        let p = &mut cx.ed.docs.p;
        let mut set = || -> Result<()> {
            p.set(id, "pos", at.clone())?;
            if matches!(a.kind, AssetKind::Model | AssetKind::Effect) && self.up.y < 0.9999 {
                p.set(id, "rot", crate::pose::round(crate::pose::degrees(turn, Vec3::ZERO), 100.0))?;
            }
            Ok(())
        };
        match set() {
            Ok(()) => {
                p.commit();
                cx.ed.select.only(id);
            }
            Err(e) => {
                p.cancel();
                log::error!("{e:#}");
            }
        }
        self.at = Vec3::ZERO;
    }
    fn leave(&mut self, cx: &mut Cx) {
        if self.ghost.take().is_some() {
            cx.ed.docs.p.cancel();
            self.shown = false;
            self.at = Vec3::ZERO;
        }
    }
}
/// Fläche, auf die die Kamera blickt, sonst sechs Meter vor ihr
pub fn ahead(cx: &Cx) -> Vec3 {
    let p = cx.ed.look.proj();
    let (o, d) = p.ray(p.rect.center());
    facing(cx).map_or(o + d * 6.0, |h| h.pos)
}
/// Die Fläche, auf die sie blickt, wenn sie nah genug ist
pub(super) fn facing(cx: &Cx) -> Option<surface::Hit> {
    let p = cx.ed.look.proj();
    let (o, d) = p.ray(p.rect.center());
    surface::ray(cx, o, d, &HashSet::new()).filter(|h| h.dist < 60.0)
}
/// Dorthin stellen, wohin die Kamera blickt
pub fn place(cx: &mut Cx, a: &Asset) {
    if let Err(t) = fits(cx, a) {
        cx.ed.toasts.add(Tone::Info, t);
        return;
    }
    let at = spot(cx, ahead(cx));
    cx.ed.docs.p.begin(&format!("Place {}", a.name));
    let r = create(cx, a).and_then(|id| {
        cx.ed.docs.p.set(id, "pos", at)?;
        Ok(id)
    });
    match r {
        Ok(id) => {
            cx.ed.docs.p.commit();
            cx.ed.select.only(id);
        }
        Err(e) => {
            cx.ed.docs.p.cancel();
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
        }
    }
}
/// Ein Bild steht nur in 2D. Sonst kommt zurück, warum es hier nicht geht
fn fits(cx: &Cx, a: &Asset) -> Result<(), String> {
    if a.kind == AssetKind::Sprite && !cx.ed.look.flat {
        return Err("Sprites stand in 2D scenes, those with a [canvas]. This scene is 3D".into());
    }
    Ok(())
}
/// Wie es im Text steht: in 2D zwei Zahlen
fn spot(cx: &Cx, at: Vec3) -> Value {
    let v = crate::pose::round(at, 1000.0);
    if cx.ed.look.flat { json!([v[0], v[1]]) } else { v }
}
/// Neues Ding am Nullpunkt
fn create(cx: &mut Cx, a: &Asset) -> Result<ThingId> {
    let pos = spot(cx, Vec3::ZERO);
    if cx.ed.has_objects() {
        let file = cx.ed.stage_file();
        return crate::edits::objects::from_asset(&mut cx.ed.docs.p, &file, None, a, pos).map(|i| i.thing);
    }
    let docs = &mut cx.ed.docs;
    let (file, after) = docs.target(cx.ed.select.primary());
    let (kind, key) = match a.kind {
        AssetKind::Prefab => (ThingKind::Prefab, "prefab"),
        AssetKind::Character => (ThingKind::Entity, "character"),
        AssetKind::Effect => (ThingKind::Entity, "effect"),
        AssetKind::Sprite => (ThingKind::Entity, "sprite"),
        _ => (ThingKind::Entity, "model"),
    };
    let mut v = json!({ "pos": pos });
    // Als Tabelle, damit seine Felder gleich im Inspektor stehen
    v[key] = if a.kind == AssetKind::Effect { json!({ "name": a.name }) } else { a.name.as_str().into() };
    if a.kind == AssetKind::Character {
        v["name"] = docs.p.free_name(&file, &a.name).into();
    }
    docs.p.add(&file, kind, v, after)
}
/// Material auf das Ding unter der Maus
fn paint(ui: &Ui, cx: &mut Cx, a: &Asset, m: Pos2, done: bool) {
    let g = ui.painter();
    let target = cx.ed.select.hover;
    let text = match target {
        Some(i) => format!("{} on {}", a.name, cx.ed.docs.name(i)),
        None => format!("{}: drop it on a thing", a.name),
    };
    label(g, m + egui::vec2(18.0, 18.0), &text);
    let Some(i) = target.filter(|_| done) else { return };
    if let Err(e) = put_on(cx, i, &a.name) {
        cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
    }
}
/// Alle Materialien des Modells gegen dieses tauschen
pub fn put_on(cx: &mut Cx, i: Item, name: &str) -> Result<()> {
    let ids = cx.ed.docs.map.ids(i);
    let mut from = vec![];
    if let Some(l) = &cx.live {
        let w = l.game.world.borrow();
        let models = ids.iter().filter_map(|id| w.get(*id)).filter_map(|e| l.a.models.get(&e.model));
        from.extend(models.flat_map(|m| m.materials.iter().cloned()));
        from.sort();
        from.dedup();
    }
    anyhow::ensure!(!from.is_empty(), "This has no model whose materials could be replaced");
    let label = format!("Paint {} with {name}", cx.ed.docs.name(i));
    cx.ed.docs.p.transact(&label, |p| {
        for f in &from {
            let v = if f == name { None } else { Some(json!(name)) };
            let path = format!("paint.{f}");
            match v {
                Some(v) => p.set(i.thing, &path, v)?,
                None => p.unset(i.thing, &path)?,
            }
        }
        Ok(())
    })
}
/// Schild neben der Maus
pub fn label(g: &egui::Painter, at: Pos2, text: &str) {
    let job = g.layout_no_wrap(text.into(), FontId::proportional(12.5), theme::BRIGHT);
    let r = Align2::LEFT_TOP.anchor_size(at, job.size() + egui::vec2(16.0, 8.0));
    g.rect(r, 5.0, theme::POPUP, Stroke::new(1.0, theme::EDGE), egui::StrokeKind::Inside);
    g.galley(r.min + egui::vec2(8.0, 4.0), job, theme::BRIGHT);
}
