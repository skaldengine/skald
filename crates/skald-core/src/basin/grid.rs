//! Das Raster eines Beckens: Grund, Wasserstand und Strömung je Zelle, und was man an einer Stelle abliest.
use glam::{Vec2, Vec3};

/// Dünner zählt eine Zelle als trocken, in Metern
pub const DRY: f32 = 0.002;
/// Hier steht eine Wand
pub const WALL: f32 = 1e5;

/// Alle Felder zeilenweise, `j * nx + i`. Strömung steht auf den Kanten: `u[k]` zwischen der Zelle und ihrer Nachbarin
/// in x, `w[k]` zu der in z.
#[derive(Default)]
pub struct Grid {
    pub nx: usize,
    pub nz: usize,
    pub cell: f32,
    pub corner: Vec2,
    /// Höhe des Grundes
    pub bed: Vec<f32>,
    /// Unterkante dessen, was darüber hängt: Tore, Decken, Stürze
    pub lid: Vec<f32>,
    /// Wassertiefe
    pub h: Vec<f32>,
    pub u: Vec<f32>,
    pub w: Vec<f32>,
    /// Durchfluss je Meter Kante im letzten Schritt
    pub qx: Vec<f32>,
    pub qz: Vec<f32>,
}
/// Was an einer Stelle der Oberfläche gilt
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Höhe des Spiegels
    pub y: f32,
    pub depth: f32,
    /// Geschwindigkeit des Wassers, y: wie schnell der Spiegel steigt
    pub flow: Vec3,
    pub normal: Vec3,
}

