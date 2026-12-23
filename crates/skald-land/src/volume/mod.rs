//! Höhlen, Bögen, Überhänge: wo eine Höhe je Stelle nicht reicht. Der Körper ist eine Funktion „wie tief im Fels“, aus
//! der ein Netz wird. Sie enthält den Boden selbst, darum gehen beide ineinander über.
mod mouth;
mod nets;
mod skin;

pub use nets::Shell;

use crate::{
    desc::{VolumeDesc, VolumeKind},
    land::{Land, Use},
    noise::{hash, smooth},
    tile::{QUADS, SIDE},
};
use anyhow::Result;
use glam::{Vec2, Vec3, Vec3Swizzles};
use mouth::{INNER, Mouth, OUTER};

#[derive(Clone, Debug)]
pub struct Volume {
    pub desc: VolumeDesc,
    points: Vec<[f32; 4]>,
    pub lo: Vec3,
    pub hi: Vec3,
    seed: u32,
    mouth: Mouth,
}
/// So weit reicht das Netz einer Höhle über ihren Rand auf den Boden hinaus
const RIM: f32 = 1.6;

impl Volume {
    pub fn new(d: &VolumeDesc, seed: u32, ground: impl Fn(Vec2) -> f32 + Sync) -> Result<Self> {
        let mut points = d.points()?;
        if d.above {
            points.iter_mut().for_each(|p| p[1] += ground(Vec2::new(p[0], p[2])));
        }
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for p in &points {
            let r = p[3] * (1.0 + d.rough * 0.5) + d.soft + RIM;
            let c = Vec3::new(p[0], p[1], p[2]);
            let r = Vec3::new(r, r * d.tall.max(0.2), r);
            (lo, hi) = (lo.min(c - r), hi.max(c + r));
        }
        let mut v = Self { desc: d.clone(), points, lo, hi, seed, mouth: Mouth::default() };
        if v.hollow() {
            v.mouth = Mouth::new(lo.xz(), hi.xz(), |p| v.opens(p.extend(ground(p)).xzy()));
            for p in v.mouth.around() {
                let p = p.extend(ground(p)).xzy();
                (v.lo, v.hi) = (v.lo.min(p - 1.0), v.hi.max(p + 1.0));
            }
        }
        Ok(v)
    }
    pub fn hollow(&self) -> bool {
        self.desc.kind == VolumeKind::Cave
    }
    /// Abstand zur Oberfläche des Rohrs oder Klumpens, innen negativ
    fn tube(&self, p: Vec3) -> f32 {
        let tall = self.desc.tall.max(0.2);
        let flat = |v: Vec3| Vec3::new(v.x, v.y / tall, v.z);
        let q = flat(p);
        let (mut d, mut near, mut floor) = (f32::MAX, f32::MAX, f32::MIN);
        let single = self.points.len() == 1 || self.desc.kind == VolumeKind::Rock;
        let count = if single { self.points.len() } else { self.points.len() - 1 };
        for i in 0..count {
            let a = self.points[i];
            let b = if single { a } else { self.points[i + 1] };
            let (pa, pb) = (flat(Vec3::new(a[0], a[1], a[2])), flat(Vec3::new(b[0], b[1], b[2])));
            let ab = pb - pa;
            let t = ((q - pa).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let r = a[3] + (b[3] - a[3]) * t;
            let one = (q - pa - ab * t).length() - r;
            if one < near {
                (near, floor) = (one, a[1] + (b[1] - a[1]) * t - r * tall * self.desc.floor);
            }
            d = soft_min(d, one, self.desc.soft * 0.6);
        }
        let r = self.points[0][3].max(0.1);
        let k = self.desc.rough * r;
        // Weit weg zählt nur, dass es weit ist
        if d > k + self.desc.soft + RIM {
            return d;
        }
        d += (fbm3(p / (r * 1.1), self.seed) * 0.5 + fbm3(p / (r * 0.3), self.seed ^ 77) * 0.16) * k;
        if self.hollow() && self.desc.floor < 1.0 {
            // Unter dem Boden der Höhle ist wieder Fels, nur ein wenig uneben, damit man darin gehen kann
            let up = p.y - floor - fbm3(Vec3::new(p.x, 0.0, p.z) / 2.6, self.seed ^ 5) * 0.12 * self.desc.rough;
            d = -soft_min(-d, up, 0.8);
        }
        d
    }
    /// Waagrechter Abstand zur Öffnung einer Höhle, darin 0. Weit weg unendlich
    pub fn away(&self, p: Vec2) -> f32 {
        if self.hollow() { self.mouth.away(p) } else { f32::MAX }
    }
    /// Boden der Höhle an einer Stelle, wo darüber Platz zum Stehen ist
    pub fn floor(&self, p: Vec2) -> Option<f32> {
        if !self.hollow() || p.cmplt(self.lo.xz()).any() || p.cmpgt(self.hi.xz()).any() {
            return None;
        }
        let air = |y: f32| self.tube(Vec3::new(p.x, y, p.y)) < 0.0;
        const STEP: f32 = 0.4;
        let count = ((self.hi.y - self.lo.y) / STEP) as usize;
        let k = (1..=count).find(|k| air(self.lo.y + *k as f32 * STEP))?;
        let (mut a, mut b) = (self.lo.y + (k - 1) as f32 * STEP, self.lo.y + k as f32 * STEP);
        for _ in 0..6 {
            let mid = (a + b) * 0.5;
            if air(mid) { b = mid } else { a = mid }
        }
        air(b + 0.8).then_some(b)
    }
    /// Boden und Decke der Höhle an einer Stelle
    pub fn room(&self, p: Vec2) -> Option<[f32; 2]> {
        let inside = |y: &f32| self.tube(Vec3::new(p.x, *y, p.y)) < 0.0;
        let all = || (0..).map(|k| self.lo.y + k as f32 * 0.05).take_while(|y| *y < self.hi.y);
        let over = p.cmpge(self.lo.xz()).all() && p.cmple(self.hi.xz()).all();
        let floor = all().find(inside).filter(|_| over && self.hollow())?;
        Some([floor, all().filter(inside).last()?])
    }
    /// Öffnet die Höhle hier die Oberfläche?
    pub fn opens(&self, p: Vec3) -> bool {
        self.hollow() && p.cmpge(self.lo).all() && p.cmple(self.hi).all() && self.tube(p) < -0.05
    }
    /// Fels positiv, Luft negativ. `ground`: wie tief unter dem Boden
    fn solid(&self, p: Vec3, ground: f32) -> f32 {
        let t = self.tube(p);
        if self.hollow() { soft_min(ground, t, self.desc.soft * 0.5) } else { -soft_min(-ground, t, self.desc.soft) }
    }
}
fn soft_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 || a == f32::MAX || b == f32::MAX {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
fn noise3(p: Vec3, seed: u32) -> f32 {
    let c = p.floor();
    let f = p - c;
    let u = f * f * (3.0 - 2.0 * f);
    let v = |i: i32, j: i32, k: i32| {
        let s = seed.wrapping_add(((c.z as i32).wrapping_add(k) as u32).wrapping_mul(0x9E37_79B1));
        (hash((c.x as i32).wrapping_add(i), (c.y as i32).wrapping_add(j), s) >> 8) as f32 / 8_388_608.0 - 1.0
    };
    let x = |j, k| v(0, j, k) + (v(1, j, k) - v(0, j, k)) * u.x;
    let y = |k| x(0, k) + (x(1, k) - x(0, k)) * u.y;
    y(0) + (y(1) - y(0)) * u.z
}
fn fbm3(p: Vec3, seed: u32) -> f32 {
    (0..3).fold((0.0, p, 0.57), |(s, q, a), k| (s + noise3(q, seed + k) * a, q * 2.03 + 5.3, a * 0.5)).0
}

impl Land {
    /// Boden der Höhle unter oder an dieser Stelle
    pub fn den(&self, p: Vec2) -> Option<f32> {
        self.volumes.iter().find_map(|v| v.floor(p))
    }
    /// Öffnet hier eine Höhle den Boden? Dann steht man auf ihrem Netz
    pub fn open(&self, p: Vec2) -> bool {
        let near = |v: &&Volume| p.cmpge(v.lo.xz()).all() && p.cmple(v.hi.xz()).all() && v.hollow();
        let mut all = self.volumes.iter().filter(near).peekable();
        if all.peek().is_none() {
            return false;
        }
        let h = self.height(p, self.desc.cell, Use::Walk);
        all.any(|v| v.opens(Vec3::new(p.x, h, p.y)))
    }
    pub(crate) fn holes(&self, lo: Vec2, cell: f32) -> Vec<u32> {
        // Aus der Ferne ist ein Loch kleiner als ein Feld
        if cell > 2.5 {
            return vec![];
        }
        let hi = lo + cell * QUADS as f32;
        let near = |v: &&Volume| v.hollow() && v.lo.xz().cmple(hi).all() && v.hi.xz().cmpge(lo).all();
        let all: Vec<&Volume> = self.volumes.iter().filter(near).collect();
        if all.is_empty() {
            return vec![];
        }
        let open: Vec<bool> = (0..SIDE * SIDE)
            .map(|k| {
                let p = lo + Vec2::new((k % SIDE) as f32, (k / SIDE) as f32) * cell;
                all.iter().any(|v| v.mouth.away(p) < INNER)
            })
            .collect();
        (0..QUADS * QUADS)
            .filter(|f| {
                let k = f / QUADS * SIDE + f % QUADS;
                open[k] && open[k + 1] && open[k + SIDE] && open[k + SIDE + 1]
            })
            .map(|f| f as u32)
            .collect()
    }
    /// Das Netz eines Körpers, in Weltkoordinaten
    pub fn shell(&self, v: &Volume) -> Shell {
        let cell = v.desc.cell.clamp(0.15, 4.0);
        let size = ((v.hi - v.lo) / cell).ceil().as_ivec3() + 3;
        // Höhen einmal je Spalte
        let (nx, nz) = (size.x as usize, size.z as usize);
        let at = |i: usize, k: usize| v.lo.xz() + (Vec2::new(i as f32, k as f32) - 1.0) * cell;
        let h: Vec<f32> = (0..nx * nz).map(|q| self.height(at(q % nx, q / nx), cell, Use::Walk)).collect();
        let steep = |i: usize, k: usize| {
            let g = |a: usize, b: usize, c: usize, d: usize| h[b * nx + a] - h[d * nx + c];
            let (x0, x1, z0, z1) = (i.saturating_sub(1), (i + 1).min(nx - 1), k.saturating_sub(1), (k + 1).min(nz - 1));
            let s = Vec2::new(g(x1, k, x0, k), g(i, z1, i, z0)) / (2.0 * cell);
            1.0 / (1.0 + s.length_squared()).sqrt()
        };
        let slant: Vec<f32> = (0..nx * nz).map(|q| steep(q % nx, q / nx)).collect();
        let flat = |p: Vec2| {
            let q = ((p - v.lo.xz()) / cell + 1.0).round().clamp(Vec2::ZERO, Vec2::new(nx as f32, nz as f32) - 1.0);
            slant[q.y as usize * nx + q.x as usize]
        };
        let ground = |i: usize, k: usize, y: f32| (h[k * nx + i] - y) * slant[k * nx + i];
        let solid = |i: usize, j: usize, k: usize| {
            let p = v.lo + (Vec3::new(i as f32, j as f32, k as f32) - 1.0) * cell;
            v.solid(p, ground(i, k, p.y))
        };
        let grid = [size.x as usize, size.y as usize, size.z as usize];
        let mut shell = nets::shell(grid, v.lo - cell, cell, solid);
        // Übrig bleibt, was der Körper verändert, dazu ein Rand auf dem Boden
        let keep: Vec<bool> = shell
            .points
            .iter()
            .map(|p| {
                let far = v.tube(*p);
                if v.hollow() {
                    // Der Boden über der Höhle bleibt der Kachel, nur um die Öffnung gehört er zum Netz
                    let h = self.height(p.xz(), cell, Use::Walk);
                    let ground = far > 0.05 && (h - p.y).abs() * flat(p.xz()) < cell * 0.6;
                    return if ground { v.mouth.away(p.xz()) < OUTER } else { far < RIM };
                }
                p.y - self.height(p.xz(), cell, Use::Walk) > -0.35 && far < v.desc.soft + 0.3
            })
            .collect();
        shell.retain(&keep);
        // Der Rand verschwindet knapp unter dem Boden, statt mit ihm zu flimmern
        for (p, n) in shell.points.iter_mut().zip(&shell.normals).filter(|_| v.hollow()) {
            let edge = smooth(INNER - 0.5, OUTER - 0.4, v.mouth.away(p.xz()));
            if v.tube(*p) > 0.05 {
                *p -= *n * 0.12 * edge;
            }
        }
        for p in shell.points.iter_mut().filter(|_| !v.hollow()) {
            let h = self.height(p.xz(), self.desc.cell, Use::Draw);
            let far = v.tube(*p);
            if (p.y - h).abs() < 0.3 && far > 0.0 {
                let edge = smooth(0.0, v.desc.soft.max(0.2), far);
                p.y = p.y + (h - 0.03 - p.y) * edge - 0.04 * edge;
            }
        }
        shell
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LandDesc, Sources};
    fn land(volume: &str) -> Land {
        let t = format!(
            "size = 256\ngrid = 2\nbase = 20\n[[layer]]\nkind = \"peak\"\nat = [0, 0]\nradius = 90\nheight = 40\n{volume}"
        );
        let d = LandDesc::parse(&[("a".into(), t)]).unwrap();
        Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap()
    }
    #[test]
    fn a_cave_opens_the_hill() {
        let l =
            land("[[volume]]\nkind = \"cave\"\nrough = 0.2\nrows = \"\"\"\n0 24 80 3\n0 25 40 4\n0 25 10 5\n\"\"\"");
        let v = &l.volumes[0];
        let s = l.shell(v);
        assert!(s.points.len() > 500, "{}", s.points.len());
        // Drinnen ist Luft: Boden unter den Füßen und eine Decke
        let under = s.points.iter().any(|p| p.xz().distance(Vec2::new(0.0, 12.0)) < 1.0 && p.y < 24.0);
        let above = s.points.iter().any(|p| p.xz().distance(Vec2::new(0.0, 12.0)) < 1.0 && p.y > 26.0);
        assert!(under && above);
        // Der Boden, auf dem etwas liegen kann, ist der des Netzes
        let floor = l.den(Vec2::new(0.0, 12.0)).unwrap();
        assert!(
            (v.room(Vec2::new(0.0, 12.0)).unwrap()[0] - floor).abs() < 0.1 && l.den(Vec2::new(30.0, 12.0)).is_none()
        );
        // Am Eingang ist der Boden offen, über der Kammer nicht
        assert!((50..90).any(|z| l.open(Vec2::new(0.0, z as f32))));
        assert!(!l.open(Vec2::new(0.0, 10.0)) && !l.open(Vec2::new(40.0, 60.0)));
        // Normalen zeigen in die Luft
        let wrong = |t: &&[u32; 3]| {
            let [a, b, c] = t.map(|i| s.points[i as usize]);
            let n = (b - a).cross(c - a);
            n.length() > 1e-6 && n.normalize().dot(s.normals[t[0] as usize]) < -0.2
        };
        // Nur an der Lippe des Eingangs, wo zwei Flächen in einem Würfel liegen, darf es anders sein
        assert!(s.tris.iter().filter(wrong).count() * 200 < s.tris.len());
    }
    #[test]
    fn an_arch_stands_above_the_ground() {
        let l = land("[[volume]]\nkind = \"arch\"\nrows = \"\"\"\n60 18 -60 3\n70 34 -66 2.5\n80 18 -72 3\n\"\"\"");
        let s = l.shell(&l.volumes[0]);
        assert!(s.points.iter().any(|p| p.y > 34.0));
        assert!(!l.open(Vec2::new(70.0, -66.0)));
    }
}
