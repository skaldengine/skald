//! Kacheln einer 2D-Szene malen: Stift, Rechteck, Füllen, Radierer, Pipette. Geschrieben werden die Zeilen der
//! `[[map]]`, wie man sie auch von Hand tippt. Ein Strich ist ein Schritt.
mod board;
mod grid;
mod layers;
mod options;

pub use options::ui as options;

use super::Mouse;
use crate::{
    editor::Cx,
    theme,
    toast::Tone,
    viewport::{Proj, Tool, shapes::Wire},
};
use anyhow::Result;
use board::{Board, board};
use egui::{Color32, Key, Painter, Pos2, Stroke, Ui};
use glam::{Vec2, Vec3};
use grid::{EMPTY, Grid, area, line};
use serde::{Deserialize, Serialize};
use skald_edit::{ThingId, json};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Pen,
    Area,
    Fill,
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Set {
    pub mode: Mode,
    /// Zeichen, das gemalt wird, [`EMPTY`] radiert. Ohne: das erste des Satzes
    pub sign: Option<char>,
    /// In diese Karte, ohne: siehe [`board::map`]
    #[serde(skip)]
    pub map: Option<ThingId>,
}
/// Ein Strich. Seine Stellen zählen von da, wo die Karte an seinem Anfang begann
struct Line {
    map: ThingId,
    grid: Grid,
    mode: Mode,
    sign: char,
    base: Vec2,
    /// Kantenlänge einer Kachel in Metern
    tile: f32,
    /// So weit wuchs sie seither nach links und unten
    grown: (i32, i32),
    from: (i32, i32),
    last: (i32, i32),
}
#[derive(Default)]
pub struct Tiles {
    line: Option<Line>,
}

