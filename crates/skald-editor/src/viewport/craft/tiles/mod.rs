//! Kacheln einer 2D-Szene malen: Pinsel, Linie, Rechteck, Füllen, Radierer, Pipette, und ein Stück der Karte als
//! Stempel. Geschrieben werden die Zeilen der `[[map]]`, wie man sie auch von Hand tippt. Ein Strich ist ein Schritt.
mod board;
mod field;
mod ghost;
mod grid;
mod ink;
mod layers;
mod line;
mod options;

pub use options::ui as options;

use super::Mouse;
use crate::{
    editor::Cx,
    theme,
    toast::Tone,
    viewport::{Proj, Tool, shapes::Wire},
};
use board::{Board, board};
use egui::{Color32, Key as Press, Painter, Pos2, Stroke, Ui};
use field::Field;
use ghost::{Ghost, Key, mark, outline};
use glam::{Vec2, Vec3};
use grid::EMPTY;
use ink::{Ink, Spot, Tip};
use line::{Line, base, cells};
use serde::{Deserialize, Serialize};
use skald_edit::ThingId;

/// Breiter wird der Pinsel nicht
const WIDEST: i32 = 9;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Pen,
    Line,
    Area,
    Fill,
}
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Set {
    pub mode: Mode,
    /// Zeichen, das gemalt wird, [`EMPTY`] radiert. Ohne: das erste des Satzes
    pub sign: Option<char>,
    /// Breite des Pinsels in Kacheln, 0 zählt wie 1
    pub wide: i32,
    /// Statt eines Zeichens: ein aufgenommenes Stück der Karte
    #[serde(skip)]
    pub stamp: Option<Ink>,
    /// In diese Karte, ohne: siehe [`board::map`]
    #[serde(skip)]
    pub map: Option<ThingId>,
}
impl Set {
    fn wide(&self) -> i32 {
        self.wide.clamp(1, WIDEST)
    }
    /// Womit ein Strich jetzt malte
    fn ink(&self, b: &Board, erase: bool) -> Option<Ink> {
        if erase {
            return Some(Ink::one(EMPTY));
        }
        // Ein Stück aus einer Karte mit anderen Kacheln gilt hier nicht
        let stamp = self.stamp.clone().filter(|s| s.signs().all(|c| b.knows(c)));
        let sign = || self.sign.filter(|s| b.knows(*s)).or_else(|| b.first());
        stamp.or_else(|| sign().map(Ink::one))
    }
}
#[derive(Default)]
pub struct Tiles {
    line: Option<Line>,
    /// Hier begann ein Rahmen um das, was aufgenommen wird
    taken: Option<Spot>,
    ghost: Option<Ghost>,
    /// Drehung des Rades, die noch keine ganze Stufe ist
    wheel: f32,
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
        (self.taken, self.ghost) = (None, None);
        if self.line.take().is_some() {
            cx.ed.docs.p.commit();
        }
    }
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, m: &Mouse) -> bool {
        cx.ed.look.hint = Some(
            "Drag to paint   Shift erases   Ctrl + click takes a tile, Ctrl + drag a piece of the map   \
             Ctrl + wheel changes the size   Escape takes it back"
                .into(),
        );
        self.wheel(ui, cx, m);
        let set = cx.ed.look.craft.tiles.clone();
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
        let field = self.line.as_ref().map_or(b.field, |l| l.field);
        let cell = m.at.and_then(|at| flat_at(p, at)).map(|q| field.find(q - by));
        frame(g, p, &b, by);
        if self.taken.is_some() || m.mods.command && self.line.is_none() {
            return self.take(g, cx, p, m, &b, cell, by);
        }
        let erase = m.mods.shift || set.stamp.is_none() && set.sign == Some(EMPTY);
        let ink = set.ink(&b, erase);
        if let (Some(c), Some(ink)) = (cell, &ink) {
            self.show(ui, g, cx, p, &b, &set, ink, c, by);
        }
        if let (true, Some(c)) = (m.press, cell) {
            match ink {
                Some(ink) => self.begin(cx, &b, &set, ink, c),
                None => {
                    let t = "No tile of this set has a key, the sign that stands for it in a map";
                    cx.ed.toasts.add(Tone::Info, t);
                }
            }
        }
        let Some(l) = &mut self.line else { return false };
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Press::Escape)) {
            cx.ed.docs.p.cancel();
            self.line = None;
            return false;
        }
        let up = m.up || !m.down;
        match l.go(cx, cell, up) {
            Err(e) => self.fail(cx, e),
            Ok(()) if up => {
                cx.ed.docs.p.commit();
                self.line = None;
            }
            Ok(()) => {}
        }
        ui.ctx().request_repaint();
        self.line.is_some()
    }
    fn begin(&mut self, cx: &mut Cx, b: &Board, set: &Set, ink: Ink, at: Spot) {
        cx.ed.docs.p.begin(if ink == Ink::one(EMPTY) { "Erase tiles" } else { "Paint tiles" });
        let tip = tip(set, &ink);
        let mut l = Line::new(b, set.mode, ink, tip, at);
        match l.start(cx) {
            Ok(()) => self.line = Some(l),
            Err(e) => self.fail(cx, e),
        }
    }
    fn fail(&mut self, cx: &mut Cx, e: anyhow::Error) {
        cx.ed.docs.p.cancel();
        cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
        self.line = None;
    }
    /// Was hier gemalt würde, und der Rahmen darum
    #[allow(clippy::too_many_arguments)]
    fn show(
        &mut self,
        ui: &Ui,
        g: &Painter,
        cx: &mut Cx,
        p: &Proj,
        b: &Board,
        set: &Set,
        ink: &Ink,
        c: Spot,
        by: Vec2,
    ) {
        let color = if *ink == Ink::one(EMPTY) { theme::BAD } else { theme::ACCENT };
        let (map, at) = (b.map, cx.ed.docs.p.revision());
        let key = match &self.line {
            Some(l) => Key { map, at, mode: l.mode, from: l.from, to: c, ink: l.ink.clone(), tip: l.tip },
            None => Key { map, at, mode: set.mode, from: c, to: c, ink: ink.clone(), tip: tip(set, ink) },
        };
        let (field, live) = self.line.as_ref().map_or((b.field, false), |l| (l.field, l.is_live()));
        let from = if live { c } else { key.from };
        let hit = |key: &Key| cells(key.mode, &field, &b.grid, from, key.to, key.tip);
        // Wer schon malt, sieht es im Bild
        if live {
            let all = if key.mode == Mode::Pen && !field.net.is_square() { hit(&key) } else { vec![] };
            return mark(g, p, &outline(&field, &key, &all), by, color);
        }
        if !self.ghost.as_ref().is_some_and(|x| x.fits(&key, b)) {
            let all = hit(&key);
            let what = key.ink.spread(base(key.mode, key.from, key.to, key.tip), &all);
            let rings = outline(&field, &key, &all);
            self.ghost = Some(Ghost::new(key, b, &what, rings));
        }
        let art = cx.ed.flat.arts.tiles(ui.ctx(), &b.laid.set);
        if let Some(x) = &self.ghost {
            x.draw(g, p, &art, by);
            mark(g, p, &x.rings, by, color);
        }
    }
    /// Pipette: ein Zeichen, oder mit gezogener Maus ein Stück der Karte
    #[allow(clippy::too_many_arguments)]
    fn take(&mut self, g: &Painter, cx: &mut Cx, p: &Proj, m: &Mouse, b: &Board, at: Option<Spot>, by: Vec2) -> bool {
        let Some(c) = at else {
            if !m.down {
                self.taken = None;
            }
            return self.taken.is_some();
        };
        let from = self.taken.unwrap_or(c);
        mark(g, p, &b.field.marks(from, c), by, theme::LINK);
        if m.press {
            self.taken = Some(c);
        } else if self.taken.is_some() && (m.up || !m.down) {
            self.taken = None;
            let ink = Ink::read(&b.grid, from, c);
            let s = &mut cx.ed.look.craft.tiles;
            if ink.is_one() {
                (s.sign, s.stamp) = (Some(ink.first()), None);
            } else if ink.signs().any(|c| c != EMPTY) {
                s.stamp = Some(ink);
            }
        }
        self.taken.is_some()
    }
    /// Mit Strg macht egui aus dem Rad einen Zoom
    fn wheel(&mut self, ui: &Ui, cx: &mut Cx, m: &Mouse) {
        if m.at.is_none() || !m.mods.command {
            self.wheel = 0.0;
            return;
        }
        self.wheel += ui.input(|i| i.zoom_delta()).max(1e-3).ln() * 6.0;
        let step = self.wheel.trunc();
        self.wheel -= step;
        let s = &mut cx.ed.look.craft.tiles;
        s.wide = (s.wide() + step as i32).clamp(1, WIDEST);
    }
}
fn tip(set: &Set, ink: &Ink) -> Tip {
    if ink.is_one() { Tip { size: [set.wide(); 2], piece: false } } else { Tip { size: ink.size, piece: true } }
}
/// Stelle der Bildebene unter der Maus
pub fn flat_at(p: &Proj, m: Pos2) -> Option<Vec2> {
    let (o, d) = p.ray(m);
    (d.z.abs() > 1e-4).then(|| (o - d * (o.z / d.z)).truncate())
}
/// Rand der Karte und, wenn sie groß genug zu sehen sind, ihre Kacheln
fn frame(g: &Painter, p: &Proj, b: &Board, by: Vec2) {
    let f: Field = b.field.shifted(by);
    let wire = |c: Color32| Wire { g, p, stroke: Stroke::new(1.0, c) };
    let [lo, hi] = [p.rect.left_bottom(), p.rect.right_top()].map(|q| flat_at(p, q).unwrap_or_default());
    if f.net.cell.min_element() / p.metre(Vec3::ZERO) > 7.0 {
        let fine = wire(theme::BRIGHT.gamma_multiply(0.12));
        let [x0, y0, x1, y1] = f.seen(lo, hi);
        if f.net.is_square() {
            let at = |x: i32, y: i32| (f.base + Vec2::new(x as f32, y as f32) * f.net.cell).extend(0.0);
            (x0..=x1).for_each(|x| fine.line(at(x, y0), at(x, y1.max(y0))));
            (y0..=y1).for_each(|y| fine.line(at(x0, y), at(x1.max(x0), y)));
        } else if (x1 - x0) * (y1 - y0) < 4000 {
            (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).for_each(|c| fine.path(f.ring(c)));
        }
    }
    wire(theme::LINK).path(f.rim());
}
