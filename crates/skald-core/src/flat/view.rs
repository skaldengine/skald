//! Ein Bild einer 2D-Szene beschreiben: was zu sehen ist, von hinten nach vorn, in Metern ab der Bildmitte.
use super::{
    Eye2, Plane, Sprite, chain,
    light::{glims, mass, walls},
    tiles,
};
use crate::world::{Entity, World};
use glam::{Vec2, Vec3};
use skald_render::*;
use skald_scene::flat2d::{Blend, CanvasDesc, LookDesc, Sort};
use std::{collections::HashMap, sync::Arc};

/// Sammelt Bilder mit ihrem Platz in der Reihenfolge
pub(super) struct Easel<'a> {
    pub plane: &'a Plane,
    pub fit: Fit,
    /// Mitte jeder Ebene, auf das Punktraster gerückt
    pub at: Vec<Vec2>,
    pub half: Vec2,
    art: Vec<Arc<Art>>,
    ids: HashMap<u64, u32>,
    effects: Vec<String>,
    list: Vec<(u32, f32, u32, Brush, SpriteGpu)>,
}
impl Easel<'_> {
    pub fn art(&mut self, a: &Arc<Art>) -> u32 {
        *self.ids.entry(a.id).or_insert_with(|| {
            self.art.push(a.clone());
            self.art.len() as u32 - 1
        })
    }
    /// Bild an seiner Stelle. `order` zählt in der Ebene, `y` der Fußpunkt in der Welt
    pub fn put(&mut self, layer: usize, order: f32, y: f32, brush: Brush, mut s: SpriteGpu) {
        s.layer = layer as u32;
        let reach = Vec2::from(s.ax).abs() + Vec2::from(s.ay).abs() + 0.5;
        let off = Vec2::from(s.pos).abs() - self.half - reach;
        if off.x > 0.0 || off.y > 0.0 {
            return;
        }
        let key = match self.plane.desc.layers[layer].sort {
            Sort::Order => order,
            Sort::Y => order - y,
        };
        self.list.push((layer as u32, key, self.list.len() as u32, brush, s));
    }
    fn effect(&mut self, n: &str) -> Brush {
        let i = self.effects.iter().position(|e| e == n).unwrap_or_else(|| {
            self.effects.push(n.into());
            self.effects.len() - 1
        });
        Brush::Effect(i as u32)
    }
}
/// Farbe von 0 bis 1 mit Deckkraft in einer Zahl
pub(super) fn packed(c: [f32; 4]) -> u32 {
    c.iter().rev().fold(0, |n, v| n << 8 | (v.clamp(0.0, 1.0) * 255.0).round() as u32)
}
pub(super) const BLANK: SpriteGpu = SpriteGpu {
    pos: [0.0; 2],
    ax: [0.0; 2],
    ay: [0.0; 2],
    uv: [0.0, 0.0, 1.0, 1.0],
    cell: [0.0; 4],
    tint: [1.0; 4],
    color: 0,
    normal: 0,
    glow: 0,
    layer: 0,
    flags: 0,
    glow_power: 0.0,
    lit: 1.0,
    dissolve: 0.0,
    sway: 0.0,
    seed: 0.0,
    flash: 0,
    outline: 0,
    outline_width: 0.0,
};

