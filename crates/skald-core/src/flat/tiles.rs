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
    if !l.visible {
        return;
    }
    let (at, lit, m) = (e.at[p.layer], l.lit, &p.map);
    let set = &m.set;
    let edge = Vec2::splat(m.tile);
    let [x0, y0, x1, y1] = m.range(at - e.half - edge, at + e.half + edge);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let art = e.art(p.laid.art());
    let half = m.tile * 0.5;
    let [r, g, b] = p.tint;
    let one = |cell: u32, mid: Vec2| {
        let c = set.atlas.cells[cell as usize].map(|v| v as f32);
        let r4 = [c[0], c[1], c[0] + c[2], c[1] + c[3]];
        SpriteGpu {
            pos: (mid - at).into(),
            ax: [half, 0.0],
            ay: [0.0, half],
            uv: r4,
            cell: r4,
            tint: [r, g, b, 1.0],
            color: art,
            glow_power: 1.0,
            lit,
            ..BLANK
        }
    };
    for y in y0..y1 {
        for x in x0..x1 {
            let c = m.at(x, y);
            if c.tile == 0 {
                continue;
            }
            let t = &set.tiles[c.tile as usize - 1];
            let mask = m.mask(x, y);
            let mid = m.middle(x, y);
            let mut s = one(t.cell(x, y, mask, time), mid);
            if c.turn != 0 {
                turn(&mut s, c.turn);
            }
            let foot = mid.y - half;
            e.put(p.layer, p.order, foot, Brush::Plain, s);
            for (cell, d) in t.decos(x, y, mask, time) {
                let to = mid + Vec2::new(d.offset[0] as f32, d.offset[1] as f32) * m.tile;
                let s = SpriteGpu { sway: d.sway, seed: TileMap::seed(x, y), ..one(cell, to) };
                e.put(p.layer, p.order + if d.front { 100.0 } else { 0.0 }, foot, Brush::Plain, s);
            }
        }
    }
}
/// Gespiegelt und gedreht, wie es Tiled in die Nummer schreibt
fn turn(s: &mut SpriteGpu, t: u8) {
    let h = s.ax[0];
    if t & 4 != 0 {
        (s.ax, s.ay) = ([0.0, -h], [-h, 0.0]);
    }
    if t & 1 != 0 {
        (s.ax[0], s.ay[0]) = (-s.ax[0], -s.ay[0]);
    }
    if t & 2 != 0 {
        (s.ax[1], s.ay[1]) = (-s.ax[1], -s.ay[1]);
    }
}
