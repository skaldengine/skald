//! Umrisse von Strecken und Landschaften: Ränder einer Straße, Aufstellung, Lauf eines Flusses, Gegenden. Sie kommen aus
//! dem Text und sind deshalb schon beim Ziehen richtig, auch wenn die Welt erst danach nachkommt.
mod land;
mod rows;
mod track;

pub use land::middle;
pub use rows::{Rows, short};

use super::{Proj, shapes::Wire};
use crate::{beside, editor::Cx};
use egui::{Color32, Painter, Stroke};
use glam::Vec3;
use skald_core::world::World;
use skald_drive::track::Road;
use skald_edit::{Info, Item};
use std::sync::Arc;

/// Linienzug in der Welt
pub type Line = (Color32, Vec<Vec3>);

/// Nur neu gerechnet, wenn sich Text, Auswahl oder Boden geändert haben
#[derive(Default)]
pub struct Ways {
    seen: Option<(u64, Vec<Item>, [usize; 2])>,
    lines: Vec<Line>,
    road: Option<Arc<Road>>,
}
impl Ways {
    /// Die Strecke der Szene, solange eine ihrer Tabellen gewählt ist
    pub fn road(&self) -> Option<&Arc<Road>> {
        self.road.as_ref()
    }
    pub fn refresh(&mut self, cx: &Cx) {
        let Some(l) = &cx.live else { return };
        let (p, w) = (&cx.ed.docs.p, l.game.world.borrow());
        let items: Vec<Item> = cx.ed.select.items().iter().rev().take(12).copied().collect();
        let track = w.garage.as_ref().and_then(|g| g.track.as_ref());
        let under =
            [w.height.as_ref().map_or(0, |h| Arc::as_ptr(h) as usize), track.map_or(0, |t| Arc::as_ptr(t) as usize)];
        let now = (p.revision(), items, under);
        if self.seen.as_ref() == Some(&now) {
            return;
        }
        let all: Vec<Info> = now.1.iter().filter_map(|i| p.info(i.thing)).filter(beside::is).collect();
        self.seen = Some(now);
        self.lines.clear();
        if all.iter().any(beside::track) {
            // Mitten im Tippen ist die Datei auch einmal falsch, dann gilt die letzte gute
            self.road = track::road(&cx.ed.docs, l.a, &w).map(Arc::new).or(self.road.take());
        } else {
            self.road = None;
        }
        for i in &all {
            let Some(v) = p.values(i.id) else { continue };
            if !beside::track(i) {
                land::lines(i, v, &w, &mut self.lines);
            } else if let Some(r) = &self.road {
                track::lines(i, v, r, &mut self.lines);
            }
        }
    }
    pub fn draw(&self, g: &Painter, p: &Proj) {
        for (c, l) in &self.lines {
            Wire { g, p, stroke: Stroke::new(1.4, *c) }.path(l.iter().copied());
        }
    }
}
/// Straße der Szene, wie sie gerade im Text steht
pub fn street(cx: &Cx) -> Option<Road> {
    let l = cx.live.as_ref()?;
    track::road(&cx.ed.docs, l.a, &l.game.world.borrow())
}
/// Ein Strich auf dem Boden, fein genug, dass er ihm folgt
fn trail(w: &World, pts: &[Vec3]) -> Vec<Vec3> {
    let mut out = vec![];
    for (k, s) in pts.windows(2).enumerate() {
        let n = (s[0].distance(s[1]) / 2.0).ceil().clamp(1.0, 400.0) as usize;
        out.extend((usize::from(k > 0)..=n).map(|i| on(w, s[0].lerp(s[1], i as f32 / n as f32))));
    }
    out
}
fn on(w: &World, q: Vec3) -> Vec3 {
    q.with_y(w.ground(q.x, q.z) + 0.1)
}
