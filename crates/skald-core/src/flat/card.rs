//! Bilder in einer 3D-Szene: Tafeln, die aufrecht stehen und sich zur Kamera drehen.
use super::{
    Sprite,
    paint::{packed, parts, spread},
    puppet,
};
use crate::world::{DRAWN, Entity, World};
use glam::{EulerRot, Quat, Vec2, Vec3};
use skald_render::*;
use skald_scene::flat2d::{Blend, Facing};
use std::{collections::HashMap, sync::Arc};

/// Bis zu so vielen Punkten je Meter bleibt jeder ein Quadrat
const CRISP: f32 = 40.0;
/// Teile einer Figur liegen eines über dem anderen: So weit rückt jedes dem Auge näher als das davor, in Metern
const LEAF: f32 = 0.0015;

/// Richtungen des Bildes nach rechts und nach oben, jede einen Meter lang
fn axes(pos: Vec3, rot: Quat, f: Facing, cam: &Camera) -> [Vec3; 2] {
    let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::Z);
    let [x, y] = match f {
        Facing::Fixed => return [rot * Vec3::X, rot * Vec3::Y],
        Facing::Upright => [Vec3::Y.cross(level(cam.pos - pos)), Vec3::Y],
        Facing::Camera => {
            let z = (cam.pos - cam.target).normalize_or(Vec3::Z);
            let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
            [x, z.cross(x)]
        }
    };
    // Von der eigenen Drehung bleibt, was in der Ebene des Bildes liegt
    let (sin, cos) = rot.to_euler(EulerRot::YXZ).2.sin_cos();
    [x * cos + y * sin, y * cos - x * sin]
}
/// Ein Rechteck in der Ebene des Bildes: Mitte und halbe Kanten in Metern ab dem Fußpunkt, Ausschnitt und Zelle
struct Leaf {
    mid: Vec2,
    ax: Vec2,
    ay: Vec2,
    uv: [f32; 4],
    cell: [f32; 4],
}
fn corners(c: [f32; 4]) -> [f32; 4] {
    [c[0], c[1], c[0] + c[2], c[1] + c[3]]
}
/// Woraus ein Bild gerade besteht, von hinten nach vorn
fn leaves(t: &Entity, s: &Sprite, texels: f32) -> Vec<Leaf> {
    let sheet = &s.drawn.sheet;
    if let Some(p) = &sheet.puppet {
        let one = |q: puppet::Posed| {
            let cell = corners(sheet.atlas.cells[q.cell].map(|v| v as f32));
            Leaf { mid: q.mid, ax: q.ax, ay: q.ay, uv: cell, cell }
        };
        return puppet::posed(s, p, puppet::stand(t, s, texels)).into_iter().map(one).collect();
    }
    let nr = s.play.cell(&sheet.clips) as usize;
    let Some(c) = sheet.atlas.cells.get(nr).map(|c| c.map(|v| v as f32)) else { return vec![] };
    let k = spread(t, s) * 0.5;
    let one = |(r, uv): ([f32; 4], [f32; 4])| Leaf {
        mid: k * Vec2::new(r[0] + r[2], r[1] + r[3]),
        ax: Vec2::X * k.x * (r[2] - r[0]),
        ay: Vec2::Y * k.y * (r[3] - r[1]),
        uv,
        cell: corners(c),
    };
    parts(s, c, sheet.shift[nr], sheet.texels.unwrap_or(texels)).into_iter().map(one).collect()
}

