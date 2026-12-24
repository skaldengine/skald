//! Was der nächste Strich ändern würde: die neuen Kacheln samt den Rändern ihrer Nachbarn, durchscheinend im Bild.
use super::{
    Mode,
    board::Board,
    field::Field,
    grid::Grid,
    ink::{Ink, Spot, Tip, low},
};
use crate::{
    flat2d::Art,
    theme,
    viewport::{Proj, shapes::Wire},
};
use egui::{Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke};
use glam::{Vec2, Vec3};
use skald_core::scene::flat2d::tiles::{Cell, TileMap, TileSet};
use skald_edit::ThingId;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

/// Mehr Stellen auf einmal zeigt nur ihr Rahmen
const MOST: usize = 4096;
/// So viele Zellen bekommen einen eigenen Rahmen
const RINGS: usize = 600;

/// Wofür eine Vorschau gilt
#[derive(Clone, PartialEq)]
pub struct Key {
    pub map: ThingId,
    /// Stand des Textes
    pub at: u64,
    pub mode: Mode,
    pub from: Spot,
    pub to: Spot,
    pub ink: Ink,
    pub tip: Tip,
}
pub struct Ghost {
    key: Key,
    set: Arc<TileSet>,
    /// Mitte des Bildes in der Welt und seine Zelle im Bogen, hintere zuerst
    tiles: Vec<(Vec2, u32)>,
    /// Halbe Größe eines Bildes
    half: Vec2,
    /// Was leer wird
    gone: Vec<Vec<Vec3>>,
    /// Zeichen für Prefabs
    signs: Vec<(Vec2, char)>,
    /// Rahmen um die Stellen
    pub rings: Vec<Vec<Vec3>>,
}
impl Ghost {
    pub fn fits(&self, k: &Key, b: &Board) -> bool {
        self.key == *k && Arc::ptr_eq(&self.set, &b.laid.set)
    }
    pub fn new(key: Key, b: &Board, what: &[(Spot, char)], rings: Vec<Vec<Vec3>>) -> Self {
        let (set, net) = (b.laid.set.clone(), b.field.net);
        let mut g = Self { key, set, tiles: vec![], half: Vec2::ZERO, gone: vec![], signs: vec![], rings };
        if what.len() > MOST {
            return g;
        }
        let (mut grid, mut by) = (b.grid.clone(), (0, 0));
        for ((x, y), c) in what {
            let more = grid.put_on(net.kind, x + by.0, y + by.1, *c);
            by = (by.0 + more.0, by.1 + more.1);
        }
        let (old, new) = (map(b, &b.grid, b.field.base), map(b, &grid, b.field.corner(by, grid.size())));
        let [half, lift] = new.look;
        g.half = half;
        let picture = |m: &TileMap, x: i32, y: i32| {
            let t = m.at(x, y).tile;
            (t > 0).then(|| m.set.tiles[t as usize - 1].cell(x, y, m.mask(x, y), 0.0))
        };
        let mut seen = HashSet::new();
        for ((x, y), c) in what {
            let (x, y) = (x + by.0, y + by.1);
            if b.things.keys().any(|k| k.starts_with(*c)) {
                g.signs.push((new.middle(x, y), *c));
            }
            let (near, count) = net.around(x, y, new.h as i32);
            for (x, y) in near.into_iter().take(count).chain([(x, y)]) {
                if !seen.insert((x, y)) {
                    continue;
                }
                let was = picture(&old, x - by.0, y - by.1);
                match picture(&new, x, y) {
                    now if now == was => {}
                    Some(cell) => g.tiles.push((new.middle(x, y) + lift, cell)),
                    None => g.gone.push(b.field.ring((x - by.0, y - by.1))),
                }
            }
        }
        g.tiles.sort_by(|a, b| b.0.y.total_cmp(&a.0.y));
        g
    }
    /// `by`: so weit steht die Karte im Bild neben ihrem Platz
    pub fn draw(&self, g: &Painter, p: &Proj, art: &Art, by: Vec2) {
        let at = |v: Vec2| p.at((v + by).extend(0.0));
        let red = theme::BAD.gamma_multiply(0.28);
        for r in &self.gone {
            let ring: Option<Vec<Pos2>> = r.iter().skip(1).map(|v| at(v.truncate())).collect();
            g.extend(ring.map(|r| Shape::convex_polygon(r, red, Stroke::NONE)));
        }
        let mut m = Mesh::with_texture(art.tex.id());
        for (mid, cell) in &self.tiles {
            if let (Some(a), Some(b)) = (at(*mid - self.half), at(*mid + self.half)) {
                let uv = art.uv(self.set.atlas.cells[*cell as usize]);
                m.add_rect_with_uv(Rect::from_two_pos(a, b), uv, Color32::from_white_alpha(210));
            }
        }
        g.add(Shape::mesh(m));
        for (mid, c) in self.signs.iter().take(RINGS) {
            if let Some(q) = at(*mid) {
                g.text(q, Align2::CENTER_CENTER, c, FontId::proportional(14.0), theme::BRIGHT);
            }
        }
    }
}
/// Eine Karte der Engine aus Zeichen, damit Ränder und Zufall genauso ausfallen wie im Spiel
fn map(b: &Board, g: &Grid, pos: Vec2) -> TileMap {
    let (set, [w, h]) = (&b.laid.set, g.size());
    let keys: HashMap<char, u16> = set.tiles.iter().zip(1..).filter_map(|(t, i)| Some((t.key?, i))).collect();
    let mut m = TileMap::empty("", set.clone(), [w as u32, h as u32], pos, b.field.net, b.texels);
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        if let Some(tile) = keys.get(&g.at(x, y)) {
            m.put(x, y, Cell { tile: *tile, turn: 0 });
        }
    }
    m
}
/// Rahmen um die Stellen eines Strichs. `all`: jede einzeln
pub fn outline(f: &Field, k: &Key, all: &[Spot]) -> Vec<Vec<Vec3>> {
    match k.mode {
        Mode::Area => f.marks(k.from, k.to),
        Mode::Fill => vec![f.ring(k.to)],
        Mode::Pen if f.net.is_square() => {
            let (lo, [w, h]) = (low(k.to, k.tip.size), k.tip.size);
            f.marks(lo, (lo.0 + w - 1, lo.1 + h - 1))
        }
        Mode::Pen | Mode::Line => all.iter().take(RINGS).map(|c| f.ring(*c)).collect(),
    }
}
/// Rahmen zeichnen, dunkel hinterlegt
pub fn mark(g: &Painter, p: &Proj, all: &[Vec<Vec3>], by: Vec2, c: Color32) {
    for (wide, c) in [(3.5, theme::shade(120)), (1.7, c)] {
        let w = Wire { g, p, stroke: Stroke::new(wide, c) };
        all.iter().for_each(|r| w.path(r.iter().map(|v| *v + by.extend(0.0))));
    }
}
