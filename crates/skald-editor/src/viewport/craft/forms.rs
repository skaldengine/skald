//! Einfache Körper für einen ersten Aufbau. Alle sind einen Meter groß, stehen auf ihrem Nullpunkt und werden über
//! `scale` so groß wie nötig. Sie entstehen als gewöhnliche Modelle im Ordner des Spiels, sobald man sie braucht.
use crate::theme::icons;
use anyhow::Result;
use glam::{Vec2, Vec3};
use skald_asset::{
    RawMesh, Vertex,
    make::{Surface, Texel},
    pack_normal,
};
use std::{f32::consts::TAU, path::Path};

/// Material aller Körper, ein Raster von einem Meter
pub const MATERIAL: &str = "block";

pub struct Form {
    /// Name des Modells
    pub model: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    /// Steigt nach −z an und wird in Zugrichtung gedreht
    pub rises: bool,
    make: fn(&mut Body),
}
const fn form(model: &'static str, title: &'static str, icon: &'static str, make: fn(&mut Body)) -> Form {
    Form { model, title, icon, rises: false, make }
}
pub const FORMS: &[Form] = &[
    form("block_box", "Box", icons::CUBE, |b| b.cuboid(v(-0.5, 0.0, -0.5), v(0.5, 1.0, 0.5))),
    Form { rises: true, ..form("block_ramp", "Ramp", icons::TRIANGLE, ramp) },
    Form { rises: true, ..form("block_stairs", "Stairs", icons::STAIRS, stairs) },
    form("block_cylinder", "Cylinder", icons::CYLINDER, |b| b.pillar(0.5, 0.5)),
    form("block_cone", "Cone", icons::TRAFFIC_CONE, |b| b.pillar(0.5, 0.0)),
    form("block_door", "Wall with a door", icons::DOOR_OPEN, |b| frame(b, 0.0, 0.75)),
    form("block_window", "Wall with a window", icons::FRAME_CORNERS, |b| frame(b, 0.35, 0.75)),
    form("block_arch", "Arch", icons::BRIDGE, arch),
];
pub fn find(model: &str) -> &'static Form {
    FORMS.iter().find(|f| f.model == model).unwrap_or(&FORMS[0])
}
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[derive(Default)]
struct Body {
    m: RawMesh,
}
impl Body {
    /// Ebene Fläche, von außen gegen den Uhrzeigersinn. Jede Fläche hat eigene Ecken, so bleiben die Kanten hart
    fn face(&mut self, p: &[Vec3]) {
        let n: Vec3 = (0..p.len()).map(|i| p[i].cross(p[(i + 1) % p.len()])).sum();
        let from = self.m.vertices.len() as u32;
        let mat = self.m.material(MATERIAL);
        self.m.vertices.extend(p.iter().map(|q| Vertex {
            pos: (*q).into(),
            normal: pack_normal(n.normalize_or(Vec3::Y)),
            // Volle Helligkeit, keine zweite Schicht
            color: [255, 0, 128, 0],
            ..Default::default()
        }));
        for i in 2..p.len() as u32 {
            self.m.indices.extend([from, from + i - 1, from + i]);
            self.m.tri_material.push(mat);
        }
    }
    fn cuboid(&mut self, a: Vec3, b: Vec3) {
        self.prism(&[Vec2::new(a.x, a.y), Vec2::new(b.x, a.y), Vec2::new(b.x, b.y), Vec2::new(a.x, b.y)], a.z, b.z);
    }
    /// Konvexer Umriss in x und y, von vorne gegen den Uhrzeigersinn, von `z0` bis `z1` gezogen
    fn prism(&mut self, p: &[Vec2], z0: f32, z1: f32) {
        self.face(&p.iter().map(|q| q.extend(z1)).collect::<Vec<_>>());
        self.face(&p.iter().rev().map(|q| q.extend(z0)).collect::<Vec<_>>());
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            self.face(&[a.extend(z1), a.extend(z0), b.extend(z0), b.extend(z1)]);
        }
    }
    /// Runde Säule mit Radius unten und oben. Die Mantelfläche ist weich beleuchtet
    fn pillar(&mut self, low: f32, high: f32) {
        const N: usize = 48;
        let at = |i: usize, r: f32, y: f32| {
            let a = i as f32 / N as f32 * TAU;
            v(r * a.cos(), y, -r * a.sin())
        };
        let from = self.m.vertices.len();
        for i in 0..N {
            let (a, b, c, d) = (at(i, low, 0.0), at(i + 1, low, 0.0), at(i + 1, high, 1.0), at(i, high, 1.0));
            if high > 0.0 { self.face(&[a, b, c, d]) } else { self.face(&[a, b, c]) }
        }
        let lean = low - high;
        for x in &mut self.m.vertices[from..] {
            let p = Vec3::from(x.pos);
            let out = if p.y > 0.999 && high == 0.0 { Vec3::ZERO } else { v(p.x, 0.0, p.z).normalize_or_zero() };
            x.normal = pack_normal((out + Vec3::Y * lean.max(1e-6)).normalize());
        }
        self.face(&(0..N).rev().map(|i| at(i, low, 0.0)).collect::<Vec<_>>());
        if high > 0.0 {
            self.face(&(0..N).map(|i| at(i, high, 1.0)).collect::<Vec<_>>());
        }
    }
}
fn ramp(b: &mut Body) {
    let [l, r] = [-0.5, 0.5].map(|x| [v(x, 0.0, 0.5), v(x, 0.0, -0.5), v(x, 1.0, -0.5)]);
    b.face(&[l[0], r[0], r[2], l[2]]);
    b.face(&[r[1], l[1], l[2], r[2]]);
    b.face(&[l[1], r[1], r[0], l[0]]);
    b.face(&[r[0], r[1], r[2]]);
    b.face(&[l[1], l[0], l[2]]);
}
fn stairs(b: &mut Body) {
    const N: usize = 10;
    for i in 0..N {
        let (a, z) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
        b.cuboid(v(-0.5, 0.0, 0.5 - z), v(0.5, z, 0.5 - a));
    }
}
/// Wand mit einer Öffnung von `low` bis `high`, 40 % der Breite
fn frame(b: &mut Body, low: f32, high: f32) {
    b.cuboid(v(-0.5, 0.0, -0.5), v(-0.2, 1.0, 0.5));
    b.cuboid(v(0.2, 0.0, -0.5), v(0.5, 1.0, 0.5));
    b.cuboid(v(-0.2, high, -0.5), v(0.2, 1.0, 0.5));
    if low > 0.0 {
        b.cuboid(v(-0.2, 0.0, -0.5), v(0.2, low, 0.5));
    }
}
fn arch(b: &mut Body) {
    const N: usize = 16;
    let on = |i: usize| {
        let a = (1.0 - i as f32 / N as f32) * TAU * 0.5;
        Vec2::new(0.35 * a.cos(), 0.4 + 0.45 * a.sin())
    };
    b.cuboid(v(-0.5, 0.0, -0.5), v(-0.35, 1.0, 0.5));
    b.cuboid(v(0.35, 0.0, -0.5), v(0.5, 1.0, 0.5));
    for i in 0..N {
        let (p, q) = (on(i), on(i + 1));
        b.prism(&[p, q, Vec2::new(q.x, 1.0), Vec2::new(p.x, 1.0)], -0.5, 0.5);
    }
}

