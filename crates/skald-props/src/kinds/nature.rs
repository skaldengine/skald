//! Gewachsenes: Stumpf, liegender Stamm, Laub- und Nadelbaum, toter Baum, Busch, Schilf.
use crate::{
    form::curve,
    kit::{Kit, Solid},
};
use glam::{Affine3A, Quat, Vec3};
use skald_asset::{
    RawMesh, Vertex,
    make::{fbm, st},
    pack_normal,
};
use skald_start::models::{mesh::vert, tree};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Wurzelanläufe: am Boden breit und gelappt, darüber rund
fn roots(turn: f32, r: f32) -> impl Fn(f32, f32) -> f32 + Sync {
    move |a, y| {
        let foot = st(r * 4.5, 0.0, y);
        let lobes = 0.5 + 0.5 * (a * 5.0 + turn + 1.2 * (a * 2.0 + turn).sin()).sin();
        1.0 + foot * foot * (0.35 + 0.75 * lobes) + 0.05 * (a * 3.0 + turn).sin()
    }
}
/// Schnittfläche mit Jahresringen, quer zu `way`
fn rings(k: &mut Kit, at: Vec3, way: Vec3, r: f32) {
    let (n, side) = (28, way.any_orthonormal_vector());
    let (up, mut m) = (way.cross(side), RawMesh::default());
    let mat = m.material("log_end");
    let shape: Vec<f32> = (0..n).map(|_| 1.0 + 0.02 * k.s()).collect();
    let mut put = |x: f32, y: f32| {
        let mut v = vert(
            k.at.transform_point3(at + (side * x + up * y) * r),
            k.at.transform_vector3(way),
            [0.9, 0.0, 0.5, 0.0],
        );
        v.uv = [0.5 + x * 0.48, 0.5 + y * 0.48];
        m.vertices.push(v);
    };
    put(0.0, 0.0);
    for (i, s) in shape.iter().enumerate() {
        let (sn, co) = (i as f32 / n as f32 * TAU).sin_cos();
        put(co * s, sn * s);
    }
    for i in 0..n as u32 {
        m.indices.extend([0, 1 + i, 1 + (i + 1) % n as u32]);
        m.tri_material.push(mat);
    }
    k.add(m);
}
/// Baumstumpf mit Wurzeln und Jahresringen
pub fn stump(k: &mut Kit) {
    let (r, y) = (k.size.x * 0.27, k.size.y);
    let c = k.wood().dull().rough(0.02 * r / 0.2).cell(k.cell.min(0.035)).round(0.012);
    let lean = V(k.s() * 0.03, 0.0, k.s() * 0.03);
    let turn = k.r() * TAU;
    let path =
        curve(&[(V(0.0, -0.15, 0.0), r * 1.05), (V(0.0, y * 0.4, 0.0), r), (lean + V(0.0, y, 0.0), r * 0.94)], 6);
    let shape = roots(turn, r);
    k.shaft("bark", &path, c, |a, y| shape(a, (y - 0.15).max(0.0)));
    let way = V(k.s() * 0.02, 1.0, k.s() * 0.02).normalize();
    rings(k, lean + V(0.0, y + 0.004, 0.0), way, r * 0.90);
    k.solid(Solid::Round(V(0.0, y * 0.5, 0.0), r * 1.1, y * 0.5));
}
/// Liegender Stamm an x entlang
pub fn log(k: &mut Kit) {
    let (h, r) = (k.size.x * 0.5, k.size.y * 0.47);
    let c = k.wood().dull().rough(0.05 * r).cell(k.cell.min(0.06)).round(0.012);
    let (a, b) = (V(-h, r * 0.98, k.s() * 0.02), V(h, r * 0.84, k.s() * 0.02));
    let mid = (V(0.0, r * 0.94, k.s() * 0.10 * k.size.z), r * 0.95);
    k.rod("bark", &curve(&[(a, r), mid, (b, r * 0.86)], 5), c);
    rings(k, a - V(0.004, 0.0, 0.0), Vec3::NEG_X, r * 0.95);
    rings(k, b + V(0.004, 0.0, 0.0), Vec3::X, r * 0.81);
    // Aststummel
    for _ in 0..(k.size.x * 1.5) as usize {
        let (x, a) = (k.s() * h * 0.85, k.s() * 1.9);
        let way = V(0.35 * k.s(), a.cos(), a.sin()).normalize();
        let foot = V(x, r * 0.93, 0.0) + way * r * 0.8;
        let (own, long) = (r * (0.10 + 0.12 * k.r()), r * (0.3 + 0.5 * k.r()));
        k.rod("bark", &[(foot, own * 1.3), (foot + way * (r * 0.2 + long), own * 0.8)], c.cell(0.04));
    }
    k.solid_box(V(0.0, r * 0.9, 0.0), V(h, r * 0.9, r * 0.85));
}

