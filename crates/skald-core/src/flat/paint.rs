//! Ein Ding mit seinem Bild: Lage, Ausschnitt, neun Teile und alles, was gerade mit ihm geschieht.
use super::{
    Sprite, puppet,
    view::{BLANK, Easel},
};
use crate::world::{Entity, World};
use glam::{Vec2, Vec3};
use skald_render::*;
use skald_scene::flat2d::Blend;

/// Farbe von 0 bis 1 mit Deckkraft in einer Zahl
pub(super) fn packed(c: [f32; 4]) -> u32 {
    c.iter().rev().fold(0, |n, v| n << 8 | (v.clamp(0.0, 1.0) * 255.0).round() as u32)
}
/// Lage eines Bildes in der Welt: Fußpunkt und zwei Richtungen je Meter
pub(super) struct Pose {
    pub at: Vec2,
    pub x: Vec2,
    pub y: Vec2,
}
/// Rechteck des Bildes in Metern ab dem Fußpunkt und sein Ausschnitt in Punkten des Bogens
type Part = ([f32; 4], [f32; 4]);

/// Größe des Bildes nach rechts und oben gegen die gemalte, gespiegelt mit Minus davor
pub(super) fn spread(t: &Entity, s: &Sprite) -> Vec2 {
    let side = if s.desc.flip { -1.0 } else { 1.0 };
    let up = if s.desc.flop { -1.0 } else { 1.0 };
    Vec2::new(t.scale.x * s.squash[0] * side, t.scale.y * s.squash[1] * up)
}
/// `eye`: Mitte der Ebene
pub(super) fn pose(t: &Entity, s: &Sprite, eye: Vec2) -> Pose {
    let turn = |v: Vec3| (t.rot * v).truncate();
    let k = spread(t, s);
    Pose { at: t.pos.truncate() + t.slip2() - eye, x: turn(Vec3::X) * k.x, y: turn(Vec3::Y) * k.y }
}
impl World {
    /// Ecken eines Bildes in der Welt, samt durchsichtigem Rand
    pub fn corners2(&self, t: &Entity) -> Option<[Vec2; 4]> {
        let (p, s) = (self.flat.as_ref()?, t.sprite.as_ref()?);
        let sheet = &s.drawn.sheet;
        let texels = p.desc.canvas.texels;
        let k = if let Some(q) = &sheet.puppet {
            puppet::boxes(s, q, texels)
        } else {
            let nr = s.play.cell(&sheet.clips) as usize;
            let cell = sheet.atlas.cells.get(nr)?.map(|v| v as f32);
            parts(s, cell, sheet.shift[nr], sheet.texels.unwrap_or(texels)).iter().map(|a| a.0).collect()
        };
        let k = k.into_iter();
        let r = k.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
        let q = pose(t, s, Vec2::ZERO);
        Some([[0, 1], [2, 1], [2, 3], [0, 3]].map(|[i, j]| q.at + q.x * r[i] + q.y * r[j]))
    }
}