impl World {
    /// Bild der Ebene. `cam`: eine andere Ansicht als die des Spiels, `out`: Größe des Bildschirms
    pub fn flat_view(&self, cam: Option<&Camera>, detail: f32, out: [u32; 2]) -> Option<Box<FlatView>> {
        let p = self.flat.as_ref()?;
        let c = &p.desc.canvas;
        let (at, zoom) = match cam {
            None => (p.eye.at + self.shake_flat(c), p.eye.zoom),
            Some(k) => {
                let high = (k.fov.to_radians() * 0.5).tan() * k.pos.distance(k.target) * 2.0;
                (k.target.truncate(), (c.height / high.max(0.01) * 1024.0).round().max(1.0) / 1024.0)
            }
        };
        let fit = self.fit(zoom, detail, out);
        let (centers, rest) = centers(p, at, fit);
        let half = Vec2::from(fit.size) * 0.5 + 2.0 / fit.texels;
        let mut e = Easel {
            plane: p,
            fit,
            at: centers,
            half,
            art: vec![],
            ids: HashMap::new(),
            effects: vec![],
            list: vec![],
        };
        for m in &p.stage.maps {
            tiles::paint(&mut e, m, self.time);
        }
        chain::paint(&mut e);
        for t in self.entities.iter().filter(|t| t.visible) {
            if let Some(s) = &t.sprite {
                paint(&mut e, t, s);
            }
        }
        self.sparks(&mut e);
        let (main, half) = (e.at[main(p)], e.half);
        e.list.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        let runs = e.list.chunk_by(|a, b| a.3 == b.3).scan(0, |first, r| {
            let run = Run { first: *first, count: r.len() as u32, brush: r[0].3 };
            *first += run.count;
            Some(run)
        });
        Some(Box::new(FlatView {
            runs: runs.collect(),
            sprites: e.list.iter().map(|s| s.4).collect(),
            art: e.art,
            effects: e.effects,
            layers: layers(p),
            glims: if c.lit { glims(self, p, main, half) } else { vec![] },
            walls: if c.lit { walls(self, p, main, half) } else { vec![] },
            solid: if c.lit { mass(p, main, half) } else { vec![] },
            fit,
            rest: rest.into(),
            back: c.back.four(),
            ambient: c.ambient,
            haze: c.haze,
            air: c.air,
            lit: c.lit,
            light_steps: c.light_steps,
            soak: c.soak,
            bounce: c.bounce,
            look: look(&c.look),
        }))
    }
    /// `cam:shake` verschiebt das Bild
    fn shake_flat(&self, c: &CanvasDesc) -> Vec2 {
        let s = self.shake * self.desk.settings.shake().sqrt();
        let t = self.time * 34.0;
        let n = |k: f32| (t * k).sin() * 0.6 + (t * k * 1.73 + k).sin() * 0.4;
        Vec2::new(n(1.0), n(1.31)) * s * s * c.height * 0.022
    }
    /// Teilchen: weiche Scheiben, im Pixelstil Punkte
    fn sparks(&self, e: &mut Easel) {
        let layer = main(e.plane);
        for p in self.fx.view(1.0 - self.desk.fewer[1]) {
            let r = p.size.max(0.5 / e.fit.texels);
            // Glut, Funken und Flammen leuchten, alles andere liegt im Licht der Szene
            let hot = matches!(p.kind as u8, 1 | 3 | 4);
            let at = Vec2::new(p.pos[0], p.pos[1]);
            let s = SpriteGpu {
                pos: (at - e.at[layer]).into(),
                ax: [r, 0.0],
                ay: [0.0, r],
                tint: p.color,
                flags: S_DOT | if hot { S_ADD } else { 0 },
                lit: if hot { 0.0 } else { 1.0 },
                ..BLANK
            };
            e.put(layer, 1e3, at.y, Brush::Plain, s);
        }
    }
}
fn main(p: &Plane) -> usize {
    p.desc.layer("").unwrap_or(0)
}
/// Mitte jeder Ebene, und wie weit die Kamera neben dem Punktraster steht
fn centers(p: &Plane, at: Vec2, fit: Fit) -> (Vec<Vec2>, Vec2) {
    let each = p.desc.layers.iter().map(|l| at * Vec2::from(l.parallax.both()));
    if !fit.pixel {
        return (each.collect(), Vec2::ZERO);
    }
    // Hat das Bild eine ungerade Zahl von Punkten, liegt seine Mitte in einem Punkt statt an einer Kante
    let odd = Vec2::from(fit.size.map(|s| (s * fit.texels).round() % 2.0 * 0.5));
    let snap = |v: Vec2| ((v * fit.texels - odd).round() + odd) / fit.texels;
    let rest = at - snap(at);
    // Ein gemeinsamer Rest: So springt keine Ebene gegen die andere, wenn das Raster weiterrückt
    (each.map(|c| snap(c - rest)).collect(), rest)
}
fn layers(p: &Plane) -> Vec<LayerGpu> {
    let one = |l: &skald_scene::flat2d::LayerDesc| LayerGpu {
        tint: if l.visible { l.tint } else { [0.0; 4] },
        haze: l.haze,
        blur: l.blur,
        ground: if l.parallax.both() == [1.0; 2] { 1.0 } else { 0.0 },
        pad: 0.0,
    };
    p.desc.layers.iter().map(one).collect()
}
fn look(l: &LookDesc) -> FlatLook {
    FlatLook {
        shadows: l.shadows,
        exposure: l.exposure,
        lights: l.lights,
        contrast: l.contrast,
        saturation: l.saturation,
        bloom: l.bloom,
        bloom_from: l.bloom_from,
        vignette: l.vignette,
        grain: l.grain,
        fringe: l.fringe,
    }
}