impl World {
    /// Ein Ort in der Welt, wie ihn die Knochen dieses Bildes kennen. In 3D: in seiner Ebene ab dem Fußpunkt, so wie die
    /// Kamera des Spiels es gerade sieht
    pub(super) fn onto(&self, t: &Entity, s: &Sprite, p: Vec3) -> Vec2 {
        if self.is_flat() {
            return p.truncate();
        }
        let ([x, y], p) = (axes(t.pos, t.rot, s.desc.facing, &self.cam), p - t.pos);
        Vec2::new(p.dot(x), p.dot(y))
    }
    /// Der Weg zurück
    pub(super) fn off(&self, t: &Entity, s: &Sprite, p: Vec2) -> Vec3 {
        if self.is_flat() {
            return p.extend(0.0);
        }
        let [x, y] = axes(t.pos, t.rot, s.desc.facing, &self.cam);
        t.pos + x * p.x + y * p.y
    }
    /// Alle Bilder einer 3D-Szene, gesehen von `cam`. `None`, wenn es keine gibt
    pub fn cards(&self, cam: &Camera) -> Option<Box<Cards>> {
        if self.is_flat() {
            return None;
        }
        let mut out = Cards::default();
        let (mut ids, mut bright) = (HashMap::new(), vec![]);
        let gone = |t: &Entity| t.far > 0.0 && t.pos.distance(cam.pos) >= t.far;
        for t in self.entities.of(DRAWN).filter(|t| !self.hidden(t) && !self.hidden_here(t) && !gone(t)) {
            let Some(s) = t.sprite.as_deref() else { continue };
            let art = s.drawn.art();
            let nr = *ids.entry(art.id).or_insert_with(|| {
                out.art.push(Arc::clone(art));
                out.art.len() as u32 - 1
            });
            let list = if s.desc.blend == Blend::Add { &mut bright } else { &mut out.list };
            card(t, s, cam, self.texels2(), nr, list);
        }
        out.solid = out.list.len() as u32;
        out.list.append(&mut bright);
        (!out.list.is_empty()).then(|| Box::new(out))
    }
}
fn card(t: &Entity, s: &Sprite, cam: &Camera, texels: f32, art: u32, list: &mut Vec<CardGpu>) {
    let (sheet, d) = (&s.drawn.sheet, &s.desc);
    let [x, y] = axes(t.pos, t.rot, d.facing, cam);
    // Vor seiner Grenze wird es kleiner, wie alles andere, statt auf einmal zu gehen
    let size = if t.far > 0.0 { ((1.0 - t.pos.distance(cam.pos) / t.far) * 5.0).clamp(0.0, 1.0) } else { 1.0 };
    let there = |v: Vec2| (x * v.x + y * v.y) * size;
    let hue = |i: usize| 1.0 + (t.tint[i] - 1.0) * t.tint[3];
    let mut flags = (t.channels as u32) << 8;
    if sheet.texels.unwrap_or(texels) <= CRISP {
        flags |= S_CRISP;
    }
    if d.repeat {
        flags |= S_REPEAT;
    }
    let figure = sheet.puppet.is_some();
    if !figure && !d.repeat && sheet.atlas.cells.len() == 1 && t.dissolve <= 0.0 && s.alpha > 0.99 {
        flags |= S_STILL;
    }
    let near = (cam.pos - t.pos).normalize_or(Vec3::Z) * if figure { LEAF } else { 0.0 };
    let base = CardGpu {
        pos: [0.0; 3],
        seed: (t.id as f32 * 1.618) % 97.0,
        ax: [0.0; 3],
        glow_power: (d.glow + t.glow).max(0.0),
        ay: [0.0; 3],
        lit: d.lit.unwrap_or(1.0),
        uv: [0.0; 4],
        cell: [0.0; 4],
        tint: [hue(0), hue(1), hue(2), s.alpha],
        color: art,
        normal: 0,
        glow: 0,
        flags,
        flash: packed(s.flash),
        dissolve: t.dissolve,
        // Wind verböge jedes Teil einer Figur für sich
        sway: if figure { 0.0 } else { d.sway },
        back: (t.prev.w_axis.truncate() - t.pos).into(),
    };
    for (i, l) in leaves(t, s, texels).into_iter().enumerate() {
        let (pos, ax, ay) = (t.pos + there(l.mid) + near * i as f32, there(l.ax), there(l.ay));
        list.push(CardGpu { pos: pos.into(), ax: ax.into(), ay: ay.into(), uv: l.uv, cell: l.cell, ..base });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_turns_to_the_camera_and_keeps_its_roll() {
        let cam = Camera { pos: Vec3::new(5.0, 3.0, 0.0), target: Vec3::ZERO, ..Default::default() };
        let near = |a: Vec3, b: Vec3| assert!(a.distance(b) < 1e-4, "{a} is not {b}");
        let turned = |r: Quat, f| axes(Vec3::ZERO, r, f, &cam);
        // Von rechts gesehen zeigt das Bild nach rechts: für diese Kamera ist das -z
        let [x, y] = turned(Quat::IDENTITY, Facing::Upright);
        near(x, Vec3::NEG_Z);
        near(y, Vec3::Y);
        let [x, y] = turned(Quat::IDENTITY, Facing::Camera);
        near(x.cross(y), cam.pos.normalize());
        let quarter = 90f32.to_radians();
        near(turned(Quat::from_rotation_z(quarter), Facing::Upright)[0], Vec3::Y);
        near(turned(Quat::from_rotation_y(quarter), Facing::Upright)[0], Vec3::NEG_Z);
        near(turned(Quat::from_rotation_y(quarter), Facing::Fixed)[0], Vec3::NEG_Z);
    }
}