/// Modell und Raster in den Ordner des Spiels schreiben, falls sie dort noch fehlen
pub fn supply(game: &Path, f: &Form) -> Result<()> {
    let to = game.join("models").join(format!("{}.skraw", f.model));
    if !to.exists() {
        let mut b = Body::default();
        (f.make)(&mut b);
        b.m.save(&to)?;
    }
    let dir = game.join("textures");
    if !dir.join(format!("{MATERIAL}_base.png")).exists() {
        grid().save(&dir, MATERIAL)?;
    }
    Ok(())
}
/// Helles Grau, ein Strich jeden Meter, feine alle 25 cm
fn grid() -> Surface {
    Surface::new(512, 1.0, 0.004, |p| {
        let line = |n: f32, w: f32| {
            let d = (p * n - (p * n).round()).abs() / n;
            d.min_element() < w
        };
        let (col, h) = match (line(1.0, 0.008), line(4.0, 0.0025)) {
            (true, _) => (0.13, 0.0),
            (_, true) => (0.27, 0.6),
            _ => (0.36, 1.0),
        };
        Texel::new(Vec3::new(col, col * 1.01, col * 1.03), h, 0.75)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn body(f: &Form) -> RawMesh {
        let mut b = Body::default();
        (f.make)(&mut b);
        b.m
    }
    /// Alles ist einen Meter groß, geschlossen und zeigt nach außen
    #[test]
    fn forms_are_whole() {
        for f in FORMS {
            let m = body(f);
            let p = |i: u32| Vec3::from(m.vertices[i as usize].pos);
            let (lo, hi) = m
                .vertices
                .iter()
                .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), x| (a.min(x.pos.into()), b.max(x.pos.into())));
            assert!(lo.distance(v(-0.5, 0.0, -0.5)) < 0.01 && hi.distance(v(0.5, 1.0, 0.5)) < 0.01, "{}", f.model);
            let volume: f32 = m.indices.chunks_exact(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2])))).sum::<f32>() / 6.0;
            assert!(volume > 0.2 && volume <= 1.0001, "{} {volume}", f.model);
            // Geschlossen: Die Flächen heben sich auf
            let sum: Vec3 = m.indices.chunks_exact(3).map(|t| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]))).sum();
            assert!(sum.length() < 1e-3, "{} {sum}", f.model);
            // Die Normalen passen zur Drehrichtung
            for t in m.indices.chunks_exact(3) {
                let n = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
                let own = skald_asset::unpack_normal(m.vertices[t[1] as usize].normal);
                assert!(n.dot(own) > 0.0, "{}", f.model);
            }
        }
    }
    #[test]
    fn forms_can_be_cooked() {
        for f in FORMS {
            body(f).cook(&[], &[]).unwrap();
        }
    }
}
