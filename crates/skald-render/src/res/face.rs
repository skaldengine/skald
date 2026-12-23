//! Gesicht einer Figur auf der Karte: Stärke der Formziele, ihre Summe je Ecke und was sich an der Haut ändert.
use super::GpuMesh;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu};

/// Gegenstück: `Face` in shaders/face.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct FaceGpu {
    pub slot: u64,
    pub now: u64,
    pub prev: u64,
    pub pad: [u32; 2],
    pub folds: [f32; 16],
    pub wet: f32,
    pub tears: f32,
    pub flush: f32,
    pub pupil: f32,
}

/// Was das Spiel einem Gesicht vorgibt
#[derive(Clone, Debug, PartialEq)]
pub struct FaceLook {
    /// Stärke je Formziel, Reihenfolge wie in `MeshInfo::morph`
    pub morphs: Vec<f32>,
    /// Stärke der Faltengruppen
    pub folds: [f32; 16],
    pub wet: f32,
    pub tears: f32,
    pub flush: f32,
    pub pupil: f32,
}
impl Default for FaceLook {
    fn default() -> Self {
        Self { morphs: vec![], folds: [0.0; 16], wet: 0.0, tears: 0.0, flush: 0.0, pupil: 1.0 }
    }
}

/// Gesicht einer Figur
#[derive(Default)]
pub struct Face {
    pub look: FaceLook,
    /// Zwei Summen hintereinander: dieses und das letzte Bild
    buf: Option<Buffer>,
    /// Welche Hälfte zuletzt geschrieben wurde und ob sie etwas enthält
    half: usize,
    full: [bool; 2],
    /// Bild, in dem zuletzt gerechnet wurde
    last: u64,
    /// Es hatte ein Vorbild im Bild davor
    known: bool,
    /// Adresse von [`FaceGpu`] in diesem Bild
    pub at: u64,
    /// Summe dieses Bildes, 0 = kein Ziel aktiv
    pub sum: u64,
}
/// Bytes je Platz: Ort und Normale
const SLOT: u64 = 24;
/// Darunter ist ein Ziel nicht zu sehen
const FAINT: f32 = 5e-4;

impl Face {
    pub fn new(gpu: &Gpu, m: &GpuMesh) -> Result<Self> {
        let Some(info) = &m.info.morph else { return Ok(Self::default()) };
        let buf = gpu.gpu_buffer("face", (info.slots as u64 * SLOT).max(4) * 2)?;
        Ok(Self { buf: Some(buf), ..Default::default() })
    }
    pub fn free(&mut self, gpu: &Gpu) {
        self.buf.take().into_iter().for_each(|b| gpu.destroy_buffer(b));
    }
    /// Vor der Instanztabelle: Adressen für dieses Bild festlegen. `on`: nah genug, dass man die Mimik sieht
    pub fn prepare(&mut self, cmd: &Cmd, m: &GpuMesh, n: u64, fresh: bool, on: bool) {
        let mut g = FaceGpu {
            slot: m.morph_of,
            now: 0,
            prev: 0,
            pad: [0; 2],
            folds: self.look.folds,
            wet: self.look.wet,
            tears: self.look.tears,
            flush: self.look.flush,
            pupil: self.look.pupil,
        };
        if let (Some(b), Some(info)) = (&self.buf, &m.info.morph) {
            // Derselbe Augenblick noch einmal, aus einer anderen Kamera: Vorbild bleibt das Bild davor
            let again = self.last == n && self.sum != 0;
            let old = if again { 1 - self.half } else { self.half };
            self.half = 1 - old;
            let half = |k: usize| b.addr + k as u64 * info.slots as u64 * SLOT;
            self.full[self.half] = again && self.full[self.half] || on && self.active(info).next().is_some();
            g.now = if self.full[self.half] { half(self.half) } else { 0 };
            // Ohne Vorbild steht das Gesicht still, statt aus der Ruhelage hereinzuspringen
            let known = !fresh && (self.last + 1 == n || again && self.known);
            self.known = known;
            g.prev = if !known {
                g.now
            } else if self.full[old] {
                half(old)
            } else {
                0
            };
            (self.sum, self.last) = (g.now, n);
        }
        self.at = cmd.data(&[g]);
    }
    /// Sichtbare Ziele: Nummer und Stärke
    pub fn active<'a>(&'a self, info: &'a skald_asset::MorphInfo) -> impl Iterator<Item = (usize, f32)> + 'a {
        let there = self.look.morphs.iter().copied().take(info.targets.len()).enumerate();
        there.filter(|(i, w)| w.abs() * info.targets[*i].reach > FAINT * 0.05 && w.abs() > FAINT)
    }
    /// Summe leeren
    pub fn clear(&self, cmd: &Cmd, slots: u32) {
        if let Some(b) = self.buf.as_ref().filter(|_| self.sum != 0) {
            cmd.fill(b, self.sum - b.addr, slots as u64 * SLOT, 0);
        }
    }
}
