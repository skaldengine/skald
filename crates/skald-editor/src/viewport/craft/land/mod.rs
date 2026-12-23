//! Der Pinsel für Landschaften: heben, graben, ebnen, glätten, Boden malen, Bewuchs dichter und dünner machen. Solange
//! gezogen wird, zeigt ein Netz, was daraus wird. Erst beim Loslassen stehen die Tupfer im Text, als ein Schritt.
mod options;
mod write;

pub use options::ui as options;

use super::Mouse;
use crate::{
    editor::Cx,
    theme,
    toast::Tone,
    viewport::{Proj, shapes::Wire, surface},
};
use egui::{Color32, Key, Painter, Stroke, Ui};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_core::world::World;
use std::{f32::consts::TAU, time::Instant};

/// Was der Pinsel tut
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Raise,
    Flatten,
    Smooth,
    Paint,
    Plants,
}
impl Mode {
    /// So heißt er in der Datei
    fn word(self) -> &'static str {
        match self {
            Self::Raise => "raise",
            Self::Flatten => "flatten",
            Self::Smooth => "smooth",
            Self::Paint => "paint",
            Self::Plants => "plants",
        }
    }
    /// Ändert er die Form? Dann zählt, nach welchen Schichten er kommt
    fn shapes(self) -> bool {
        matches!(self, Self::Raise | Self::Flatten | Self::Smooth)
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Set {
    pub mode: Mode,
    pub radius: f32,
    /// So viele Meter hebt ein Strich ungefähr
    pub height: f32,
    /// Wie stark ebnen, glätten und malen, 0 bis 1
    pub power: f32,
    pub ground: String,
    /// Womit der Bewuchs malgenommen wird, und nur dieser. Leer: jeder
    pub much: f32,
    pub kind: String,
}
impl Default for Set {
    fn default() -> Self {
        let (ground, kind) = (String::new(), String::new());
        Self { mode: Mode::Raise, radius: 12.0, height: 2.0, power: 0.5, ground, much: 0.0, kind }
    }
}
/// Ein Tupfer, wie er in der Datei steht
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dab {
    x: f32,
    z: f32,
    radius: f32,
    amount: f32,
    level: Option<f32>,
}
struct Line {
    dabs: Vec<Dab>,
    /// Höhe, auf die geebnet wird: die, bei der man anfing
    level: f32,
    when: Instant,
    net: Vec<Vec<Vec3>>,
}
#[derive(Default)]
pub struct Sculpt {
    line: Option<Line>,
}
/// Tupfer überlappen sich: Einer hebt nur einen Teil dessen, was der ganze Strich heben soll
const PART: f32 = 1.0 / 3.0;
/// Abstand zweier Tupfer als Anteil des Radius
const STEP: f32 = 0.35;
/// Wer stehen bleibt, tupft so oft weiter
const EVERY: f32 = 0.16;
/// Mehr Tupfer auf einmal will niemand im Text haben
const MOST: usize = 600;

impl Sculpt {
    /// Das Werkzeug wurde gewechselt
    pub fn end(&mut self) {
        self.line = None;
    }
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, m: &Mouse) -> bool {
        let set = cx.ed.look.craft.land.clone();
        cx.ed.look.hint = Some(hint(set.mode).into());
        let hit = m.at.and_then(|at| {
            let (o, d) = p.ray(at);
            surface::soil(&cx.live.as_ref()?.game.world.borrow(), o, d)
        });
        if m.at.is_some() && m.mods.command {
            // Mit Strg macht egui aus dem Rad einen Zoom
            let r = &mut cx.ed.look.craft.land.radius;
            *r = (*r * ui.input(|i| i.zoom_delta())).clamp(0.5, 400.0);
        }
        if m.press
            && let Some(h) = hit
        {
            match write::ready(cx, &set) {
                Ok(()) => self.line = Some(Line { dabs: vec![], level: h.y, when: Instant::now(), net: vec![] }),
                Err(e) => cx.ed.toasts.add(Tone::Info, format!("{e:#}")),
            }
        }
        let Some(live) = &cx.live else { return false };
        let w = live.game.world.borrow();
        if let Some(h) = hit {
            let c = if m.mods.shift { theme::BAD } else { theme::ACCENT };
            for (wide, c) in [(3.5, theme::shade(120)), (1.7, c)] {
                ring(&Wire { g, p, stroke: Stroke::new(wide, c) }, &w, h, set.radius);
            }
        }
        let Some(l) = &mut self.line else { return false };
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            self.line = None;
            return false;
        }
        if m.down
            && let Some(h) = hit.filter(|_| l.dabs.len() < MOST)
        {
            let far = l.dabs.last().is_none_or(|d| (d.x - h.x).hypot(d.z - h.z) > set.radius * STEP);
            // Malen wird vom Warten nicht deckender
            if far || set.mode.shapes() && l.when.elapsed().as_secs_f32() > EVERY {
                l.dabs.push(dab(&set, h, l.level, m.mods.shift));
                l.when = Instant::now();
                l.net = net(&w, set.mode, &l.dabs);
            }
        }
        show(g, p, &w, l, set.mode);
        drop(w);
        ui.ctx().request_repaint();
        if m.up || !m.down {
            let dabs = std::mem::take(&mut l.dabs);
            self.line = None;
            if !dabs.is_empty()
                && let Err(e) = write::stroke(cx, &set, &dabs)
            {
                cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
            }
        }
        self.line.is_some()
    }
}
fn hint(m: Mode) -> &'static str {
    match m {
        Mode::Raise => "Drag to raise the ground   Shift digs   Ctrl + wheel changes the size   Escape takes it back",
        Mode::Flatten => "Drag to even the ground out to the height where you begin   Ctrl + wheel changes the size",
        Mode::Smooth => "Drag to take away bumps   Ctrl + wheel changes the size   Escape takes it back",
        Mode::Paint => "Drag to paint this ground   Shift takes it away   Ctrl + wheel changes the size",
        Mode::Plants => "Drag to change what grows   Shift brings back what was   Ctrl + wheel changes the size",
    }
}
/// `other`: das Gegenteil, mit Umschalt
fn dab(s: &Set, at: Vec3, level: f32, other: bool) -> Dab {
    let sign = if other { -1.0 } else { 1.0 };
    let (amount, level) = match s.mode {
        Mode::Raise => (sign * s.height * PART, None),
        Mode::Flatten => (s.power, Some(level)),
        Mode::Smooth => (s.power, None),
        Mode::Paint => (sign * s.power, None),
        Mode::Plants => (if other { 1.0 } else { s.much }, None),
    };
    Dab { x: at.x, z: at.z, radius: s.radius, amount, level }
}
/// Höhe an einer Stelle nach diesen Tupfern, wie `skald-land` sie rechnet
fn after(mode: Mode, dabs: &[Dab], x: f32, z: f32, mut h: f32) -> f32 {
    for d in dabs {
        let t = 1.0 - ((d.x - x).powi(2) + (d.z - z).powi(2)) / (d.radius * d.radius);
        if t > 0.0 {
            let k = t * t;
            h = match mode {
                Mode::Raise => h + d.amount * k,
                Mode::Flatten => h + (d.level.unwrap_or(h) - h) * (d.amount * k * 1.6).clamp(0.0, 1.0),
                _ => h,
            };
        }
    }
    h
}
/// Netz über allem, was der Strich verändert
fn net(w: &World, mode: Mode, dabs: &[Dab]) -> Vec<Vec<Vec3>> {
    if !matches!(mode, Mode::Raise | Mode::Flatten) {
        return vec![];
    }
    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for d in dabs {
        let (c, r) = (Vec3::new(d.x, 0.0, d.z), Vec3::new(d.radius, 0.0, d.radius));
        (lo, hi) = (lo.min(c - r), hi.max(c + r));
    }
    let size = hi - lo;
    let step = (dabs[0].radius / 6.0).max(size.max_element() / 40.0);
    let [nx, nz] = [size.x, size.z].map(|s| (s / step).ceil() as usize);
    let at = |i: usize, k: usize| {
        let (x, z) = (lo.x + i as f32 * step, lo.z + k as f32 * step);
        let inside = dabs.iter().any(|d| (d.x - x).hypot(d.z - z) < d.radius + step);
        let old = w.ground(x, z);
        inside.then(|| Vec3::new(x, after(mode, dabs, x, z, old) + 0.05, z))
    };
    let all: Vec<Vec<Option<Vec3>>> = (0..=nz).map(|k| (0..=nx).map(|i| at(i, k)).collect()).collect();
    let across = all.iter().flat_map(|r| pieces(r.iter().copied()));
    let along = (0..=nx).flat_map(|i| pieces(all.iter().map(move |r| r[i])));
    across.chain(along).collect()
}
/// Zusammenhängende Stücke einer Reihe mit Lücken
fn pieces(row: impl Iterator<Item = Option<Vec3>>) -> Vec<Vec<Vec3>> {
    let mut out = vec![vec![]];
    for q in row {
        match q {
            Some(q) => out.last_mut().unwrap().push(q),
            None => out.push(vec![]),
        }
    }
    out.retain(|l: &Vec<Vec3>| l.len() > 1);
    out
}
fn show(g: &Painter, p: &Proj, w: &World, l: &Line, mode: Mode) {
    let wire = |c: Color32| Wire { g, p, stroke: Stroke::new(1.0, c) };
    let net = wire(theme::ACCENT.gamma_multiply(0.7));
    l.net.iter().for_each(|r| net.path(r.iter().copied()));
    if l.net.is_empty() {
        let c = match mode {
            Mode::Paint => theme::ACCENT,
            Mode::Plants => theme::GOOD,
            _ => theme::LINK,
        };
        for d in &l.dabs {
            ring(&wire(c.gamma_multiply(0.6)), w, Vec3::new(d.x, 0.0, d.z), d.radius);
        }
    }
}
/// Kreis auf dem Boden
fn ring(wire: &Wire, w: &World, m: Vec3, r: f32) {
    wire.path((0..=48).map(|i| {
        let (s, c) = (i as f32 / 48.0 * TAU).sin_cos();
        let (x, z) = (m.x + r * c, m.z + r * s);
        Vec3::new(x, w.ground(x, z) + 0.05, z)
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stroke_raises_about_what_it_says() {
        let s = Set { height: 3.0, radius: 10.0, ..Default::default() };
        let line: Vec<Dab> = (-6..=6).map(|k| dab(&s, Vec3::X * k as f32 * 3.5, 0.0, false)).collect();
        let h = after(Mode::Raise, &line, 0.0, 0.0, 5.0);
        assert!((h - 8.0).abs() < 0.8, "{h}");
        assert_eq!(after(Mode::Raise, &line, 0.0, 11.0, 5.0), 5.0);
    }
    #[test]
    fn flat_means_the_height_of_the_beginning() {
        let s = Set { mode: Mode::Flatten, power: 1.0, ..Default::default() };
        let d = dab(&s, Vec3::ZERO, 7.0, false);
        assert_eq!(after(Mode::Flatten, &[d], 0.0, 0.0, 2.0), 7.0);
    }
    #[test]
    fn a_row_with_a_gap_falls_apart() {
        let q = |x: f32| Some(Vec3::X * x);
        let all = pieces([q(0.0), q(1.0), None, q(3.0), None, q(5.0), q(6.0), q(7.0)].into_iter());
        assert_eq!(all.iter().map(Vec::len).collect::<Vec<_>>(), [2, 3]);
    }
}
