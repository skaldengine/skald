//! Ferne Bäume als Bilder: Jedes Modell wird einmal aus vielen Richtungen aufgenommen, mit Farbe, Normale und Tiefe.
//! Klein im Bild, steht dann ein Viereck statt hunderter Cluster da. Aufgenommen wird, während das Spiel läuft, aus den
//! Netzen für die Strahlen: Kein Modell braucht dafür neue Dateien. Was ein Bild wert ist, entscheidet `wish.rs`.
mod bake;
mod budget;
mod draw;
mod wish;

pub use draw::Pipes;

use super::{T_FAR, eye::Eye};
use crate::{Renderer, View, gpu_types::FrameGpu, res::Resources};
use anyhow::Result;
use budget::Budget;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Accel, Buffer, Cmd, Gpu, Image, ImageDesc, Pipelines, vk};

/// Bilder je Kante eines Bogens, Bildpunkte je Kante eines Bildes und Stufen. Gegenstück: shaders/portrait_types.slang
const SIDE: u32 = 8;
const EDGE: u32 = 80;
const MIPS: u32 = 5;
/// So viele Modelle bekommen einen Bogen (je 5,5 MB)
const MOST: usize = 16;

/// Gegenstück: `Portrait` in shaders/portrait_types.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct PortraitGpu {
    ball: [f32; 4],
    color: u32,
    shape: u32,
    inner: u32,
    material: u32,
}

/// Ein Modell mit seinen Bildern
struct Sheet {
    mesh: u32,
    /// Kennung des Netzes: Neu geladen ist es ein anderes
    key: u64,
    /// Farbe, Form und Inneres
    images: [Image; 3],
    gpu: PortraitGpu,
    /// Zuletzt gebraucht, und seit wann es auf feinere Teile wartet
    used: u64,
    since: u64,
    /// Teile des Strahlennetzes, von denen es aufgenommen wird
    parts: Vec<(u32, u32)>,
    /// So viele Bilder dieser Runde sind fertig
    done: u32,
    /// Alle waren einmal fertig
    shown: bool,
    /// Besser wird es nicht
    settled: bool,
    /// Stand der Materialien, siehe [`Resources::looks`]
    looks: u32,
}
/// Was in diesem Bild aufzunehmen ist
struct Job {
    sheet: usize,
    first: u32,
    count: u32,
}

/// Was `look` in shaders/fields.slang und die Shader der Bilder in diesem Bild wissen müssen
#[derive(Clone, Copy, Default)]
pub struct Far {
    /// Adresse der Bögen, 0 = keiner
    pub at: u64,
    /// So groß im Bild ist ein Baum, der gerade ganz zum Bild wird
    pub px: f32,
    /// So weit finden Strahlen die Bäume (m)
    pub lit: f32,
}

