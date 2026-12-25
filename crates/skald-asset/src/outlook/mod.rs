//! Fernsicht: ein ganzer Ort als ein einziges grobes Netz mit eigener Textur. Aus vielen Modellen wird, was man aus der
//! Ferne von ihnen sieht: vereinfacht, ohne Verdecktes, auf ein Blatt gelegt und bemalt mit dem, was ihre Materialien
//! dort zeigen. Laub und Gelände behalten ihr eigenes Material.
mod chart;
mod paint;
mod raster;
mod seen;
mod swatch;
#[cfg(test)]
mod tests;

use crate::{
    mesh::{RawMesh, Vertex, pack_normal, unpack_normal},
    texture::{Texture, pack_set},
};
use anyhow::{Result, ensure};
use glam::{Mat3, Mat4, Vec2, Vec3};
use std::{collections::HashMap, sync::Arc};
pub use swatch::{Dab, Swatch};

/// Zählt mit, wenn sich an der Rechnung etwas ändert: Dann entsteht jede Fernsicht neu
pub const OUTLOOK_VERSION: u32 = 1;

/// Eine Lage eines Materials
#[derive(Clone, Debug)]
pub struct Layer {
    /// Ohne: eine glatte Fläche
    pub swatch: Option<Arc<Swatch>>,
    /// Meter je Kachel
    pub size: f32,
    pub uv: bool,
    pub tint: [f32; 3],
    pub rough: f32,
    pub metal: f32,
}
#[derive(Clone, Debug)]
pub struct Skin {
    pub a: Layer,
    /// Zweite Lage, wo es die Ecken sagen
    pub b: Option<Layer>,
    pub emissive: [f32; 3],
    /// Wie im Material: 1 = nach der Maske der Textur, -1 = nach dem Zufallswert der Ecken
    pub glow_mask: f32,
}
/// Was mit den Dreiecken eines Materials geschieht
#[derive(Clone, Debug)]
pub enum Look {
    Bake(Arc<Skin>),
    /// Laub und Gelände behalten das Material mit diesem Namen
    Keep(String),
    /// Aus der Ferne nicht zu sehen
    Gone,
}
/// Ein Ding des Ortes
pub struct Thing {
    /// Nummer seines Modells
    pub model: usize,
    pub at: Mat4,
    /// Je Material des Modells
    pub looks: Vec<Look>,
    pub tint: [f32; 3],
    pub glow: f32,
}
pub struct Fine {
    /// So viele Meter darf die Form daneben liegen
    pub error: f32,
    /// Höchstens so viele Dreiecke, sonst wird es gröber
    pub triangles: usize,
    /// Meter je Punkt der Textur, und ihre größte Kante in Punkten
    pub texel: f32,
    pub edge: usize,
}
pub struct Outlook {
    pub mesh: RawMesh,
    pub sets: [Texture; 3],
    /// Farbe und Stärke des hellsten Leuchtens. Wie viel davon, steht im Zufallswert der Ecken
    pub glow: [f32; 3],
    /// So weit liegt die Form höchstens daneben
    pub error: f32,
}

/// Ein Dreieck an seinem Platz
#[derive(Clone)]
struct Tri {
    pos: [Vec3; 3],
    normal: [Vec3; 3],
    /// Im Ding, in Metern: Danach liegen Texturen ohne UV
    own: [Vec3; 3],
    uv: [Vec2; 3],
    color: [[u8; 4]; 3],
    /// Anteil am hellsten Leuchten, je Ecke, schon als Wurzel
    shine: [f32; 3],
    skin: Arc<Skin>,
    tint: [f32; 3],
    glow: f32,
    thing: u32,
}
impl Tri {
    fn face(&self) -> Vec3 {
        cross(&self.pos)
    }
    fn own_face(&self) -> Vec3 {
        cross(&self.own)
    }
    fn middle(&self) -> Vec3 {
        (self.pos[0] + self.pos[1] + self.pos[2]) / 3.0
    }
    /// So hell leuchtet diese Ecke, je Farbe
    fn emits(&self, k: usize) -> [f32; 3] {
        let s = &self.skin;
        let mask = if s.glow_mask < 0.0 {
            (self.color[k][2] as f32 / 255.0).powi(2)
        } else {
            let mean = s.a.swatch.as_ref().map_or(1.0, |s| s.mean()[6]);
            1.0 + (mean - 1.0) * s.glow_mask
        };
        s.emissive.map(|e| e * mask * self.glow)
    }
}
fn cross(p: &[Vec3; 3]) -> Vec3 {
    (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y)
}