impl Grid {
    pub fn new(corner: Vec2, [nx, nz]: [usize; 2], cell: f32) -> Self {
        let f = |v: f32| vec![v; nx * nz];
        Self {
            nx,
            nz,
            cell,
            corner,
            bed: f(WALL),
            lid: f(f32::MAX),
            h: f(0.0),
            u: f(0.0),
            w: f(0.0),
            qx: f(0.0),
            qz: f(0.0),
        }
    }
    /// Mitte einer Zelle
    pub fn at(&self, i: usize, j: usize) -> Vec2 {
        self.corner + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * self.cell
    }
    /// Zelle unter einem Ort, falls er im Raster liegt
    pub fn cell_of(&self, p: Vec2) -> Option<(usize, usize)> {
        let u = (p - self.corner) / self.cell;
        (u.x >= 0.0 && u.y >= 0.0 && u.x < self.nx as f32 && u.y < self.nz as f32)
            .then_some((u.x as usize, u.y as usize))
    }
    /// Zellen im Rechteck, abgeschnitten am Rand
    pub fn cells(&self, lo: Vec2, hi: Vec2) -> impl Iterator<Item = (usize, usize)> + use<> {
        let a = ((lo - self.corner) / self.cell).floor();
        let b = ((hi - self.corner) / self.cell).floor();
        let span = |a: f32, b: f32, n: usize| {
            if b < 0.0 || a >= n as f32 { 0..0 } else { a.max(0.0) as usize..(b as usize + 1).min(n) }
        };
        let (x, z) = (span(a.x, b.x, self.nx), span(a.y, b.y, self.nz));
        z.flat_map(move |j| x.clone().map(move |i| (i, j)))
    }
    pub fn level(&self, k: usize) -> f32 {
        self.bed[k] + self.h[k]
    }
    /// Kubikmeter im ganzen Becken
    pub fn volume(&self) -> f64 {
        self.h.iter().map(|h| *h as f64).sum::<f64>() * (self.cell * self.cell) as f64
    }
    /// Oberfläche über einem Ort. Trockene Zellen zählen nicht mit: Bis an die Wand steht das Wasser waagrecht.
    pub fn surface(&self, p: Vec2) -> Option<Surface> {
        let (i, j) = self.cell_of(p)?;
        let k = j * self.nx + i;
        let own = self.h[k] > DRY;
        let u = ((p - self.corner) / self.cell - 0.5).max(Vec2::ZERO);
        let (a, b) = ((u.x as usize).min(self.nx - 2), (u.y as usize).min(self.nz - 2));
        let f = (u - Vec2::new(a as f32, b as f32)).clamp(Vec2::ZERO, Vec2::ONE);
        let (mut y, mut sum, mut q) = (0.0, 0.0, [0.0; 4]);
        for (n, (di, dj)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
            let c = (b + dj) * self.nx + a + di;
            let wx = if di == 1 { f.x } else { 1.0 - f.x };
            let wz = if dj == 1 { f.y } else { 1.0 - f.y };
            q[n] = f32::NAN;
            if self.h[c] > DRY {
                q[n] = self.level(c);
                y += q[n] * wx * wz;
                sum += wx * wz;
            }
        }
        if sum < 1e-4 || !own && y / sum < self.bed[k] {
            return None;
        }
        let y = y / sum;
        let or = |v: f32| if v.is_nan() { y } else { v };
        let [q0, q1, q2, q3] = q.map(or);
        let dx = ((q1 - q0) * (1.0 - f.y) + (q3 - q2) * f.y) / self.cell;
        let dz = ((q2 - q0) * (1.0 - f.x) + (q3 - q1) * f.x) / self.cell;
        let flow = self.flow(k);
        Some(Surface {
            y,
            depth: (y - self.bed[k]).max(0.0),
            flow: Vec3::new(flow.x, self.rise(k), flow.y),
            normal: Vec3::new(-dx, 1.0, -dz).normalize(),
        })
    }
    /// Strömung in der Mitte einer Zelle
    pub fn flow(&self, k: usize) -> Vec2 {
        let (l, b) =
            (if k % self.nx > 0 { self.u[k - 1] } else { 0.0 }, if k >= self.nx { self.w[k - self.nx] } else { 0.0 });
        Vec2::new(self.u[k] + l, self.w[k] + b) * 0.5
    }
    /// Meter je Sekunde, um die der Spiegel steigt
    pub fn rise(&self, k: usize) -> f32 {
        let (i, j) = (k % self.nx, k / self.nx);
        if i == 0 || j == 0 {
            return 0.0;
        }
        (self.qx[k - 1] - self.qx[k] + self.qz[k - self.nx] - self.qz[k]) / self.cell
    }
    /// Steht der Grund hier steiler als 55 Grad? Wände daneben zählen nicht
    pub fn steep(&self, k: usize) -> bool {
        let (i, j, limit) = (k % self.nx, k / self.nx, self.cell * 1.4);
        let inside = i > 0 && j > 0 && i + 1 < self.nx && j + 1 < self.nz;
        inside
            && [k - 1, k + 1, k - self.nx, k + self.nx]
                .iter()
                .any(|n| self.bed[*n] < WALL && (self.bed[*n] - self.bed[k]).abs() > limit)
    }
    /// Hängt das Wasser hier an der Wand, weit über dem Spiegel daneben? Es ist dort gerade hinaufgespritzt
    pub fn clings(&self, k: usize) -> bool {
        let near = [k - 1, k + 1, k - self.nx, k + self.nx];
        let low = near.iter().filter(|n| self.h[**n] > DRY).map(|n| self.bed[*n] + self.h[*n]).fold(f32::MAX, f32::min);
        self.bed[k] > low + 0.2
    }
    /// Spiegel des Wassers, das an diese trockene Zelle stößt, falls sie wie eine Wand daraus aufragt
    pub fn beside(&self, k: usize) -> Option<f32> {
        let (i, j) = (k % self.nx, k / self.nx);
        if i == 0 || j == 0 || i + 1 >= self.nx || j + 1 >= self.nz {
            return None;
        }
        let row = |k: usize| [k - 1, k, k + 1];
        let near = [row(k - self.nx), row(k), row(k + self.nx)].into_iter().flatten();
        let y = near.filter(|n| self.h[*n] > DRY).map(|n| self.level(n)).fold(f32::MIN, f32::max);
        (y > f32::MIN && self.bed[k] > y + self.cell.max(0.3)).then_some(y)
    }
    /// Steht hier ein Tor oder eine dünne Wand zwischen zwei verschieden hohen Spiegeln?
    pub fn bars(&self, k: usize) -> bool {
        let (i, j) = (k % self.nx, k / self.nx);
        if i < 2 || j < 2 || i + 2 >= self.nx || j + 2 >= self.nz {
            return false;
        }
        let shut = |k: usize, y: f32| self.lid[k] < y || self.bed[k] > y;
        [1, self.nx].iter().any(|step| {
            let side = |n: [usize; 2]| n.into_iter().find(|n| self.h[*n] > DRY && self.lid[*n] > self.level(*n));
            let (a, b) = (side([k - step, k - 2 * step]), side([k + step, k + 2 * step]));
            a.zip(b).is_some_and(|(a, b)| {
                let (a, b) = (self.level(a), self.level(b));
                (a - b).abs() > 0.1 && shut(k, a.max(b))
            })
        })
    }
    /// Bis zum Spiegel `y` füllen, ausgehend von einer Zelle und nur so weit, wie es zusammenhängt
    pub fn fill_from(&mut self, from: (usize, usize), y: f32) {
        let mut seen = vec![false; self.h.len()];
        let mut open = vec![from.1 * self.nx + from.0];
        while let Some(k) = open.pop() {
            if std::mem::replace(&mut seen[k], true) || self.bed[k] >= y {
                continue;
            }
            self.h[k] = y - self.bed[k];
            let (i, j) = (k % self.nx, k / self.nx);
            for (go, n) in [
                (i > 0, k.wrapping_sub(1)),
                (i + 1 < self.nx, k + 1),
                (j > 0, k.wrapping_sub(self.nx)),
                (j + 1 < self.nz, k + self.nx),
            ] {
                if go && !seen[n] {
                    open.push(n);
                }
            }
        }
    }
}