pub(super) fn paint(e: &mut Easel, t: &Entity, s: &Sprite) {
    let (sheet, d) = (&s.drawn.sheet, &s.desc);
    if s.layer >= e.at.len() || !e.plane.desc.layers[s.layer].visible {
        return;
    }
    let texels = sheet.texels.unwrap_or(e.plane.desc.canvas.texels);
    let nr = s.play.cell(&sheet.clips) as usize;
    let Some(cell) = sheet.atlas.cells.get(nr).map(|c| c.map(|v| v as f32)) else { return };
    let pose = pose(t, s, e.at[s.layer]);
    // Wie in 3D: Farbe, und an vierter Stelle, wie stark sie wirkt
    let hue = |i: usize| 1.0 + (t.tint[i] - 1.0) * t.tint[3];
    let art = e.art(s.drawn.art());
    let (mut brush, values) = if d.effect.is_empty() { (Brush::Plain, 0) } else { e.effect(&d.effect, d.values) };
    let mut g = SpriteGpu {
        color: art,
        cell: [cell[0], cell[1], cell[0] + cell[2], cell[1] + cell[3]],
        tint: [hue(0), hue(1), hue(2), s.alpha],
        glow_power: (d.glow + t.glow).max(0.0),
        lit: d.lit.unwrap_or(e.plane.desc.layers[s.layer].lit),
        dissolve: t.dissolve,
        sway: d.sway,
        seed: (t.id as f32 * 1.618) % 97.0,
        flash: packed(s.flash),
        outline: d.outline.map_or(0, packed),
        outline_width: d.outline_width,
        gloss: sheet.gloss,
        flags: values << 8,
        ..BLANK
    };
    match d.blend {
        Blend::Normal => {}
        Blend::Add => g.flags |= S_ADD,
        Blend::Multiply => brush = Brush::Multiply,
    }
    if d.repeat {
        g.flags |= S_REPEAT;
    }
    if let Some(p) = &sheet.puppet {
        return puppet::paint(e, t, s, p, brush, g);
    }
    let still = t.rot.z.abs() < 1e-6 && pose.x.x.abs() == 1.0 && pose.y.y.abs() == 1.0;
    let grid = (e.fit.pixel && still).then_some(e.fit.texels);
    for (r, uv) in parts(s, cell, sheet.shift[nr], texels) {
        let mut mid = pose.at + pose.x * (r[0] + r[2]) * 0.5 + pose.y * (r[1] + r[3]) * 0.5;
        let half = Vec2::new(r[2] - r[0], r[3] - r[1]) * 0.5;
        if let Some(k) = grid {
            // Ecke auf das Punktraster, sonst entscheidet der Zufall über die Reihe am Rand
            let odd = Vec2::from(e.fit.size.map(|s| (s * k).round() % 2.0 * 0.5));
            mid = ((mid - half) * k - odd + 0.01).floor() / k + odd / k + half;
        }
        g.pos = mid.into();
        (g.ax, g.ay) = ((pose.x * half.x).into(), (pose.y * half.y).into());
        g.uv = uv;
        e.put(s.layer, d.order, t.pos.y, brush, g);
    }
}
/// Ein Bild am Stück, oder neun Teile, von denen die Ecken ihre Größe behalten
pub(super) fn parts(s: &Sprite, c: [f32; 4], shift: [f32; 2], texels: f32) -> Vec<Part> {
    let (sheet, d) = (&s.drawn.sheet, &s.desc);
    let own = sheet.size.map(|v| v / texels);
    let size = d.size.unwrap_or(own);
    let foot = [sheet.foot[0] / sheet.size[0] * size[0], sheet.foot[1] / sheet.size[1] * size[1]];
    // Links und oben des ganzen Bildes ab dem Fußpunkt
    let (left, top) = (-foot[0], foot[1]);
    if d.repeat {
        let uv = [c[0], c[1], c[0] + size[0] * texels, c[1] + size[1] * texels];
        return vec![([left, top - size[1], left + size[0], top], uv)];
    }
    if let (Some(n), true) = (sheet.nine, d.size.is_some()) {
        let n = n.map(|v| v as f32);
        // Zu klein für seine Ränder: Dann schrumpfen auch sie
        let k = |a: f32, b: f32, s: f32| (s * texels / (a + b).max(1e-3)).min(1.0) / texels;
        let (kx, ky) = (k(n[0], n[2], size[0]), k(n[1], n[3], size[1]));
        let x = [left, left + n[0] * kx, left + size[0] - n[2] * kx, left + size[0]];
        let y = [top, top - n[1] * ky, top - size[1] + n[3] * ky, top - size[1]];
        let u = [c[0], c[0] + n[0], c[0] + c[2] - n[2], c[0] + c[2]];
        let v = [c[1], c[1] + n[1], c[1] + c[3] - n[3], c[1] + c[3]];
        let all = (0..9).map(|i| (i % 3, i / 3)).filter(|(i, j)| x[i + 1] - x[*i] > 1e-5 && y[*j] - y[j + 1] > 1e-5);
        return all.map(|(i, j)| ([x[i], y[j + 1], x[i + 1], y[j]], [u[i], v[j], u[i + 1], v[j + 1]])).collect();
    }
    let k = [size[0] / sheet.size[0], size[1] / sheet.size[1]];
    let (l, t) = (left + shift[0] * k[0], top - shift[1] * k[1]);
    vec![([l, t - c[3] * k[1], l + c[2] * k[0], t], [c[0], c[1], c[0] + c[2], c[1] + c[3]])]
}
