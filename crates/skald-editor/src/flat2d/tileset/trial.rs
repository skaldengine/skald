//! Ein Stück Karte zum Ausprobieren: Hier zeigt sich, ob Ränder, Füllung und Schmuck einer Kachel zusammenpassen.
//! Es steht nirgends, nur im Editor.
use super::read::{One, Set};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, icons, widgets},
};
use egui::{Color32, Mesh, PointerButton, Rect, RichText, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};
use glam::Vec2 as Point;
use skald_core::scene::flat2d::tiles::{TileMap, TileSet};
use std::{collections::BTreeSet, sync::Arc};

const WIDE: i32 = 12;
const HIGH: i32 = 7;
/// Kanten, Ecken, eine schmale Stelle und eine einzelne, oberste Reihe zuerst
const FIRST: [&str; HIGH as usize] =
    ["............", "..##....#...", ".####.......", ".#########..", ".###.#####..", "...######...", "............"];

/// Belegte Stellen, unterste Reihe ist 0
pub struct Trial {
    on: BTreeSet<(i32, i32)>,
    /// Ein Strich setzt, oder nimmt weg
    put: bool,
}
impl Default for Trial {
    fn default() -> Self {
        let row = |(i, r): (usize, &&'static str)| {
            let y = HIGH - 1 - i as i32;
            r.chars().zip(0..).filter(|c| c.0 == '#').map(move |c| (c.1, y)).collect::<Vec<_>>()
        };
        Self { on: FIRST.iter().enumerate().flat_map(row).collect(), put: true }
    }
}
/// `laid`: der Satz, wie ihn das Spiel zuletzt lesen konnte
pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Set, t: &One, laid: &Arc<TileSet>) {
    if laid.find(&t.name).is_none() {
        return;
    }
    // Eine Einheit ist ein Punkt des Bildes
    let mut m = TileMap::empty("", laid.clone(), [WIDE as u32, HIGH as u32], Point::ZERO, laid.grid, 1.0);
    for (x, y) in &cx.ed.flat.sets.trial.on {
        if let Err(e) = m.set(*x, *y, Some(&t.name)) {
            log::debug!("{e:#}");
        }
    }
    let (all, high) = (m.high(), (m.look[0].y * 2.0 - laid.grid.cell.y).max(0.0));
    // Hohe Bilder ragen oben hinaus
    let size = vec2(all.x, all.y + high);
    let k = ((ui.available_width() - 4.0) / size.x).min(170.0 / size.y).max(0.01);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Try it").size(11.5).color(theme::WEAK));
        if widgets::mini(ui, icons::ARROW_COUNTER_CLOCKWISE, "As it was at first").clicked() {
            cx.ed.flat.sets.trial = Trial::default();
        }
    });
    let (r, resp) = ui.allocate_exact_size(size * k, Sense::click_and_drag());
    resp.named(egui::Role::Canvas, "Field to try the tiles");
    let g = ui.painter_at(r);
    g.rect_filled(r, 4.0, theme::WELL);
    let at = |p: Point| pos2(r.left() + p.x * k, r.bottom() - p.y * k);
    let art = cx.ed.flat.arts.tiles(ui.ctx(), laid);
    let time = if t.d.frames > 1 { ui.input(|i| i.time) as f32 } else { 0.0 };
    let tile = laid.find(&t.name).map(|i| &laid.tiles[i as usize]);
    // Von oben nach unten: Was tiefer steht, liegt davor
    let (mut back, mut front) = (Mesh::with_texture(art.tex.id()), Mesh::with_texture(art.tex.id()));
    let [half, lift] = m.look;
    let put = |to: &mut Mesh, mid: Point, cell: u32| {
        let q = Rect::from_two_pos(at(mid + lift - half), at(mid + lift + half));
        to.add_rect_with_uv(q, art.uv(laid.atlas.cells[cell as usize]), Color32::WHITE);
    };
    let places = (0..HIGH).rev().flat_map(|y| (0..WIDE).map(move |x| (x, y)));
    for ((x, y), tile) in places.filter(|c| cx.ed.flat.sets.trial.on.contains(c)).filter_map(|c| Some((c, tile?))) {
        let mask = m.mask(x, y);
        put(&mut back, m.middle(x, y), tile.cell(x, y, mask, time));
        for (cell, d) in tile.decos(x, y, mask, time) {
            let to = if d.front { &mut front } else { &mut back };
            put(to, m.middle(x + d.offset[0], y + d.offset[1]), cell);
        }
    }
    g.add(Shape::mesh(back));
    g.add(Shape::mesh(front));
    if t.d.frames > 1 {
        ui.ctx().request_repaint();
    }
    let place = |q: Vec2| m.find(Point::new(q.x, r.height() - q.y) / k);
    let inside = |c: &(i32, i32)| (0..WIDE).contains(&c.0) && (0..HIGH).contains(&c.1);
    let over = resp.hover_pos().map(|q| place(q - r.min)).filter(inside);
    if let Some((x, y)) = over {
        let ring = s.grid.outline().into_iter().map(|v| at(m.middle(x, y) + v)).collect();
        g.add(Shape::closed_line(ring, Stroke::new(1.0, theme::BRIGHT)));
    }
    let trial = &mut cx.ed.flat.sets.trial;
    let now = resp.interact_pointer_pos().map(|q| place(q - r.min)).filter(inside);
    if let Some(c) = now {
        // Der erste Druck entscheidet: Auf einer Kachel nimmt der Strich weg
        if ui.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
            trial.put = !trial.on.contains(&c);
        }
        if resp.is_pointer_button_down_on() {
            let changed = if trial.put { trial.on.insert(c) } else { trial.on.remove(&c) };
            if changed {
                ui.ctx().request_repaint();
            }
        }
    }
    resp.on_hover_text("Click or drag to add and remove tiles. Nothing here is saved");
}
