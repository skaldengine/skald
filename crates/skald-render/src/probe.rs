//! Nachsehen, was im letzten Bild steht: je Bildpunkt Ding, Entfernung, Richtung der Fläche, Farbe und Licht.
//! Nur auf Abruf, das laufende Spiel kostet es nichts.
use crate::Renderer;
use anyhow::{Context, Result};
use glam::{Mat4, Vec2, Vec3, Vec4};
use skald_gpu::{Buffer, Image, gpu_location_readback};

/// Mit dieser Nummer beginnt jede Aufnahme, siehe [`Renderer::steady`]
const START: u64 = 1024;
/// Vordere Grenze des Bildes, wie in `frame/eye.rs`
const NEAR: f32 = 0.05;
/// Das Ding in seinem Wort in der Liste der Cluster, darüber steht anderes: `thing_of` in cluster.slang
const THING: u32 = 0x1f_ffff;

/// Das letzte Bild in Renderauflösung, zeilenweise von links oben
pub struct Seen {
    pub w: u32,
    pub h: u32,
    /// Platz in `View::instances`, `NOTHING` = Himmel, dahinter: Kopie aus einem Feld
    pub thing: Vec<u32>,
    /// Abstand zur Kamera entlang der Blickrichtung, unendlich = Himmel
    pub depth: Vec<f32>,
    /// Fläche des Dreiecks, zeigt zur Kamera
    pub normal: Vec<Vec3>,
    /// Farbe des Materials ohne Licht, linear
    pub albedo: Vec<[f32; 3]>,
    /// Trifft die Sonne diese Stelle? 0 bis 1
    pub sun: Vec<f32>,
    pub cam: Vec3,
    inv: Mat4,
    to: Mat4,
}
pub const NOTHING: u32 = u32::MAX;

impl Renderer {
    /// Ab jetzt fallen die Zufallszahlen wie bei jeder anderen Aufnahme. Danach gehört ein Schnitt.
    pub fn steady(&mut self) {
        self.n = START;
        // Sonst hinge das Bild davon ab, was vorher zu sehen war
        self.forget_light();
    }
    /// Für das gemittelte Vergleichsbild (`reference` = 2): Das Mittel beginnt neu, was verdeckt ist und wie das Licht
    /// fällt, bleibt bekannt. Die Zufallszahlen sind danach jedes Mal dieselben, wenn bis dahin gerade viele Bilder
    /// gezeichnet wurden.
    pub fn average(&mut self) {
        self.n = START + ((self.n ^ START) & 1);
        self.passes.upscale.forget();
    }
    /// Das nächste Bild ersetzt das letzte: gleiche Nummer, gleiche Zufallszahlen
    pub fn once_more(&mut self) {
        self.n -= 1;
    }
    /// Zwischenbilder des letzten Bildes holen. Wartet auf die Karte.
    pub fn seen(&self) -> Result<Seen> {
        let t = self.t.as_ref().context("no frame has been rendered yet")?;
        let g = t.rays.as_ref().context("this frame has no images of surfaces")?;
        let cur = (self.n.wrapping_sub(1) & 1) as usize;
        let [w, h] = t.res;
        let n = (w * h) as usize;
        let images: [(&Image, usize); 5] =
            [(&t.vis, 4), (&t.depth[cur], 4), (&g.normal[cur], 8), (&g.albedo, 4), (&g.work[1][2], 4)];
        let list = self.passes.visible().context("this frame has no list of what it shows")?;
        let cmd = self.gpu.begin()?;
        let hold = |size: usize| self.gpu.buffer("seen", size as u64, gpu_location_readback());
        let clusters = hold(list.size as usize)?;
        cmd.copy_buffer(list, 0, &clusters, 0, list.size);
        let back = images.map(|(i, b)| hold(n * b).inspect(|b| cmd.copy_to_buffer(i, b)));
        self.gpu.submit(cmd, None)?;
        self.gpu.wait_submitted()?;
        let back: Vec<Buffer> = back.into_iter().collect::<Result<_>>()?;
        let words = |i: usize| bytemuck::cast_slice::<u8, u32>(&back[i].read()[..n * 4]);
        let owners: &[[u32; 2]] = bytemuck::cast_slice(&clusters.read()[..list.size as usize]);
        let quads: &[[u16; 4]] = bytemuck::cast_slice(&back[2].read()[..n * 8]);
        let color = |v: &u32| [0, 8, 16].map(|s| linear((v >> s & 255) as f32 / 255.0));
        let thing = |v: &u32| if *v == 0 { NOTHING } else { owners[(*v - 1) as usize >> 7][0] & THING };
        let seen = Seen {
            w,
            h,
            thing: words(0).iter().map(thing).collect(),
            depth: words(1).iter().map(|v| NEAR / f32::from_bits(*v)).collect(),
            normal: quads.iter().map(|q| octahedron(q[2], q[3])).collect(),
            albedo: words(3).iter().map(color).collect(),
            sun: words(4).iter().map(|v| half::f16::from_bits(*v as u16).to_f32()).collect(),
            cam: self.last.cam,
            inv: self.last.inv,
            to: self.last.inv.inverse(),
        };
        back.into_iter().chain([clusters]).for_each(|b| self.gpu.destroy_buffer(b));
        Ok(seen)
    }
}
impl Renderer {
    /// Bewegung des letzten Bildes: wo jeder Bildpunkt vorher war, in Teilen des Bildes. Wartet auf die Karte.
    pub fn movement(&self) -> Result<Vec<[f32; 2]>> {
        let t = self.t.as_ref().context("no frame has been rendered yet")?;
        let parts = if t.motion.format == skald_gpu::vk::Format::R16G16_SFLOAT { 2 } else { 4 };
        self.fetch(&t.motion, parts as u64 * 2, |b| {
            let v: &[u16] = bytemuck::cast_slice(b);
            v.chunks_exact(parts).map(|m| [m[0], m[1]].map(|h| half::f16::from_bits(h).to_f32())).collect()
        })
    }
    /// Wo im letzten Bild Wasser zu sehen ist
    pub fn water(&self) -> Result<Vec<bool>> {
        let t = self.t.as_ref().context("no frame has been rendered yet")?;
        self.fetch(&t.mask, 2, |b| b.chunks_exact(2).map(|m| m[1] > 0).collect())
    }
    fn fetch<T>(&self, i: &Image, bytes: u64, f: impl FnOnce(&[u8]) -> T) -> Result<T> {
        let size = i.w() as u64 * i.h() as u64 * bytes;
        let b = self.gpu.buffer("seen", size, gpu_location_readback())?;
        let cmd = self.gpu.begin()?;
        cmd.copy_to_buffer(i, &b);
        self.gpu.submit(cmd, None)?;
        self.gpu.wait_submitted()?;
        let v = f(&b.read()[..size as usize]);
        self.gpu.destroy_buffer(b);
        Ok(v)
    }
}
fn linear(s: f32) -> f32 {
    if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}
