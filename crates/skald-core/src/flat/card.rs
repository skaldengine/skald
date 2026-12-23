//! Bilder in einer 3D-Szene: Tafeln, die aufrecht stehen und sich zur Kamera drehen.
use super::{
    Sprite,
    paint::{packed, parts},
};
use crate::world::{Entity, World};
use glam::Vec3;
use skald_render::*;
use skald_scene::flat2d::{Blend, CanvasDesc, Facing};
use std::{collections::HashMap, sync::Arc};

/// Bis zu so vielen Punkten je Meter bleibt jeder ein Quadrat
const CRISP: f32 = 40.0;

/// Richtungen des Bildes nach rechts und nach oben
fn axes(t: &Entity, f: Facing, cam: &Camera) -> [Vec3; 2] {
    let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::Z);
    match f {
        Facing::Fixed => [t.rot * Vec3::X, t.rot * Vec3::Y],
        Facing::Upright => [Vec3::Y.cross(level(cam.pos - t.pos)), Vec3::Y],
        Facing::Camera => {
            let z = (cam.pos - cam.target).normalize_or(Vec3::Z);
            let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
            [x, z.cross(x)]
        }
    }
}
impl World {
    /// Alle Bilder einer 3D-Szene. `None`, wenn es keine gibt
    pub fn cards(&self, cam: &Camera) -> Option<Box<Cards>> {
        if self.is_flat() {
            return None;
        }
        let mut out = Cards::default();
        let (mut ids, mut bright) = (HashMap::new(), vec![]);
        for (t, s) in self.entities.iter().filter(|t| t.visible).filter_map(|t| Some((t, t.sprite.as_deref()?))) {
            let art = s.drawn.art();
            let nr = *ids.entry(art.id).or_insert_with(|| {
                out.art.push(Arc::clone(art));
                out.art.len() as u32 - 1
            });
            let list = if s.desc.blend == Blend::Add { &mut bright } else { &mut out.list };
            card(t, s, axes(t, s.desc.facing, cam), nr, list);
        }
        out.solid = out.list.len() as u32;
        out.list.append(&mut bright);
        (!out.list.is_empty()).then(|| Box::new(out))
    }
}
fn card(t: &Entity, s: &Sprite, [x, y]: [Vec3; 2], art: u32, list: &mut Vec<CardGpu>) {
    let (sheet, d) = (&s.drawn.sheet, &s.desc);
    let texels = sheet.texels.unwrap_or(CanvasDesc::default().texels);
    let nr = s.play.cell(&sheet.clips) as usize;
    let Some(cell) = sheet.atlas.cells.get(nr).map(|c| c.map(|v| v as f32)) else { return };
    let x = x * t.scale.x * s.squash[0] * if d.flip { -1.0 } else { 1.0 };
    let y = y * t.scale.y * s.squash[1] * if d.flop { -1.0 } else { 1.0 };
    let hue = |i: usize| 1.0 + (t.tint[i] - 1.0) * t.tint[3];
    let mut flags = if texels <= CRISP { S_CRISP } else { 0 };
    if d.repeat {
        flags |= S_REPEAT;
    }
    for (r, uv) in parts(s, cell, sheet.shift[nr], texels) {
        list.push(CardGpu {
            pos: (t.pos + x * (r[0] + r[2]) * 0.5 + y * (r[1] + r[3]) * 0.5).into(),
            seed: (t.id as f32 * 1.618) % 97.0,
            ax: (x * (r[2] - r[0]) * 0.5).into(),
            glow_power: (d.glow + t.glow).max(0.0),
            ay: (y * (r[3] - r[1]) * 0.5).into(),
            lit: d.lit.unwrap_or(1.0),
            uv,
            cell: [cell[0], cell[1], cell[0] + cell[2], cell[1] + cell[3]],
            tint: [hue(0), hue(1), hue(2), s.alpha],
            color: art,
            normal: 0,
            glow: 0,
            flags,
            flash: packed(s.flash),
            dissolve: t.dissolve,
            sway: d.sway,
            pad: 0.0,
        });
    }
}
