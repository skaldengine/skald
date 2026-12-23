//! Aufkleber setzen: Ein Material mit `decal = { … }` liegt schon beim Ziehen auf der Fläche unter der Maus.
use super::{Proj, drop, surface};
use crate::{editor::Cx, pose::round, toast::Tone};
use anyhow::{Context, Result};
use egui::Pos2;
use glam::Vec3;
use skald_edit::{ThingId, ThingKind, json};
use std::collections::HashSet;

#[derive(Default)]
pub struct Stick {
    /// Liegt zur Probe da, der Schritt ist noch offen
    open: Option<(ThingId, Pos2)>,
}
impl Stick {
    pub fn hold(&mut self, cx: &mut Cx, p: &Proj, m: Pos2, name: &str, done: bool) {
        let (o, d) = p.ray(m);
        let still = self.open.is_some_and(|x| x.1 == m);
        if !still && let Some(h) = surface::ray(cx, o, d, &HashSet::new()) {
            self.leave(cx);
            cx.ed.docs.p.begin(&format!("Stick {name} on"));
            match create(cx, name, &h) {
                Ok(id) => self.open = Some((id, m)),
                Err(e) => {
                    cx.ed.docs.p.cancel();
                    log::error!("{e:#}");
                }
            }
        }
        if let (true, Some((id, _))) = (done, self.open) {
            self.open = None;
            cx.ed.docs.p.commit();
            cx.ed.select.only(id);
        }
    }
    pub fn leave(&mut self, cx: &mut Cx) {
        if self.open.take().is_some() {
            cx.ed.docs.p.cancel();
        }
    }
}
/// Lässt sich dieses Material aufkleben?
pub fn sticks(cx: &Cx, name: &str) -> bool {
    let live = cx.live.as_ref().filter(|_| !cx.ed.look.flat);
    live.is_some_and(|l| l.game.world.borrow().decal_materials().any(|m| m == name))
}
/// Dorthin kleben, wohin die Kamera blickt
pub fn stick(cx: &mut Cx, name: &str) {
    cx.ed.docs.p.begin(&format!("Stick {name} on"));
    match before(cx, Some(name)) {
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
/// Neuer Aufkleber vor der Kamera. Ohne Namen das erste Material, mit dem das geht
pub fn before(cx: &mut Cx, name: Option<&str>) -> Result<ThingId> {
    let name = name.map(String::from).or_else(|| first(cx));
    let name = name.context("No material can be stuck on yet. Open one and turn on 'Decal' in it")?;
    let hit = drop::facing(cx).context("There is nothing in front of the camera to stick it on")?;
    create(cx, &name, &hit)
}
fn first(cx: &Cx) -> Option<String> {
    let w = cx.live.as_ref()?.game.world.borrow();
    w.decal_materials().next().cloned()
}
fn create(cx: &mut Cx, name: &str, h: &surface::Hit) -> Result<ThingId> {
    let (file, after) = cx.ed.docs.target(cx.ed.select.primary());
    let dir = round(-h.normal.normalize_or(Vec3::Y), 1000.0);
    let v = json!({ "material": name, "pos": round(h.pos, 1000.0), "dir": dir });
    cx.ed.docs.p.add(&file, ThingKind::Decal, v, after)
}