/// `models` und `cards` gehören zusammen: das Rohnetz und je Material, ob die Textur seinen Umriss ausschneidet.
/// `name`: So heißt das Material der Fernsicht
pub fn outlook(name: &str, models: &[RawMesh], cards: &[Vec<bool>], things: &[Thing], fine: &Fine) -> Result<Outlook> {
    let mut error = fine.error;
    let (mut tris, kept) = loop {
        let (mut tris, kept) = gather(models, cards, things, error)?;
        let seen = seen::seen(&tris, (error * 0.8).max(0.05));
        let mut k = 0;
        tris.retain(|_| (seen[k], k += 1).0);
        if tris.len() + kept.tri_material.len() <= fine.triangles || error > 100.0 {
            break (tris, kept);
        }
        error *= 1.4;
    };
    ensure!(!tris.is_empty() || !kept.indices.is_empty(), "nothing of it can be seen from afar");
    let glow = kindle(&mut tris);
    let mut charts = chart::cut(&tris);
    let (texel, side) = chart::pack(&mut charts, fine.texel, fine.edge);
    let [color, orm] = paint::paint(&tris, &charts, texel, side);
    let mut mesh = kept;
    let own = mesh.material(name);
    for c in &charts {
        let corner = Vec2::new(c.at[0] as f32, c.at[1] as f32);
        for t in c.tris.iter().map(|t| &tris[*t as usize]) {
            let first = mesh.vertices.len() as u32;
            let flat = t.face();
            for k in 0..3 {
                // Über eine Kante, die beim Vereinfachen entstand, ist die alte Normale falsch
                let n = if t.normal[k].dot(flat) > 0.5 { t.normal[k] } else { flat };
                let [ao, snow, _, _] = t.color[k];
                mesh.vertices.push(Vertex {
                    pos: t.pos[k].into(),
                    normal: pack_normal(n),
                    uv: ((corner + c.place(t.pos[k], texel)) / side as f32).into(),
                    color: [ao, snow, (t.shine[k] * 255.0).round() as u8, 0],
                    ..Default::default()
                });
            }
            mesh.indices.extend([first, first + 1, first + 2]);
            mesh.tri_material.push(own);
        }
    }
    Ok(Outlook { mesh, sets: pack_set(color, orm)?, glow, error })
}
/// Alle Leuchten auf eine gemeinsame Farbe beziehen. Mehr als eine trägt ein Material nicht
fn kindle(tris: &mut [Tri]) -> [f32; 3] {
    let bright = |c: [f32; 3]| c[0].max(c[1]).max(c[2]);
    let (mut sum, mut most) = ([0.0f32; 3], 0.0f32);
    for t in tris.iter() {
        let area = (t.pos[1] - t.pos[0]).cross(t.pos[2] - t.pos[0]).length();
        for k in 0..3 {
            let e = t.emits(k);
            most = most.max(bright(e));
            (0..3).for_each(|c| sum[c] += e[c] * area);
        }
    }
    if most <= 0.0 {
        return [0.0; 3];
    }
    for t in tris {
        t.shine = [0, 1, 2].map(|k| (bright(t.emits(k)) / most).sqrt());
    }
    let whole = bright(sum).max(1e-12);
    sum.map(|v| v / whole * most)
}

/// Alle Dinge vereinfacht an ihren Platz stellen: was bemalt wird, und was sein Material behält
fn gather(models: &[RawMesh], cards: &[Vec<bool>], things: &[Thing], error: f32) -> Result<(Vec<Tri>, RawMesh)> {
    let (mut tris, mut kept) = (vec![], RawMesh::default());
    // Dasselbe Modell in fast derselben Größe wird nur einmal vereinfacht
    let mut done: HashMap<(usize, i32), RawMesh> = HashMap::new();
    for (n, t) in things.iter().enumerate() {
        let part = Mat3::from_mat4(t.at);
        let scale = Vec3::new(part.x_axis.length(), part.y_axis.length(), part.z_axis.length());
        let size = scale.max_element();
        if size < 1e-4 {
            continue;
        }
        let step = (size.log2() * 2.0).ceil();
        let m = match done.entry((t.model, step as i32)) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(models[t.model].outline(error / (step / 2.0).exp2(), &cards[t.model])?)
            }
        };
        let turn = part.inverse().transpose();
        // Gespiegeltes zeigt sonst sein Inneres
        let flip = part.determinant() < 0.0;
        for (i, mat) in m.indices.chunks_exact(3).zip(&m.tri_material) {
            let i = if flip { [i[0], i[2], i[1]] } else { [i[0], i[1], i[2]] };
            let v = i.map(|k| m.vertices[k as usize]);
            let (pos, normal) = (
                v.map(|v| t.at.transform_point3(v.pos.into())),
                v.map(|v| (turn * unpack_normal(v.normal)).normalize_or(Vec3::Y)),
            );
            match t.looks.get(*mat as usize) {
                Some(Look::Bake(skin)) => tris.push(Tri {
                    pos,
                    normal,
                    own: v.map(|v| Vec3::from(v.pos) * scale),
                    uv: v.map(|v| v.uv.into()),
                    color: v.map(|v| v.color),
                    shine: [0.0; 3],
                    skin: skin.clone(),
                    tint: t.tint,
                    glow: t.glow,
                    thing: n as u32,
                }),
                Some(Look::Keep(name)) => {
                    let (first, m) = (kept.vertices.len() as u32, kept.material(name));
                    kept.vertices.extend((0..3).map(|k| Vertex {
                        pos: pos[k].into(),
                        normal: pack_normal(normal[k]),
                        ..v[k]
                    }));
                    kept.indices.extend([first, first + 1, first + 2]);
                    kept.tri_material.push(m);
                }
                _ => {}
            }
        }
    }
    Ok((tris, kept))
}