/// Lage eines Bildes in der Welt: Fußpunkt und zwei Richtungen je Meter
struct Pose {
    at: Vec2,
    x: Vec2,
    y: Vec2,
}
/// Rechteck des Bildes in Metern ab dem Fußpunkt und sein Ausschnitt in Punkten des Bogens
type Part = ([f32; 4], [f32; 4]);

fn paint(e: &mut Easel, t: &Entity, s: &Sprite) {
    let (sheet, d) = (&s.drawn.sheet, &s.desc);
    if s.layer >= e.at.len() || !e.plane.desc.layers[s.layer].visible {
        return;
    }
    let texels = sheet.texels.unwrap_or(e.plane.desc.canvas.texels);
    let nr = s.play.cell(&sheet.clips) as usize;
    let Some(cell) = sheet.atlas.cells.get(nr).map(|c| c.map(|v| v as f32)) else { return };
    let turn = |v: Vec3| (t.rot * v).truncate();
    let side = if d.flip { -1.0 } else { 1.0 };
    let up = if d.flop { -1.0 } else { 1.0 };
    let pose = Pose {
        at: t.pos.truncate() - e.at[s.layer],
        x: turn(Vec3::X) * t.scale.x * s.squash[0] * side,
        y: turn(Vec3::Y) * t.scale.y * s.squash[1] * up,
    };
    let art = e.art(s.drawn.art());
    let mut brush = Brush::Plain;
    if !d.effect.is_empty() {
        brush = e.effect(&d.effect);
    }
    let mut g = SpriteGpu {
        color: art,
        cell: [cell[0], cell[1], cell[0] + cell[2], cell[1] + cell[3]],
        tint: [t.tint[0], t.tint[1], t.tint[2], s.alpha],
        glow_power: (d.glow + t.glow).max(0.0),
        lit: d.lit.unwrap_or(e.plane.desc.layers[s.layer].lit),
        dissolve: t.dissolve,
        sway: d.sway,
        seed: (t.id as f32 * 1.618) % 97.0,
        flash: packed(s.flash),
        outline: d.outline.map_or(0, packed),
        outline_width: d.outline_width,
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
fn parts(s: &Sprite, c: [f32; 4], shift: [f32; 2], texels: f32) -> Vec<Part> {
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
impl Eye2 {
    /// Was die Kamera ohne Wackeln zeigt: links, unten, rechts, oben
    pub fn frame(&self, fit: Fit) -> [f32; 4] {
        let h = Vec2::from(fit.size) * 0.5;
        [self.at.x - h.x, self.at.y - h.y, self.at.x + h.x, self.at.y + h.y]
    }
}
