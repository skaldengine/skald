//! Einfacher Festkörper zu einem Modell. Von sechs Seiten betrachtet sieht man, ob es ein Kasten, eine Kugel oder eine
//! Säule ist. Passt nichts davon, gelten seine Dreiecke selbst.
use super::material::{list, num};
use glam::Vec3;
use skald_asset::RawMesh;

/// Felder je Kante einer Ansicht
const N: usize = 32;
/// So weit darf die Oberfläche im Mittel abweichen, als Anteil der halben Länge
const NEAR: f32 = 0.045;

/// Was in `collider` steht
#[derive(Clone, PartialEq, Debug)]
pub struct Solid {
    pub shape: &'static str,
    size: Vec<f32>,
    offset: Vec3,
}
impl Solid {
    pub const NONE: Self = Self::plain("none");
    pub const MESH: Self = Self::plain("mesh");
    pub const fn plain(shape: &'static str) -> Self {
        Self { shape, size: vec![], offset: Vec3::ZERO }
    }
    /// Zeile für ein Ding. Leer, wenn man hindurchgeht
    pub fn line(&self) -> String {
        if *self == Self::NONE {
            return String::new();
        }
        let mut t = format!("collider = {{ shape = \"{}\"", self.shape);
        if !self.size.is_empty() {
            t += &format!(", size = {}", list(&self.size));
        }
        if self.offset.abs().max_element() > 5e-4 {
            t += &format!(", offset = {}", list(&self.offset.to_array()));
        }
        t + " }\n"
    }
    /// Teil eines Satzes
    pub fn says(&self) -> String {
        match self.shape {
            "none" => "nothing to collide with, because it is a plant".into(),
            "mesh" => "its own triangles to collide with".into(),
            s => format!("a {s} to collide with"),
        }
    }
}

