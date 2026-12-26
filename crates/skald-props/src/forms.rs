use anyhow::Result;
use glam::{Vec2, Vec3};
use skald_asset::{
    RawMesh, Vertex,
    make::{Surface, Texel},
    pack_normal,
};
use std::{f32::consts::TAU, path::Path};

pub const MATERIAL: &str = "block";

pub struct Form {
    pub model: &'static str,
    pub title: &'static str,
    pub rises: bool,
    make: fn(&mut Body),
}
const fn form(model: &'static str, title: &'static str, make: fn(&mut Body)) -> Form {
    Form { model, title, rises: false, make }
}
pub const FORMS: &[Form] = &[
    form("block_box", "Box", |b| b.cuboid(v(-0.5, 0.0, -0.5), v(0.5, 1.0, 0.5))),
    Form { rises: true, ..form("block_ramp", "Ramp", ramp) },
    Form { rises: true, ..form("block_stairs", "Stairs", stairs) },
    form("block_cylinder", "Cylinder", |b| b.pillar(0.5, 0.5)),
    form("block_sphere", "Sphere", |b| b.turned(&[(0.5, -90.0, 90.0)])),
    form("block_cone", "Cone", |b| b.pillar(0.5, 0.0)),
    form("block_door", "Wall with a door", |b| frame(b, 0.0, 0.75)),
    form("block_window", "Wall with a window", |b| frame(b, 0.35, 0.75)),
    form("block_arch", "Arch", arch),
];
const WHOLE: &[Form] = &[
    form("block_capsule", "Capsule", |b| b.turned(&[(0.5, -90.0, 0.0), (1.5, 0.0, 90.0)])),
    form("block_plane", "Plane", |b| b.cuboid(v(-5.0, -0.1, -5.0), v(5.0, 0.0, 5.0))),
];
pub fn find(model: &str) -> &'static Form {
    FORMS.iter().chain(WHOLE).find(|f| f.model == model).unwrap_or(&FORMS[0])
}
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[derive(Default)]
struct Body {
    m: RawMesh,
}
impl Body {
    fn face(&mut self, p: &[Vec3]) {
        let n: Vec3 = (0..p.len()).map(|i| p[i].cross(p[(i + 1) % p.len()])).sum();
        let from = self.m.vertices.len() as u32;
        let mat = self.m.material(MATERIAL);
        self.m.vertices.extend(p.iter().map(|q| Vertex {
            pos: (*q).into(),
            normal: pack_normal(n.normalize_or(Vec3::Y)),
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
    fn prism(&mut self, p: &[Vec2], z0: f32, z1: f32) {
        self.face(&p.iter().map(|q| q.extend(z1)).collect::<Vec<_>>());
        self.face(&p.iter().rev().map(|q| q.extend(z0)).collect::<Vec<_>>());
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            self.face(&[a.extend(z1), a.extend(z0), b.extend(z0), b.extend(z1)]);
        }
    }
    fn turned(&mut self, balls: &[(f32, f32, f32)]) {
        const AROUND: usize = 48;
        let line: Vec<(Vec2, Vec2)> = balls
            .iter()
            .flat_map(|(y, from, to)| (0..=((to - from) / 7.5) as usize).map(move |i| (*y, from + i as f32 * 7.5)))
            .map(|(y, deg)| {
                let out = if deg.abs() > 89.9 { Vec2::Y * deg.signum() } else { Vec2::from_angle(deg.to_radians()) };
                (out * 0.5 + Vec2::Y * y, out)
            })
            .collect();
        let around = |i: usize, q: Vec2| {
            let (s, c) = ((i % AROUND) as f32 / AROUND as f32 * TAU).sin_cos();
            v(q.x * c, q.y, -q.x * s)
        };
        for (i, w) in (0..AROUND).flat_map(|i| line.windows(2).map(move |w| (i, w))) {
            let (low, high) = (w[0], w[1]);
            let mut ring = vec![(i, low), (i + 1, low), (i + 1, high), (i, high)];
            if high.0.x == 0.0 {
                ring.pop();
            }
            if low.0.x == 0.0 {
                ring.remove(1);
            }
            let from = self.m.vertices.len();
            self.face(&ring.iter().map(|(i, q)| around(*i, q.0)).collect::<Vec<_>>());
            for (x, (i, q)) in self.m.vertices[from..].iter_mut().zip(&ring) {
                x.normal = pack_normal(around(*i, q.1).normalize());
            }
        }
    }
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

pub fn body(f: &Form) -> RawMesh {
    let mut b = Body::default();
    (f.make)(&mut b);
    b.m
}
pub fn supply(game: &Path, f: &Form) -> Result<()> {
    let to = game.join("models").join(format!("{}.skraw", f.model));
    if !to.exists() {
        body(f).save(&to)?;
    }
    let dir = game.join("textures");
    if !dir.join(format!("{MATERIAL}_base.png")).exists() {
        grid().save(&dir, MATERIAL)?;
    }
    Ok(())
}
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
            let sum: Vec3 = m.indices.chunks_exact(3).map(|t| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]))).sum();
            assert!(sum.length() < 1e-3, "{} {sum}", f.model);
            for t in m.indices.chunks_exact(3) {
                let n = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
                let own = skald_asset::unpack_normal(m.vertices[t[1] as usize].normal);
                assert!(n.dot(own) > 0.0, "{}", f.model);
            }
        }
    }
    #[test]
    fn forms_can_be_cooked() {
        for f in FORMS.iter().chain(WHOLE) {
            body(f).cook(&[], &[]).unwrap();
        }
    }
}