/// Ast von `from` in Richtung `way`, der sich zum Licht biegt. Liefert seine Punkte
fn branch(k: &mut Kit, from: Vec3, way: Vec3, long: f32, r: f32, rise: f32) -> Vec<(Vec3, f32)> {
    let side = V(k.s(), k.s() * 0.5, k.s()) * long * 0.10;
    let mid = from + way * long * 0.5 + side;
    let end = from + way * long + V(0.0, rise * long, 0.0);
    let path = curve(&[(from, r), (mid, r * 0.68), (end, r * 0.22)], 4);
    let c = k.wood().dull().rough(r * 0.12).cell(k.cell.max(0.09)).round(0.004);
    k.rod("bark", &path, c);
    path
}
fn along(p: &[(Vec3, f32)], t: f32) -> Vec3 {
    let x = t.clamp(0.0, 0.999) * (p.len() - 1) as f32;
    p[x as usize].0.lerp(p[x as usize + 1].0, x.fract())
}
/// Stamm mit Ästen und Zweigen. Liefert die Zweige und die Mitte der Krone
fn skeleton(k: &mut Kit, bare: bool) -> (Vec<Vec<(Vec3, f32)>>, Vec3) {
    let (tall, wide) = (k.size.y, k.size.x.min(k.size.z) * 0.5);
    let (r, turn) = (tall * 0.026, k.r() * TAU);
    let mut bend = |f: f32| V(k.s(), 0.0, k.s()) * tall * f;
    let (b1, b2, b3) = (bend(0.02), bend(0.045), bend(0.06));
    let trunk = [
        (V(0.0, -0.25, 0.0), r * 1.05),
        (V(0.0, tall * 0.18, 0.0) + b1, r * 0.95),
        (V(0.0, tall * 0.42, 0.0) + b2, r * 0.76),
        (V(0.0, tall * 0.68, 0.0) + b3, r * 0.45),
        (V(0.0, tall * 0.90, 0.0) + b3 * 1.2, r * 0.12),
    ];
    let trunk = curve(&trunk, 5);
    let c = k.wood().dull().rough(r * 0.14).cell(k.cell.clamp(0.05, 0.12)).round(0.01);
    let shape = roots(turn, r);
    k.shaft("bark", &trunk, c, |a, y| shape(a, (y - 0.25).max(0.0)));
    let mut twigs = vec![trunk[trunk.len() / 2..].to_vec()];
    let n = 9 + (tall * 0.6) as i32;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let from = along(&trunk, 0.36 + 0.56 * t);
        let a = i as f32 * 2.4 + turn + 0.5 * k.s();
        // Unten weit und flach, oben kurz und steil, so wird die Krone rund
        let dome = (1.0 - (t * 1.15 - 0.30).powi(2)).max(0.1).sqrt();
        let long = wide * dome * k.vary(0.86, 0.16);
        let way = V(a.cos(), 0.15 + 0.75 * t, a.sin()).normalize();
        let own = r * (0.42 - 0.24 * t);
        let limb = branch(k, from, way, long, own, 0.18);
        for j in 0..4 + (long * 1.6) as i32 {
            let u = 0.32 + 0.64 * k.r();
            let from = along(&limb, u);
            let flip = if j % 2 == 0 { 1.0 } else { -1.0 };
            let side = Quat::from_rotation_y(flip * (0.6 + 0.6 * k.r())) * way + V(0.0, 0.35 * k.s() + 0.15, 0.0);
            let own_long = long * (0.24 + 0.24 * k.r());
            let twig = branch(k, from, side.normalize(), own_long, own * 0.36, if bare { 0.1 } else { 0.05 });
            twigs.push(twig);
        }
        twigs.push(limb);
    }
    (twigs, V(b3.x, tall * 0.60, b3.z))
}
/// Laub an Zweigen. `n`: Blätter insgesamt, `long`: Länge eines Blatts, `loose`: so weit stehen sie vom Zweig ab
fn foliage(k: &mut Kit, twigs: &[Vec<(Vec3, f32)>], mid: Vec3, n: usize, long: f32, loose: f32) {
    let far = twigs.iter().flatten().map(|p| p.0.distance(mid)).fold(0.1, f32::max);
    for _ in 0..n {
        let twig = &twigs[(k.r() * twigs.len() as f32) as usize % twigs.len()];
        let at = along(twig, 0.25 + 0.75 * k.r().powf(0.7)) + V(k.s(), k.s(), k.s()) * loose;
        let out = (at - mid).normalize_or(Vec3::Y);
        let way = (out * 0.6 + V(k.s(), k.s() * 0.6 - 0.35, k.s())).normalize_or(Vec3::X);
        let own = long * (0.7 + 0.6 * k.r());
        // Innen dunkel, außen hell: das gibt der Krone Tiefe
        let light = 0.40 + 0.60 * (at.distance(mid) / far).clamp(0.0, 1.0);
        let nrm = (out + Vec3::Y * 0.5).normalize_or(Vec3::Y);
        k.blade("leaf", at, way, nrm, (own, own * 0.58), light);
    }
}
impl Kit {
    /// Blatt, Nadel oder Halm: fünf Ecken, in der Mitte geknickt. `light` 0..1, 0 heißt: aus dem Bestand gerechnet
    pub fn blade(&mut self, mat: &str, at: Vec3, way: Vec3, nrm: Vec3, size: (f32, f32), light: f32) {
        let (long, wide) = size;
        let roll = V(self.s(), self.s(), self.s()) * 0.8;
        let across = way.cross(nrm + roll).normalize_or(Vec3::X) * wide * 0.5;
        let fold = across.cross(way).normalize_or(Vec3::Y) * wide * 0.18;
        let (tone, light) = (self.r(), if light > 0.0 { light } else { 0.85 });
        // Loses Laub zittert für sich, der ganze Baum wiegt sich von selbst
        let color = |s: f32, sway: f32| [light * s, 0.0, tone, sway];
        let m = &mut self.parts.last_mut().unwrap().mesh;
        let (from, id) = (m.vertices.len() as u32, m.material(mat));
        let to = self.at;
        let v = |p: Vec3, c: [f32; 4]| vert(to.transform_point3(p), to.transform_vector3(nrm).normalize_or(Vec3::Y), c);
        m.vertices.extend([
            v(at - across * 0.25, color(0.8, 0.04)),
            v(at + across * 0.25, color(0.8, 0.04)),
            v(at + way * long * 0.45 + across + fold, color(1.0, 0.07)),
            v(at + way * long - fold, color(1.0, 0.10)),
            v(at + way * long * 0.45 - across + fold, color(1.0, 0.07)),
        ]);
        m.indices.extend([0, 1, 2, 0, 2, 4, 4, 2, 3].map(|i| from + i));
        m.tri_material.extend([id; 3]);
    }
}
fn trunk(k: &mut Kit) {
    let (r, y) = (k.size.y * 0.03, k.size.y * 0.25);
    k.solid(Solid::Round(V(0.0, y, 0.0), r, y));
    k.key("wind = true");
}
pub fn tree(k: &mut Kit) {
    let (twigs, mid) = skeleton(k, false);
    let wide = k.size.x.max(k.size.z);
    let n = (1100.0 * wide * k.size.y.sqrt()).clamp(1500.0, 24000.0) as usize;
    let long = 0.10 + 0.010 * k.size.y;
    foliage(k, &twigs, mid, n, long, 0.05 * wide);
    trunk(k);
}
pub fn tree_dead(k: &mut Kit) {
    skeleton(k, true);
    trunk(k);
}
/// Nadelbaum: derselbe wie in den Startspielen, in jeder Größe
pub fn conifer(k: &mut Kit) {
    let mut m = tree::tree(k.seed(), k.size.y);
    let bark = m.materials.iter().position(|n| n == "bark").unwrap_or(0) as u32;
    let own: Vec<u32> =
        m.indices.chunks_exact(3).zip(&m.tri_material).filter(|t| *t.1 == bark).flat_map(|t| t.0.to_vec()).collect();
    // Beim Stamm steht dort Moos, mit `wind` hieße das: Er weht davon
    own.iter().for_each(|i| m.vertices[*i as usize].color[3] = 0);
    let reach = m.vertices.iter().map(|v| v.pos[0].abs().max(v.pos[2].abs())).fold(0.1, f32::max);
    let s = V(k.size.x * 0.5 / reach, 1.0, k.size.z * 0.5 / reach);
    for v in &mut m.vertices {
        v.pos = (Vec3::from(v.pos) * s).into();
        v.color[3] /= 6;
    }
    k.add(m);
    trunk(k);
}
/// Busch: viele dünne Ruten aus einem Punkt, dicht belaubt
pub fn bush(k: &mut Kit) {
    let (h, tall) = (k.size * 0.5, k.size.y);
    let mut twigs = vec![];
    let n = 14 + (h.x * 10.0) as i32;
    for i in 0..n {
        let (a, lean) = (i as f32 * 2.4 + k.s() * 0.3, (i as f32 + 0.5) / n as f32);
        let way = V(a.cos() * h.x * lean.sqrt(), tall * (0.88 - 0.55 * lean), a.sin() * h.z * lean.sqrt()) * 0.9;
        let foot = V(a.cos() * 0.05, -0.05, a.sin() * 0.05);
        twigs.push(branch(k, foot, way.normalize(), way.length(), 0.010 + 0.006 * h.x, 0.04));
    }
    let n = (3200.0 * h.x.max(h.z) * tall.max(0.4)).clamp(500.0, 12000.0) as usize;
    foliage(k, &twigs, V(0.0, tall * 0.35, 0.0), n, 0.055 + 0.03 * tall, 0.09 * tall.max(h.x));
    k.key("wind = true");
}
/// Schilf und hohes Gras in einem Büschel
pub fn reeds(k: &mut Kit) {
    let (h, tall, seed) = (k.size * 0.5, k.size.y, k.seed());
    let n = (420.0 * k.size.x.max(k.size.z)).clamp(60.0, 2500.0) as usize;
    let mut m = RawMesh::default();
    let mat = m.material("reed");
    for _ in 0..n {
        let (a, d) = (k.r() * TAU, k.r().sqrt());
        let at = V(a.cos() * h.x * d * 0.8, 0.0, a.sin() * h.z * d * 0.8);
        let high = tall * (0.55 + 0.42 * k.r()) * (1.0 - 0.25 * d);
        let turn = a + 1.2 * k.s();
        let lean = V(turn.cos(), 0.0, turn.sin()) * high * (0.10 + 0.22 * k.r());
        let across = V(-turn.sin(), 0.0, turn.cos()) * (0.005 + 0.004 * k.r());
        let (tone, from) = (0.5 + 0.5 * fbm(at.x * 2.0, at.z * 2.0, 2, seed), m.vertices.len() as u32);
        let steps = 5;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let p = at + lean * t * t + V(0.0, high * t * (1.0 - 0.06 * t), 0.0);
            let nrm = pack_normal((Vec3::Y * 0.8 + lean.normalize_or(Vec3::X) * 0.4).normalize());
            let c = [0.35 + 0.65 * t, 0.0, tone, 0.16 * tall * t * t].map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8);
            for s in [-1.0, 1.0] {
                let pos = (p + across * s * (1.0 - t).max(0.04).sqrt()).into();
                m.vertices.push(Vertex { pos, normal: nrm, color: c, ..Default::default() });
            }
            if i > 0 {
                let b = from + 2 * i as u32;
                m.indices.extend([b - 2, b - 1, b + 1, b - 2, b + 1, b]);
                m.tri_material.extend([mat; 2]);
            }
        }
    }
    k.inside(Affine3A::IDENTITY, |k| k.add(m));
    k.key("wind = true");
}