/// `leaf`: Ist das Material mit dieser Nummer ausgeschnittenes Blattwerk?
pub fn fit(m: &RawMesh, leaf: impl Fn(u32) -> bool) -> Solid {
    if m.tri_material.iter().any(|t| leaf(*t)) {
        return trunk(m, leaf);
    }
    let (lo, hi) = super::store::bounds(m);
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let long = half.max_element();
    // Ein Haus mit Tür sieht von außen fast wie ein Kasten aus, soll aber innen hohl bleiben
    if !(1e-4..1e5).contains(&long) || long > 2.0 && m.tri_material.len() > 200 {
        return Solid::MESH;
    }
    let see = Views::new(m, mid, half);
    let round = |a: f32, b: f32, by: f32| (a - b).abs() < by * a.max(b);
    let mut all = vec![(see.error(|_, _, _| Want::At(1.0)), "box")];
    if round(half.x, half.z, 0.08) {
        let tube = |axis: usize, u: f32, v: f32| match axis {
            1 => disc(u.hypot(v), 1.0),
            0 => Want::At((1.0 - v * v).max(0.0).sqrt()),
            _ => Want::At((1.0 - u * u).max(0.0).sqrt()),
        };
        all.push((see.error(tube), "cylinder"));
        if round(half.x, half.y, 0.08) {
            let ball = |_, u: f32, v: f32| disc(u.hypot(v), (1.0 - u * u - v * v).max(0.0).sqrt());
            all.push((see.error(ball), "sphere"));
        }
    }
    let best = all.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).filter(|b| b.0 < NEAR);
    let half = half.max(Vec3::splat(0.01));
    let r = half.x.max(half.z);
    match best {
        Some((_, "box")) => Solid { shape: "box", size: half.to_array().into(), offset: mid },
        Some((_, "sphere")) => Solid { shape: "sphere", size: vec![r], offset: mid },
        Some(_) => Solid { shape: "cylinder", size: vec![r, half.y], offset: mid },
        None => Solid::MESH,
    }
}
/// Was man an einer Stelle der Ansicht erwartet
enum Want {
    /// Oberfläche so weit vor und hinter der Mitte
    At(f32),
    Nothing,
    /// Am Rand entscheidet der Zufall
    Any,
}
fn disc(r: f32, at: f32) -> Want {
    match r {
        r if r < 0.92 => Want::At(at),
        r if r > 1.08 => Want::Nothing,
        _ => Want::Any,
    }
}
/// Ansichten entlang der drei Achsen, je Feld die hinterste und die vorderste Stelle. Das Modell reicht von −1 bis 1
struct Views {
    of: Vec<(usize, Vec<Option<[f32; 2]>>)>,
    /// Gewicht je Achse: Abweichungen zählen in Metern, nicht in Anteilen
    weight: Vec3,
}
impl Views {
    fn new(m: &RawMesh, mid: Vec3, half: Vec3) -> Self {
        let weight = half / half.max_element();
        // Durch etwas Flaches sieht man nur von vorne, von der Seite trifft man nichts
        let flat = (0..3).find(|a| weight[*a] < 0.02);
        let axes: Vec<usize> = flat.map_or(vec![0, 1, 2], |a| vec![a]);
        let mut of: Vec<_> = axes.into_iter().map(|a| (a, vec![None; N * N])).collect();
        let unit = half.max(Vec3::splat(1e-6)).recip();
        for t in m.indices.chunks_exact(3) {
            let p = [0, 1, 2].map(|k| (Vec3::from(m.vertices[t[k] as usize].pos) - mid) * unit);
            of.iter_mut().for_each(|(a, v)| draw(v, *a, p));
        }
        Self { of, weight }
    }
    /// Mittlere Abweichung von einer gedachten Form
    fn error(&self, want: impl Fn(usize, f32, f32) -> Want) -> f32 {
        let (mut sum, mut n) = (0.0, 0.0);
        for (a, v) in &self.of {
            for (i, got) in v.iter().enumerate() {
                sum += match (got, want(*a, middle(i % N), middle(i / N))) {
                    (_, Want::Any) => continue,
                    (None, Want::Nothing) => 0.0,
                    (Some([lo, hi]), Want::At(h)) => ((hi - h).abs() + (lo + h).abs()) * 0.5 * self.weight[*a],
                    _ => 1.0,
                };
                n += 1.0;
            }
        }
        if n > 0.0 { sum / n } else { 1.0 }
    }
}
fn middle(i: usize) -> f32 {
    (2 * i + 1) as f32 / N as f32 - 1.0
}
/// Ein Dreieck in eine Ansicht zeichnen
fn draw(view: &mut [Option<[f32; 2]>], axis: usize, p: [Vec3; 3]) {
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let q = p.map(|p| [p[u], p[v]]);
    let side = |a: [f32; 2], b: [f32; 2], x: f32, y: f32| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
    let all = side(q[0], q[1], q[2][0], q[2][1]);
    if all.abs() < 1e-9 {
        return;
    }
    // Felder, deren Mitte im Rechteck um das Dreieck liegt
    let range = |k: usize| {
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), q| (a.min(q[k]), b.max(q[k])));
        let at = |x: f32| (x + 1.0) * N as f32 * 0.5 - 0.5;
        (at(lo) - 1e-3).ceil().max(0.0) as usize..((at(hi) + 1e-3).floor() + 1.0).clamp(0.0, N as f32) as usize
    };
    for j in range(1) {
        for i in range(0) {
            let (x, y) = (middle(i), middle(j));
            let w = [side(q[1], q[2], x, y), side(q[2], q[0], x, y), side(q[0], q[1], x, y)].map(|w| w / all);
            if w.iter().all(|w| *w > -1e-3) {
                let at = p[0][axis] * w[0] + p[1][axis] * w[1] + p[2][axis] * w[2];
                let o = view[j * N + i].get_or_insert([at, at]);
                *o = [o[0].min(at), o[1].max(at)];
            }
        }
    }
}
/// Eine Pflanze ist weich, nur ihr Stamm nicht
fn trunk(m: &RawMesh, leaf: impl Fn(u32) -> bool) -> Solid {
    let wood = m.indices.chunks_exact(3).zip(&m.tri_material).filter(|(_, t)| !leaf(**t));
    let p: Vec<Vec3> = wood.flat_map(|(c, _)| c).map(|i| m.vertices[*i as usize].pos.into()).collect();
    let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
    let tall = hi - lo;
    if p.is_empty() || tall < 0.8 {
        return Solid::NONE;
    }
    let foot: Vec<Vec3> = p.iter().filter(|p| p.y <= lo + (tall * 0.25).min(2.0)).copied().collect();
    let mid = foot.iter().sum::<Vec3>() / foot.len() as f32;
    let mut wide: Vec<f32> = foot.iter().map(|p| (p.x - mid.x).hypot(p.z - mid.z)).collect();
    wide.sort_by(f32::total_cmp);
    // Wurzeln stehen weiter vor als der Stamm
    let r = wide[wide.len() * 3 / 4].max(0.03);
    if r > 0.2 * tall {
        return Solid::NONE;
    }
    let h = (tall * 0.7).min(4.0) * 0.5;
    Solid { shape: "cylinder", size: vec![r, h], offset: Vec3::new(mid.x, lo + h, mid.z) }
}
/// Kurz für eine Zeile je Gegenstand
impl std::fmt::Display for Solid {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.shape {
            "none" => write!(f, "no collider"),
            s => write!(f, "collider {s}{}", self.size.iter().map(|x| format!(" {}", num(*x))).collect::<String>()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::Vertex;
    use std::f32::consts::TAU;

    /// Zwischen zwei Ringen Vierecke, `ring` sagt Radius und Höhe
    fn lathe(m: &mut RawMesh, ring: &[(f32, f32)], n: u32, tri: u32) {
        let from = m.vertices.len() as u32;
        for (r, y) in ring {
            for k in 0..n {
                let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
                m.vertices.push(Vertex {
                    pos: [c * r, *y, s * r],
                    normal: 0,
                    tangent: 0,
                    uv: [0.0; 2],
                    color: [255; 4],
                });
            }
        }
        for j in 0..ring.len() as u32 - 1 {
            for k in 0..n {
                let at = |j: u32, k: u32| from + j * n + k % n;
                m.indices.extend([at(j, k), at(j, k + 1), at(j + 1, k), at(j + 1, k), at(j, k + 1), at(j + 1, k + 1)]);
                m.tri_material.extend([tri; 2]);
            }
        }
    }
    fn of(ring: &[(f32, f32)], n: u32) -> Solid {
        let mut m = RawMesh::default();
        lathe(&mut m, ring, n, 0);
        fit(&m, |_| false)
    }
    fn near(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.02)
    }
    #[test]
    fn simple_shapes_are_recognised() {
        // Ein Kasten übereck: Entlang der Achsen gemessen wäre er viel zu groß
        let b = of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 4);
        assert_eq!(b.shape, "mesh", "it stands on its edge, a box would be too large");
        let c = of(&[(0.0, 0.0), (0.5, 0.0), (0.5, 3.0), (0.0, 3.0)], 24);
        assert!(
            c.shape == "cylinder" && near(&c.size, &[0.5, 1.5]) && near(&c.offset.to_array(), &[0.0, 1.5, 0.0]),
            "{c:?}"
        );
        let ball: Vec<_> = (0..=16).map(|k| (k as f32 / 32.0 * TAU).sin_cos()).collect();
        let b = of(&ball, 24);
        assert!(b.shape == "sphere" && near(&b.size, &[1.0]), "{b:?}");
        // Eine halbe Kugel, unten offen
        assert_eq!(of(&ball[..9], 24).shape, "mesh");
        assert_eq!(c.line(), "collider = { shape = \"cylinder\", size = [0.5, 1.5], offset = [0, 1.5, 0] }\n");
    }
    fn block(m: &mut RawMesh, lo: Vec3, hi: Vec3) {
        let from = m.vertices.len() as u32;
        for k in 0..8 {
            let pos = [0, 1, 2].map(|a| if k >> a & 1 == 1 { hi[a] } else { lo[a] });
            m.vertices.push(Vertex { pos, normal: 0, tangent: 0, uv: [0.0; 2], color: [255; 4] });
        }
        for [a, b, c, d] in [[0, 1, 2, 3], [4, 5, 6, 7], [0, 1, 4, 5], [2, 3, 6, 7], [0, 2, 4, 6], [1, 3, 5, 7]] {
            m.indices.extend([a, b, c, c, b, d].map(|i: u32| i + from));
            m.tri_material.extend([0; 2]);
        }
    }
    #[test]
    fn a_crate_is_a_box_and_a_table_is_not() {
        let mut m = RawMesh::default();
        block(&mut m, Vec3::new(-0.4, 0.0, 0.0), Vec3::new(0.4, 0.5, 0.6));
        let b = fit(&m, |_| false);
        assert!(
            b.shape == "box" && near(&b.size, &[0.4, 0.25, 0.3]) && near(&b.offset.to_array(), &[0.0, 0.25, 0.3]),
            "{b:?}"
        );
        let mut m = RawMesh::default();
        block(&mut m, Vec3::new(-0.8, 0.7, -0.4), Vec3::new(0.8, 0.75, 0.4));
        for (x, z) in [(-0.75, -0.35), (0.7, -0.35), (-0.75, 0.3), (0.7, 0.3)] {
            block(&mut m, Vec3::new(x, 0.0, z), Vec3::new(x + 0.05, 0.7, z + 0.05));
        }
        assert_eq!(fit(&m, |_| false), Solid::MESH);
        let mut m = RawMesh::default();
        block(&mut m, Vec3::new(-1.0, 0.0, -0.01), Vec3::new(1.0, 1.5, 0.01));
        assert_eq!(fit(&m, |_| false).shape, "box", "a board");
    }
    #[test]
    fn of_a_tree_only_the_trunk_is_hard() {
        let mut m = RawMesh::default();
        lathe(&mut m, &[(0.2, 0.0), (0.15, 5.0)], 8, 0);
        lathe(&mut m, &[(2.0, 3.0), (2.5, 5.0), (0.1, 7.0)], 8, 1);
        let t = fit(&m, |t| t == 1);
        assert!(t.shape == "cylinder" && t.size[0] < 0.25 && near(&t.size[1..], &[1.75]), "{t:?}");
        let mut m = RawMesh::default();
        lathe(&mut m, &[(0.4, 0.0), (0.5, 0.6)], 8, 0);
        assert_eq!(fit(&m, |_| true), Solid::NONE, "grass");
    }
}
