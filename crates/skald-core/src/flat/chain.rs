//! Gelenke mit einem Bild: Es wiederholt sich zwischen beiden Enden, etwa eine Kette oder ein Seil.
use super::view::{BLANK, Easel};
use skald_render::{Brush, S_REPEAT, SpriteGpu};

pub(super) fn paint(e: &mut Easel) {
    let p = e.plane;
    for (d, a, b) in p.space.lines() {
        // Beim Anlegen geprüft
        let (Ok(s), Ok(layer)) = (p.shelf.get(&d.sprite), p.desc.layer(&d.layer)) else { continue };
        let Some(c) = s.sheet.atlas.cells.first().map(|c| c.map(|v| v as f32)) else { continue };
        let texels = s.sheet.texels.unwrap_or(p.desc.canvas.texels);
        let by = (b - a) * 0.5;
        let wide = by.normalize_or_zero().perp() * c[2] * 0.5 / texels;
        let color = e.art(s.art());
        let g = SpriteGpu {
            pos: (a + by - e.at[layer]).into(),
            ax: (-wide).into(),
            ay: by.into(),
            uv: [c[0], c[1], c[0] + c[2], c[1] + by.length() * 2.0 * texels],
            cell: [c[0], c[1], c[0] + c[2], c[1] + c[3]],
            color,
            flags: S_REPEAT,
            glow_power: 1.0,
            lit: p.desc.layers[layer].lit,
            ..BLANK
        };
        e.put(layer, -1.0, a.y.min(b.y), Brush::Plain, g);
    }
}
