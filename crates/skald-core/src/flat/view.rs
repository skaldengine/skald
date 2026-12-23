//! Ein Bild einer 2D-Szene beschreiben: was zu sehen ist, von hinten nach vorn, in Metern ab der Bildmitte.
use super::{
    Eye2, Plane, chain,
    light::{glims, mass, walls},
    paint::paint,
    tiles, water,
};
use crate::world::World;
use glam::Vec2;
use skald_render::*;
use skald_scene::flat2d::{CanvasDesc, LookDesc, Sort};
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
    values: Vec<[f32; 4]>,
    list: Vec<(u32, f32, u32, Brush, SpriteGpu, u32)>,
    /// Wer gerade gezeichnet wird
    pub who: u32,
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
        self.list.push((layer as u32, key, self.list.len() as u32, brush, s, self.who));
    }
    /// Etwas, das kein Bild ist, sondern seine Fläche selbst kennt
    pub fn cover(&mut self, layer: usize, order: f32, brush: Brush) {
        self.list.push((layer as u32, order, self.list.len() as u32, brush, BLANK, 0));
    }
    /// Eigener Shader und die Nummer seiner Zahlen
    pub fn effect(&mut self, n: &str, v: [f32; 4]) -> (Brush, u32) {
        let nr = self.values.iter().rposition(|o| *o == v).unwrap_or_else(|| {
            self.values.push(v);
            self.values.len() - 1
        });
        let i = self.effects.iter().position(|e| e == n).unwrap_or_else(|| {
            self.effects.push(n.into());
            self.effects.len() - 1
        });
        (Brush::Effect(i as u32), nr as u32)
    }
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
            values: vec![],
            list: vec![],
            who: 0,
        };
        for m in &p.stage.maps {
            tiles::paint(&mut e, m, self.time);
        }
        chain::paint(&mut e);
        for t in self.entities.iter().filter(|t| t.visible) {
            if let Some(s) = &t.sprite {
                e.who = t.id;
                paint(&mut e, t, s);
            }
        }
        e.who = 0;
        self.sparks(&mut e);
        water::paint(&mut e);
        let (main, half) = (e.at[main(p)], e.half);
        e.list.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        let runs = e.list.chunk_by(|a, b| a.3 == b.3).scan(0, |first, r| {
            let run = Run { first: *first, count: r.len() as u32, brush: r[0].3 };
            *first += run.count;
            Some(run)
        });
        let mut v = Box::new(FlatView {
            runs: runs.collect(),
            sprites: e.list.iter().map(|s| s.4).collect(),
            owner: e.list.iter().map(|s| s.5).collect(),
            art: e.art,
            effects: e.effects,
            values: e.values,
            pools: vec![],
            airs: vec![],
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
        });
        water::show(p, &e.at, &mut v);
        Some(v)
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

impl Eye2 {
    /// Was die Kamera ohne Wackeln zeigt: links, unten, rechts, oben
    pub fn frame(&self, fit: Fit) -> [f32; 4] {
        let h = Vec2::from(fit.size) * 0.5;
        [self.at.x - h.x, self.at.y - h.y, self.at.x + h.x, self.at.y + h.y]
    }
}
