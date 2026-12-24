//! Karten zeichnen: nur die Kacheln, die zu sehen sind. Wie groß die Karte ist, spielt keine Rolle.
use super::{
    stage::Placed,
    view::{BLANK, Easel},
};
use glam::Vec2;
use skald_render::{Brush, SpriteGpu};
use skald_scene::flat2d::tiles::TileMap;

pub(super) fn paint(e: &mut Easel, p: &Placed, time: f32) {
    let l = &e.plane.desc.layers[p.layer];
    if !l.visible || p.map.hidden {
        return;
    }
    let (at, lit, m) = (e.at[p.layer], l.lit, &p.map);
    let set = &m.set;
    let [half, lift] = m.look;
    // Auch was nur mit seinem Bild hereinragt
    let edge = half + lift.abs() + m.grid.cell;
    let [x0, y0, x1, y1] = m.range(at - e.half - edge, at + e.half + edge);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let art = e.art(p.laid.art());
    let [r, g, b] = p.tint;
    let one = |cell: u32, mid: Vec2| {
        let c = set.atlas.cells[cell as usize].map(|v| v as f32);
        let r4 = [c[0], c[1], c[0] + c[2], c[1] + c[3]];
        SpriteGpu {
            pos: (mid + lift - at).into(),
            ax: [half.x, 0.0],
            ay: [0.0, half.y],
            uv: r4,
            cell: r4,
            tint: [r, g, b, 1.0],
            color: art,
            glow_power: 1.0,
            lit,
            gloss: set.gloss,
            ..BLANK
        }
    };
    let all = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|c| m.at(c.0, c.1).tile != 0);
    let mut seen: Vec<(Vec2, i32, i32)> = all.map(|(x, y)| (m.middle(x, y), x, y)).collect();
    let square = m.grid.is_square();
    if !square || half.y * 2.0 > m.grid.cell.y + 1e-3 {
        // Hohe Bilder verdecken, was hinter ihnen steht: die hinteren zuerst
        seen.sort_by(|a, b| b.0.y.total_cmp(&a.0.y));
    }
    // Vor einer Raute steht, wer mit den Füßen unter ihrer Mitte ist
    let low = if square { m.grid.cell.y * 0.5 } else { 0.0 };
    for (mid, x, y) in seen {
        let c = m.at(x, y);
        let t = &set.tiles[c.tile as usize - 1];
        let mask = m.mask(x, y);
        let mut s = one(t.cell(x, y, mask, time), mid);
        if c.turn != 0 {
            turn(&mut s, c.turn, m.grid.kind.is_hex());
        }
        let foot = mid.y - low;
        e.put(p.layer, p.order, foot, Brush::Plain, s);
        for (cell, d) in t.decos(x, y, mask, time) {
            let to = m.middle(x + d.offset[0], y + d.offset[1]);
            let s = SpriteGpu { sway: d.sway, seed: TileMap::seed(x, y), ..one(cell, to) };
            e.put(p.layer, p.order + if d.front { 100.0 } else { 0.0 }, foot, Brush::Plain, s);
        }
    }
}
/// Gespiegelt und gedreht, wie es Tiled in die Nummer schreibt
fn turn(s: &mut SpriteGpu, t: u8, hex: bool) {
    let half = Vec2::new(s.ax[0], s.ay[1]);
    if t & 4 != 0 && !hex {
        (s.ax, s.ay) = ([0.0, -half.x], [-half.y, 0.0]);
    }
    if t & 1 != 0 {
        (s.ax[0], s.ay[0]) = (-s.ax[0], -s.ay[0]);
    }
    if t & 2 != 0 {
        (s.ax[1], s.ay[1]) = (-s.ax[1], -s.ay[1]);
    }
    if hex && t & 12 != 0 {
        // Sechsecke drehen sich um 60 und um 120 Grad im Uhrzeigersinn
        let by = Vec2::from_angle(-((t >> 2 & 1) as f32 * 60.0 + (t >> 3 & 1) as f32 * 120.0).to_radians());
        (s.ax, s.ay) = (by.rotate(s.ax.into()).into(), by.rotate(s.ay.into()).into());
    }
}