/// Werkzeug nehmen. Ist eine Karte gewählt, dann für sie
pub fn start(cx: &mut Cx) {
    cx.ed.look.craft.tiles.map = None;
    cx.ed.look.craft.tiles.map = board::map(cx);
    cx.ed.look.tool = Tool::Tiles;
}
impl Tiles {
    /// Das Werkzeug wurde gewechselt
    pub fn end(&mut self, cx: &mut Cx) {
        if self.line.take().is_some() {
            cx.ed.docs.p.commit();
        }
    }
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, m: &Mouse) -> bool {
        let set = cx.ed.look.craft.tiles.clone();
        cx.ed.look.hint =
            Some("Drag to paint   Shift erases   Ctrl + click takes the tile below   Escape takes it back".into());
        let b = match board(cx) {
            Ok(b) => b,
            Err(e) => {
                self.end(cx);
                if m.press {
                    cx.ed.toasts.add(Tone::Info, format!("{e:#}"));
                }
                return false;
            }
        };
        // Ebenen mit eigener Bewegung stehen im Bild anderswo als in der Welt
        let eye = cx.ed.look.cam.pos.truncate();
        let by = eye - eye * b.pace;
        let base = self.line.as_ref().map_or(b.pos, |l| l.base);
        let cell = m.at.and_then(|at| flat_at(p, at)).map(|q| {
            let c = ((q - by - base) / b.tile).floor();
            (c.x as i32, c.y as i32)
        });
        frame(g, p, &b, by);
        let erase = m.mods.shift || set.sign == Some(EMPTY);
        if let Some(c) = cell {
            let from = self.line.as_ref().filter(|l| l.mode == Mode::Area).map_or(c, |l| l.from);
            mark(g, p, [from, c], base + by, b.tile, if erase { theme::BAD } else { theme::ACCENT });
        }
        if let (true, Some(c)) = (m.press, cell) {
            let sign = if erase { Some(EMPTY) } else { set.sign.filter(|s| b.knows(*s)).or_else(|| b.first()) };
            if m.mods.command {
                cx.ed.look.craft.tiles.sign = Some(b.grid.at(c.0, c.1));
            } else if let Some(sign) = sign {
                self.begin(cx, &b, set.mode, sign, c);
            } else {
                cx.ed.toasts.add(Tone::Info, "No tile of this set has a key, the sign that stands for it in a map");
            }
        }
        let Some(l) = &mut self.line else { return false };
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            cx.ed.docs.p.cancel();
            self.line = None;
            return false;
        }
        let up = m.up || !m.down;
        let mut done = Ok(());
        if let Some(c) = cell.filter(|c| l.mode == Mode::Pen && *c != l.last) {
            done = l.put(cx, line(l.last, c));
            l.last = c;
        } else if up && l.mode == Mode::Area {
            done = l.put(cx, area(l.from, cell.unwrap_or(l.last)));
        }
        if let Some(c) = cell {
            l.last = c;
        }
        if let Err(e) = done {
            cx.ed.docs.p.cancel();
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
            self.line = None;
        } else if up {
            cx.ed.docs.p.commit();
            self.line = None;
        }
        ui.ctx().request_repaint();
        self.line.is_some()
    }
    fn begin(&mut self, cx: &mut Cx, b: &Board, mode: Mode, sign: char, at: (i32, i32)) {
        cx.ed.docs.p.begin(if sign == EMPTY { "Erase tiles" } else { "Paint tiles" });
        let grid = b.grid.clone();
        let (map, base, tile) = (b.map, b.pos, b.tile);
        let mut l = Line { map, grid, mode, sign, base, tile, grown: (0, 0), from: at, last: at };
        let first = match mode {
            Mode::Pen => vec![at],
            Mode::Area => vec![],
            Mode::Fill => b.grid.flood(at.0, at.1),
        };
        match l.put(cx, first) {
            Ok(()) => self.line = Some(l),
            Err(e) => {
                cx.ed.docs.p.cancel();
                cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
            }
        }
    }
}
impl Line {
    fn put(&mut self, cx: &mut Cx, all: Vec<(i32, i32)>) -> Result<()> {
        let (old, was) = (self.grid.clone(), self.grown);
        for (x, y) in all {
            let by = self.grid.put(x + self.grown.0, y + self.grown.1, self.sign);
            self.grown = (self.grown.0 + by.0, self.grown.1 + by.1);
        }
        if self.grid == old {
            return Ok(());
        }
        let p = &mut cx.ed.docs.p;
        p.set(self.map, "rows", json!(self.grid.text()))?;
        if self.grown != was {
            let at = self.base - Vec2::new(self.grown.0 as f32, self.grown.1 as f32) * self.tile;
            let round = |v: f32| (v as f64 * 1e4).round() / 1e4;
            p.set(self.map, "pos", json!([round(at.x), round(at.y)]))?;
        }
        Ok(())
    }
}
/// Stelle der Bildebene unter der Maus
fn flat_at(p: &Proj, m: Pos2) -> Option<Vec2> {
    let (o, d) = p.ray(m);
    (d.z.abs() > 1e-4).then(|| (o - d * (o.z / d.z)).truncate())
}
/// Rand der Karte und, wenn sie groß genug zu sehen sind, ihre Kacheln
fn frame(g: &Painter, p: &Proj, b: &Board, by: Vec2) {
    let (w, h) = b.grid.size();
    let lo = b.pos + by;
    let at = |x: i32, y: i32| (lo + Vec2::new(x as f32, y as f32) * b.tile).extend(0.0);
    let wire = |c: Color32| Wire { g, p, stroke: Stroke::new(1.0, c) };
    let seen = [p.rect.left_bottom(), p.rect.right_top()].map(|q| flat_at(p, q).unwrap_or_default());
    let [a, e] = seen.map(|q| ((q - lo) / b.tile).floor());
    if b.tile / p.metre(Vec3::ZERO) > 7.0 {
        let fine = wire(theme::BRIGHT.gamma_multiply(0.12));
        let (x0, x1) = ((a.x as i32).max(0), (e.x as i32 + 1).min(w));
        let (y0, y1) = ((a.y as i32).max(0), (e.y as i32 + 1).min(h));
        (x0..=x1).for_each(|x| fine.line(at(x, y0), at(x, y1.max(y0))));
        (y0..=y1).for_each(|y| fine.line(at(x0, y), at(x1.max(x0), y)));
    }
    wire(theme::LINK).path([at(0, 0), at(w, 0), at(w, h), at(0, h), at(0, 0)]);
}
/// Rahmen um die Stellen, die gemalt würden
fn mark(g: &Painter, p: &Proj, [a, b]: [(i32, i32); 2], base: Vec2, tile: f32, c: Color32) {
    let lo = base + Vec2::new(a.0.min(b.0) as f32, a.1.min(b.1) as f32) * tile;
    let hi = base + Vec2::new(a.0.max(b.0) as f32 + 1.0, a.1.max(b.1) as f32 + 1.0) * tile;
    let all = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y), lo].map(|q| q.extend(0.0));
    for (wide, c) in [(3.5, theme::shade(120)), (1.7, c)] {
        Wire { g, p, stroke: Stroke::new(wide, c) }.path(all);
    }
}