/// Gegenstück zu `oct_dec` in math.slang
fn octahedron(x: u16, y: u16) -> Vec3 {
    let e = Vec2::new(x as f32, y as f32) / 65535.0 * 2.0 - 1.0;
    let mut v = Vec3::new(e.x, e.y, 1.0 - e.x.abs() - e.y.abs());
    let t = (-v.z).max(0.0);
    v.x -= t.copysign(v.x);
    v.y -= t.copysign(v.y);
    v.normalize_or(Vec3::Y)
}

impl Seen {
    /// Eine 2D-Szene: `size` Meter um das Ziel der Kamera, von vorn gesehen
    pub fn flat([w, h]: [u32; 2], size: [f32; 2], cam: &crate::Camera, thing: Vec<u32>, depth: Vec<f32>) -> Self {
        let n = thing.len();
        let eye = cam.target.with_z(9.0);
        let half = Vec2::from(size) * 0.5;
        let to = glam::Mat4::orthographic_rh(-half.x, half.x, half.y, -half.y, 0.0, 100.0)
            * glam::Mat4::look_to_rh(eye, Vec3::NEG_Z, Vec3::Y);
        Self {
            w,
            h,
            thing,
            depth,
            normal: vec![Vec3::Z; n],
            albedo: vec![[0.5; 3]; n],
            sun: vec![0.0; n],
            cam: eye,
            inv: to.inverse(),
            to,
        }
    }
    /// Richtung, in die ein Bildpunkt blickt
    pub fn ray(&self, x: u32, y: u32) -> Vec3 {
        let u = Vec2::new((x as f32 + 0.5) / self.w as f32, (y as f32 + 0.5) / self.h as f32) * 2.0 - 1.0;
        let p = self.inv * Vec4::new(u.x, u.y, 1e-3, 1.0);
        (p.truncate() / p.w - self.cam).normalize_or(Vec3::NEG_Z)
    }
    /// Blickrichtung der Bildmitte
    pub fn ahead(&self) -> Vec3 {
        (self.ray(self.w / 2 - 1, self.h / 2 - 1) + self.ray(self.w / 2, self.h / 2)).normalize_or(Vec3::NEG_Z)
    }
    /// Abstand zur Kamera entlang des Sehstrahls
    pub fn dist(&self, x: u32, y: u32, ahead: Vec3) -> f32 {
        self.depth[(y * self.w + x) as usize] / self.ray(x, y).dot(ahead).max(1e-3)
    }
    /// Ort in der Welt, `None` = Himmel
    pub fn place(&self, x: u32, y: u32, ahead: Vec3) -> Option<Vec3> {
        let d = self.dist(x, y, ahead);
        d.is_finite().then(|| self.cam + self.ray(x, y) * d)
    }
    /// Bildpunkt und Tiefe eines Ortes, `None` = hinter der Kamera oder außerhalb
    pub fn project(&self, p: Vec3) -> Option<(u32, u32, f32)> {
        let q = self.to * p.extend(1.0);
        let u = (q.truncate().truncate() / q.w * 0.5 + 0.5) * Vec2::new(self.w as f32, self.h as f32);
        let inside = q.w > NEAR && u.x >= 0.0 && u.y >= 0.0 && u.x < self.w as f32 && u.y < self.h as f32;
        inside.then(|| (u.x as u32, u.y as u32, q.w))
    }
}