/// Alle Bögen. Kameras eines geteilten Bildschirms teilen sie sich
#[derive(Default)]
pub struct Portraits {
    sheets: Vec<Sheet>,
    jobs: Vec<Job>,
    /// Gesuchte Netze und wann zuletzt gesucht wurde
    asked: Vec<(u32, u64)>,
    moves: u64,
    /// Eine eigene kleine Welt, in der immer nur ein Modell steht
    world: Option<(Accel, Buffer)>,
    pub budget: Budget,
    /// Zum Messen abgeschaltet
    off: bool,
}
impl Renderer {
    /// Bilder ferner Bäume für dieses Bild vorbereiten
    pub(super) fn far_trees(&mut self, v: &View, eye: &Eye, now: u64) -> Result<()> {
        let Some(r) = &mut self.passes.rays else { return Ok(()) };
        let p = &mut self.portraits;
        p.off = self.tests & T_FAR != 0;
        if p.off {
            p.jobs.clear();
            return Ok(());
        }
        // Mehrere Kameras messen nicht jede für sich
        if self.live && self.split.whole.is_none() && (v.growth.is_some() || p.is_used()) {
            p.budget.step(&self.gpu.timings.lock(), self.quality.masses_ms, v.dt);
        }
        p.wish(&mut self.res, v, eye, now, !self.live)?;
        if p.is_used() {
            r.geometry.far.want(&mut self.pipelines)?;
        }
        Ok(())
    }
    /// Anteil der Pflanzen, die gerade zugleich stehen dürfen, damit `quality.masses_ms` hält
    pub fn plants_left(&self) -> f32 {
        self.portraits.budget.plants()
    }
}
impl Portraits {
    /// Gibt es überhaupt etwas aufzunehmen oder zu zeigen?
    pub fn is_used(&self) -> bool {
        !self.sheets.is_empty()
    }
    /// Nummer des Bogens eines Netzes. `u32::MAX`: Es hat keinen, oder er wird in diesem Bild noch nicht fertig
    pub fn index(&self, res: &Resources, mesh: u32) -> u32 {
        if self.off {
            return u32::MAX;
        }
        let key = res.meshes[mesh as usize].key;
        let ends = |k: usize| self.jobs.iter().any(|j| j.sheet == k && j.first + j.count == SIDE * SIDE);
        let k = self.sheets.iter().position(|s| (s.mesh, s.key) == (mesh, key));
        k.filter(|k| self.sheets[*k].shown || ends(*k)).map_or(u32::MAX, |k| k as u32)
    }
    /// Alle Bögen für die Shader. `lit`: So weit finden Strahlen Pflanzen
    pub fn far(&self, cmd: &Cmd, lit: f32) -> Far {
        if self.off || !self.sheets.iter().enumerate().any(|(k, s)| s.shown || self.jobs.iter().any(|j| j.sheet == k)) {
            return Far::default();
        }
        let all: Vec<PortraitGpu> = self.sheets.iter().map(|s| s.gpu).collect();
        Far { at: cmd.data(&all), px: self.budget.px(), lit }
    }
    /// Die Aufnahmen dieses Bildes, vor der Geometrie. `data`: die Rahmendaten
    pub fn record(&mut self, cmd: &mut Cmd, pl: &Pipelines, p: &Pipes, res: &Resources, data: &FrameGpu) -> Result<()> {
        let jobs = std::mem::take(&mut self.jobs);
        if jobs.is_empty() {
            return Ok(());
        }
        let world = match self.world.take() {
            Some(w) => w,
            None => bake::world(&cmd.gpu)?,
        };
        cmd.scope("portraits", |cmd| {
            for j in &jobs {
                bake::record(cmd, pl.get(p.bake), &world, res, &self.sheets[j.sheet], j, data);
                self.sheets[j.sheet].count(j);
            }
        });
        self.world = Some(world);
        Ok(())
    }
}
impl Sheet {
    fn new(gpu: &Gpu, res: &Resources, mesh: u32, now: u64) -> Result<Self> {
        use vk::Format as F;
        let edge = SIDE * EDGE;
        let image = |name, format| gpu.image(&ImageDesc::d2(name, format, edge, edge).mips(MIPS).storage());
        let images = [
            image("portrait colour", F::R8G8B8A8_SRGB)?,
            image("portrait shape", F::R8G8B8A8_UNORM)?,
            image("portrait inside", F::R8G8B8A8_UNORM)?,
        ];
        let m = &res.meshes[mesh as usize];
        let [color, shape, inner] = [0, 1, 2].map(|k: usize| images[k].tex);
        let gpu = PortraitGpu { ball: m.gpu.sphere, color, shape, inner, material: res.leaves(m) };
        let looks = res.looks();
        Ok(Self {
            mesh,
            key: m.key,
            images,
            gpu,
            used: now,
            since: now,
            parts: vec![],
            done: 0,
            shown: false,
            settled: false,
            looks,
        })
    }
    /// Diese Bilder sind aufgenommen
    fn count(&mut self, j: &Job) {
        self.done = j.first + j.count;
        self.shown |= self.done == SIDE * SIDE;
    }
}
