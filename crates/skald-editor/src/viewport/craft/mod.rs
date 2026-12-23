//! Werkzeuge, die etwas Neues machen: messen, mit dem Pinsel verteilen, Körper für einen ersten Aufbau ziehen, das Land
//! formen, Kacheln malen.
pub mod blocks;
pub mod brush;
pub mod forms;
pub mod land;
mod measure;
mod near;
mod options;
pub mod tiles;

pub use options::{take, ui as options};

use super::{Proj, Tool, surface};
use crate::editor::Cx;
use egui::{PointerButton, Pos2, Response, Ui};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Einstellungen, bleiben je Spiel erhalten
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Set {
    pub brush: brush::Set,
    pub block: blocks::Set,
    pub land: land::Set,
    pub tiles: tiles::Set,
}
#[derive(Default)]
pub struct Craft {
    measure: measure::Measure,
    brush: brush::Brush,
    block: blocks::Draft,
    land: land::Sculpt,
    tiles: tiles::Tiles,
}
/// Was die Maus gerade tut
pub struct Mouse {
    pub at: Option<Pos2>,
    pub press: bool,
    pub down: bool,
    pub up: bool,
    pub clicked: bool,
    pub mods: egui::Modifiers,
}
impl Mouse {
    fn read(ui: &Ui, cx: &Cx, r: &Response) -> Self {
        let at = ui.ctx().pointer_latest_pos().filter(|m| r.rect.contains(*m));
        let free = r.contains_pointer() && !cx.ed.look.flying && !ui.input(|i| i.modifiers.alt);
        let at = at.filter(|m| free && !cx.ed.look.over.iter().any(|o| o.contains(*m)));
        // Vorher fragen: Es liest selbst aus dem Kontext und wartete in `input` für immer
        let clicked = at.is_some() && r.clicked_by(PointerButton::Primary);
        ui.input(|i| Self {
            at,
            press: at.is_some() && i.pointer.button_pressed(PointerButton::Primary),
            down: i.pointer.primary_down(),
            up: i.pointer.button_released(PointerButton::Primary),
            clicked,
            mods: i.modifiers,
        })
    }
}
impl Craft {
    /// Rückgabe: Das Bild gehört gerade einem dieser Werkzeuge
    pub fn ui(&mut self, ui: &Ui, cx: &mut Cx, p: &Proj, r: &Response) -> bool {
        let t = cx.ed.look.tool;
        if t != Tool::Brush {
            self.brush.end(cx);
        }
        if t != Tool::Block {
            self.block = Default::default();
        }
        if t != Tool::Land {
            self.land.end();
        }
        if t != Tool::Tiles {
            self.tiles.end(cx);
        }
        if !matches!(t, Tool::Measure | Tool::Brush | Tool::Block | Tool::Land | Tool::Tiles) {
            return false;
        }
        cx.ed.select.hover = None;
        let m = Mouse::read(ui, cx, r);
        let g = ui.painter().with_clip_rect(r.rect);
        let busy = match t {
            Tool::Measure => self.measure.ui(ui, &g, cx, p, &m),
            Tool::Brush => self.brush.ui(ui, &g, cx, p, &m),
            Tool::Land => self.land.ui(ui, &g, cx, p, &m),
            Tool::Tiles => self.tiles.ui(ui, &g, cx, p, &m),
            _ => self.block.ui(ui, &g, cx, p, &m),
        };
        cx.ed.look.busy = busy;
        true
    }
}
/// Fläche unter der Maus
fn under(cx: &Cx, p: &Proj, m: Pos2) -> Option<surface::Hit> {
    let (o, d) = p.ray(m);
    surface::ray(cx, o, d, &HashSet::new())
}
/// Zwei Richtungen in der Ebene mit dieser Normalen
fn plane(n: Vec3) -> (Vec3, Vec3) {
    let u = if n.y.abs() > 0.999 { Vec3::X } else { Vec3::Y.cross(n).normalize() };
    (u, n.cross(u))
}
