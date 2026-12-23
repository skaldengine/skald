//! Dreiecke von egui auf dem Prozessor zeichnen, damit Tests und Menschen die Oberfläche ohne Grafikkarte sehen.
use skald_editor::{
    egui::{ImageData, TextureId, epaint::Primitive},
    paint::{Drawing, PICTURE},
};
use std::collections::HashMap;

struct Texture {
    size: [usize; 2],
    px: Vec<[f32; 4]>,
}
#[derive(Default)]
pub struct Raster {
    textures: HashMap<TextureId, Texture>,
}
impl Raster {
    /// Jedes Bild einmal, sonst fehlen später Buchstaben
    pub fn learn(&mut self, d: &Drawing) {
        for (id, parts) in &d.textures.set {
            for p in parts {
                let ImageData::Color(c) = &p.image;
                let [w, h] = c.resolution();
                let px: Vec<[f32; 4]> = c.pixels().iter().map(|c| c.to_array().map(|v| v as f32 / 255.0)).collect();
                match p.pos {
                    None => drop(self.textures.insert(*id, Texture { size: [w, h], px })),
                    Some([x, y]) => {
                        let t = self.textures.get_mut(id).expect("texture");
                        for (r, line) in px.chunks_exact(w).enumerate() {
                            let at = (y + r) * t.size[0] + x;
                            t.px[at..at + w].copy_from_slice(line);
                        }
                    }
                }
            }
        }
    }
    pub fn draw(&self, d: &Drawing) -> Vec<u8> {
        let [w, h] = d.size.map(|v| v as usize);
        let mut out = vec![[0.0, 0.0, 0.0, 1.0f32]; w * h];
        for s in &d.shapes {
            let Primitive::Mesh(m) = &s.primitive else { continue };
            let c = s.clip_rect * d.scale;
            let lo = [c.min.x.round().max(0.0), c.min.y.round().max(0.0)];
            let hi = [c.max.x.round().min(w as f32), c.max.y.round().min(h as f32)];
            let t = self.textures.get(&m.texture_id);
            for i in m.indices.chunks_exact(3) {
                let v = [0, 1, 2].map(|k| &m.vertices[i[k] as usize]);
                let p = v.map(|v| [v.pos.x * d.scale, v.pos.y * d.scale]);
                let area = cross(p[0], p[1], p[2]);
                if area.abs() < 1e-6 {
                    continue;
                }
                let side = |k: usize, f: fn(f32, f32) -> f32| f(f(p[0][k], p[1][k]), p[2][k]);
                let from = [side(0, f32::min).max(lo[0]) as usize, side(1, f32::min).max(lo[1]) as usize];
                let to = [side(0, f32::max).min(hi[0]).ceil() as usize, side(1, f32::max).min(hi[1]).ceil() as usize];
                for y in from[1]..to[1].min(h) {
                    for x in from[0]..to[0].min(w) {
                        let q = [x as f32 + 0.5, y as f32 + 0.5];
                        let b = [cross(p[1], p[2], q), cross(p[2], p[0], q), cross(p[0], p[1], q)].map(|e| e / area);
                        // Kanten gehören nur einem der beiden Dreiecke, sonst zeigt Durchsichtiges Nähte
                        if b.iter().any(|e| *e < 0.0) {
                            continue;
                        }
                        let mix = |f: &dyn Fn(usize) -> f32| (0..3).map(|k| b[k] * f(k)).sum::<f32>();
                        let uv = [mix(&|k| v[k].uv.x), mix(&|k| v[k].uv.y)];
                        let tex = match t {
                            Some(t) => t.sample(uv),
                            None if m.texture_id == PICTURE => sky(uv[1]),
                            None => [0.1, 0.1, 0.1, 1.0],
                        };
                        let o = &mut out[y * w + x];
                        let c: [f32; 4] =
                            std::array::from_fn(|n| tex[n] * mix(&|k| v[k].color.to_array()[n] as f32 / 255.0));
                        *o = std::array::from_fn(|n| c[n] + o[n] * (1.0 - c[3]));
                    }
                }
            }
        }
        out.iter().flat_map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect()
    }
}
/// Statt des Spiels
fn sky(y: f32) -> [f32; 4] {
    [0.30 + 0.35 * y, 0.38 + 0.25 * y, 0.52 + 0.05 * y, 1.0]
}
fn cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
impl Texture {
    fn sample(&self, uv: [f32; 2]) -> [f32; 4] {
        let [w, h] = self.size;
        let (x, y) = (uv[0] * w as f32 - 0.5, uv[1] * h as f32 - 0.5);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let at = |dx: i32, dy: i32| {
            let c = |v: f32, d: i32, n: usize| (v.floor() as i32 + d).clamp(0, n as i32 - 1) as usize;
            self.px[c(y, dy, h) * w + c(x, dx, w)]
        };
        let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
        std::array::from_fn(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy)
    }
}
