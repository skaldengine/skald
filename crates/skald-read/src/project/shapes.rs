//! Einfache Formen, die andere Engines selbst rechnen und die deshalb in keiner Datei stehen: Kasten, Kugel, Säule,
//! Kapsel, Fläche, Ring. Meter, y nach oben, Dreiecke von außen gegen den Uhrzeiger.
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// So viele Ecken hat ein Kreis
const ROUND: u32 = 32;

#[derive(Default, Debug)]
pub struct Shape {
    pub pos: Vec<Vec3>,
    pub nor: Vec<Vec3>,
    pub uv: Vec<Vec2>,
    pub idx: Vec<u32>,
}
impl Shape {
    /// Viereck um `mid`, `u` und `v` sind die halben Kanten nach rechts und oben
    fn quad(&mut self, mid: Vec3, u: Vec3, v: Vec3) {
        let from = self.pos.len() as u32;
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            self.pos.push(mid + u * a + v * b);
            self.nor.push(u.cross(v).normalize_or(Vec3::Y));
            self.uv.push(Vec2::new(a * 0.5 + 0.5, 0.5 - b * 0.5));
        }
        self.idx.extend([0, 1, 2, 0, 2, 3].map(|k| k + from));
    }
    /// Um die Senkrechte gedreht. `ring`: von unten nach oben Radius, Höhe und Normale nach außen und oben
    fn lathe(&mut self, ring: &[(f32, f32, Vec2)]) {
        let from = self.pos.len() as u32;
        let rows = ring.len().max(2) - 1;
        for (j, (r, y, n)) in ring.iter().enumerate() {
            for k in 0..=ROUND {
                let (s, c) = (k as f32 / ROUND as f32 * TAU).sin_cos();
                self.pos.push(Vec3::new(s * r, *y, c * r));
                self.nor.push(Vec3::new(s * n.x, n.y, c * n.x));
                self.uv.push(Vec2::new(k as f32 / ROUND as f32, 1.0 - j as f32 / rows as f32));
            }
        }
        for j in 0..ring.len().saturating_sub(1) as u32 {
            for k in 0..ROUND {
                let at = |j: u32, k: u32| from + j * (ROUND + 1) + k;
                self.idx.extend([at(j, k), at(j, k + 1), at(j + 1, k + 1)]);
                self.idx.extend([at(j, k), at(j + 1, k + 1), at(j + 1, k)]);
            }
        }
        self.clean();
    }
    /// Dreiecke ohne Fläche, wie sie an den Polen entstehen
    fn clean(&mut self) {
        let all = std::mem::take(&mut self.idx);
        let area = |t: &[u32]| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| self.pos[i as usize]);
            (b - a).cross(c - a).length()
        };
        self.idx = all.chunks_exact(3).filter(|t| area(t) > 1e-10).flatten().copied().collect();
    }
}
/// Kasten mit diesen ganzen Kanten um den Ursprung
pub fn cube(size: Vec3) -> Shape {
    let (mut s, h) = (Shape::default(), size * 0.5);
    for (n, u) in [
        (Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_X, Vec3::Z),
        (Vec3::Y, Vec3::X),
        (Vec3::NEG_Y, Vec3::X),
        (Vec3::Z, Vec3::X),
        (Vec3::NEG_Z, Vec3::NEG_X),
    ] {
        s.quad(n * h, u * h, n.cross(u) * h);
    }
    s
}
/// Kugel oder, wenn die Höhe nicht passt, ein Ei
pub fn ball(radius: f32, height: f32) -> Shape {
    let mut s = Shape::default();
    let (r, h) = (radius.max(1e-4), (height * 0.5).max(1e-4));
    let ring: Vec<_> = (0..=ROUND / 2)
        .map(|k| {
            let (y, x) = (k as f32 / (ROUND / 2) as f32 * PI - FRAC_PI_2).sin_cos();
            (x.max(0.0) * r, y * h, Vec2::new(x.max(0.0) / r, y / h).normalize_or(Vec2::Y))
        })
        .collect();
    s.lathe(&ring);
    s
}
/// Säule oder Kegel um den Ursprung
pub fn tube(top: f32, bottom: f32, height: f32) -> Shape {
    let mut s = Shape::default();
    let h = height * 0.5;
    let side = Vec2::new(height, bottom - top).normalize_or(Vec2::X);
    s.lathe(&[(bottom, -h, side), (top, h, side)]);
    s.lathe(&[(0.0, -h, Vec2::NEG_Y), (bottom, -h, Vec2::NEG_Y)]);
    s.lathe(&[(top, h, Vec2::Y), (0.0, h, Vec2::Y)]);
    s
}
/// Kapsel, `height` von Pol zu Pol
pub fn capsule(radius: f32, height: f32) -> Shape {
    let mut s = Shape::default();
    let (r, mid) = (radius.max(1e-4), (height * 0.5 - radius).max(0.0));
    let half = ROUND / 4;
    let ring = (0..=half * 2 + 1).map(|k| {
        // Am Bauch stehen zwei Ringe übereinander
        let (step, up) = if k <= half { (k, -mid) } else { (k - 1, mid) };
        let (y, x) = (step as f32 / (half * 2) as f32 * PI - FRAC_PI_2).sin_cos();
        (x.max(0.0) * r, y * r + up, Vec2::new(x.max(0.0), y))
    });
    s.lathe(&ring.collect::<Vec<_>>());
    s
}
/// Fläche nach oben, `size` entlang x und z
pub fn plane(size: Vec2) -> Shape {
    let mut s = Shape::default();
    s.quad(Vec3::ZERO, Vec3::X * size.x * 0.5, Vec3::NEG_Z * size.y * 0.5);
    s
}
/// Fläche nach vorn, also nach +z
pub fn quad(size: Vec2) -> Shape {
    let mut s = Shape::default();
    s.quad(Vec3::ZERO, Vec3::X * size.x * 0.5, Vec3::Y * size.y * 0.5);
    s
}
/// Dreieckiges Dach, `ridge`: wo der First liegt, 0 links bis 1 rechts
pub fn prism(size: Vec3, ridge: f32) -> Shape {
    let (mut s, h) = (Shape::default(), size * 0.5);
    let (l, r, t) = (Vec2::new(-h.x, -h.y), Vec2::new(h.x, -h.y), Vec2::new(size.x * ridge - h.x, h.y));
    for (a, b) in [(l, r), (r, t), (t, l)] {
        let (mid, u) = ((a + b) * 0.5, (b - a) * 0.5);
        s.quad(mid.extend(0.0), u.extend(0.0), Vec3::Z * h.z);
    }
    for (z, all) in [(h.z, [l, r, t]), (-h.z, [r, l, t])] {
        let from = s.pos.len() as u32;
        for p in all {
            s.pos.push(p.extend(z));
            s.nor.push(Vec3::Z * z.signum());
            s.uv.push(Vec2::new(p.x / size.x.max(1e-6) + 0.5, 0.5 - p.y / size.y.max(1e-6)));
        }
        s.idx.extend([from, from + 1, from + 2]);
    }
    s
}
/// Ring um die Senkrechte
pub fn torus(inner: f32, outer: f32) -> Shape {
    let mut s = Shape::default();
    let (mid, r) = ((inner + outer) * 0.5, (outer - inner).abs() * 0.5);
    let ring: Vec<_> = (0..=ROUND / 2)
        .map(|k| {
            // Von innen unten herum nach außen und oben zurück
            let (y, x) = (k as f32 / (ROUND / 2) as f32 * TAU - PI).sin_cos();
            (mid + x * r, y * r, Vec2::new(x, y))
        })
        .collect();
    s.lathe(&ring);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Rauminhalt. Nur wenn alle Dreiecke nach außen zeigen, stimmt er
    fn volume(s: &Shape) -> f32 {
        let p = |i: u32| s.pos[i as usize];
        s.idx.chunks_exact(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0).sum()
    }
    #[test]
    fn every_shape_is_closed_and_faces_outwards() {
        let near = |s: Shape, v: f32| {
            let got = volume(&s);
            assert!((got - v).abs() < 0.05 * v, "{got} instead of {v}");
            for t in s.idx.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| s.pos[i as usize]);
                let n = t.iter().map(|i| s.nor[*i as usize]).sum::<Vec3>();
                assert!((b - a).cross(c - a).dot(n) > 0.0, "a normal points inwards");
            }
            assert!(s.nor.iter().all(|n| (n.length() - 1.0).abs() < 1e-3) && s.uv.len() == s.pos.len());
        };
        near(cube(Vec3::new(1.0, 2.0, 3.0)), 6.0);
        near(ball(0.5, 1.0), PI / 6.0);
        near(tube(0.5, 0.5, 2.0), PI * 0.5);
        near(tube(0.0, 1.0, 3.0), PI);
        near(capsule(0.5, 2.0), PI * 0.25 + PI / 6.0);
        near(prism(Vec3::new(2.0, 1.0, 3.0), 0.2), 3.0);
        near(torus(1.0, 2.0), 2.0 * PI * PI * 1.5 * 0.25);
    }
    #[test]
    fn planes_face_the_right_way() {
        assert!(plane(Vec2::splat(2.0)).nor.iter().all(|n| *n == Vec3::Y));
        assert!(quad(Vec2::ONE).nor.iter().all(|n| *n == Vec3::Z));
        assert_eq!(quad(Vec2::ONE).uv[3], Vec2::ZERO, "the picture starts at the top left");
    }
}
