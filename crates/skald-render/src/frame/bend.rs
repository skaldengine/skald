//! Strahlennetze von Dingen, deren Ecken ein Shader des Spiels verschiebt: die nächsten bekommen jedes Bild ein eigenes,
//! alle übrigen werfen den Schatten ihrer ruhenden Form. Ohne solche Dinge gibt es hier nichts, auch keinen Speicher.
use super::{Ctx, eye::Eye, rays::Rays};
use crate::{gpu_types::rows, res::Resources};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use skald_gpu::{Accel, BlasGeo, Buffer, Cmd, Gpu, Pipe, Pipelines};
use std::collections::HashMap;

/// So viele Teile, so viele Dreiecke und bis zu dieser Entfernung in Metern
const PARTS: usize = 48;
const TRIS: u32 = 200_000;
const NEAR: f32 = 40.0;
/// Neun Zahlen für die Orte und drei Nummern
const BYTES: u64 = 48;
/// Nach so vielen Bildern ohne Gebrauch fällt ein Netz weg
const KEEP: u64 = 120;

/// Ein Eintrag der Raytracing-Welt, dessen Ecken sich verschieben
pub struct Movable {
    /// Platz in [`Rays::all`]
    pub at: usize,
    pub row: u32,
    /// Ding, Netz und Teil davon
    pub who: u32,
    pub mesh: u32,
    pub part: u32,
    pub tris: u32,
    /// Die Ecken werden von hier aus gemessen, und dorthin kommt das Netz
    pub anchor: Vec3,
    pub place: Vec3,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    places: u64,
    corners: u64,
    anchor: [f32; 3],
    row: u32,
    tris: u32,
    pad: u32,
}
/// Netz, Teil, und das wievielte davon im Bild
type Key = (u32, u32, u32);
struct Bent {
    accel: Accel,
    tris: u32,
    who: u32,
    built: bool,
    used: u64,
}
struct Job {
    key: Key,
    row: u32,
    anchor: Vec3,
    /// Erstes Dreieck im gemeinsamen Speicher
    first: u32,
    opaque: bool,
}
pub struct Bend {
    pipe: Option<Pipe>,
    pool: Option<Buffer>,
    scratch: Option<Buffer>,
    all: HashMap<Key, Bent>,
    now: Vec<Job>,
}
fn pipe(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_bent.slang";
    pl.own().made.contains_key(file).then(|| pl.compute(file, "own_bend"))
}
fn geo(pool: &Buffer, first: u32, tris: u32, opaque: bool) -> BlasGeo {
    let at = pool.addr + first as u64 * BYTES;
    BlasGeo {
        vertices: at,
        stride: 12,
        vertex_count: tris * 3,
        indices: at + tris as u64 * 36,
        tris,
        opaque,
        once: false,
    }
}

impl Bend {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pipe(pl), pool: None, scratch: None, all: HashMap::new(), now: vec![] }
    }
    /// Das Spiel hat inzwischen einen Shader bekommen, der Ecken verschiebt
    pub fn want(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.pipe.is_none() {
            self.pipe = pipe(pl);
            if self.pipe.is_some() {
                pl.refresh()?;
            }
        }
        Ok(())
    }
    /// Die nächsten auswählen und ihre Einträge auf die eigenen Netze zeigen lassen. `n`: Nummer des Bildes
    pub fn choose(&mut self, gpu: &Gpu, res: &Resources, eye: &Eye, rays: &mut Rays, n: u64) -> Result<()> {
        self.now.clear();
        self.all.retain(|_, b| n.saturating_sub(b.used) < KEEP);
        let mut list = std::mem::take(&mut rays.movable);
        if list.is_empty() || self.pipe.is_none() {
            return Ok(());
        }
        if self.pool.is_none() {
            self.pool = Some(gpu.gpu_buffer("moved ray meshes", TRIS as u64 * BYTES)?);
        }
        let pool = self.pool.as_ref().unwrap();
        let far = |m: &Movable| (m.anchor.distance(eye.pos) - res.meshes[m.mesh as usize].radius).max(0.0);
        list.retain(|m| m.at < rays.all.len() && far(m) < NEAR);
        list.sort_by(|a, b| far(a).total_cmp(&far(b)));
        let (mut first, mut count) = (0, HashMap::new());
        for m in list {
            if self.now.len() >= PARTS || first + m.tris > TRIS {
                break;
            }
            let nth = count.entry((m.mesh, m.part)).or_insert(0);
            let key = (m.mesh, m.part, *nth);
            *nth += 1;
            let opaque = !res.meshes[m.mesh as usize].cut;
            if self.all.get(&key).is_none_or(|b| b.tris != m.tris) {
                let accel = gpu.dynamic_blas(&geo(pool, first, m.tris, opaque))?;
                self.all.insert(key, Bent { accel, tris: m.tris, who: m.who, built: false, used: n });
            }
            let b = self.all.get_mut(&key).unwrap();
            // Ein anderes Ding hat eine andere Lage, anpassen wäre dann zu ungenau
            (b.built, b.who, b.used) = (b.built && b.who == m.who, m.who, n);
            let entry = &mut rays.all[m.at];
            entry.xform = bytemuck::cast(rows(&Mat4::from_translation(m.place)));
            entry.blas = b.accel.addr;
            self.now.push(Job { key, row: m.row, anchor: m.anchor, first, opaque });
            first += m.tris;
        }
        let most = self.now.iter().map(|j| self.all[&j.key].accel.scratch).max().unwrap_or(0);
        let need = (most + 256).max(16 << 20);
        if self.scratch.as_ref().is_none_or(|s| s.size < need) {
            self.scratch = Some(gpu.gpu_buffer("moved ray scratch", need)?);
        }
        Ok(())
    }
    /// Ecken verschieben und die Netze darüber bauen. Kommt nach den Figuren und vor der Raytracing-Welt
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx, n: u64) {
        let (Some(p), Some(pool), Some(scratch)) = (self.pipe, &self.pool, &self.scratch) else { return };
        if self.now.is_empty() {
            return;
        }
        for j in &self.now {
            let g = geo(pool, j.first, self.all[&j.key].tris, j.opaque);
            let push = Push {
                f: x.f,
                places: g.vertices,
                corners: g.indices,
                anchor: j.anchor.into(),
                row: j.row,
                tris: g.tris,
                pad: 0,
            };
            cmd.dispatch(x.pl.get(p), &push, [g.tris.div_ceil(64), 1, 1]);
        }
        cmd.barrier();
        let mut items = vec![];
        for (k, j) in self.now.iter().enumerate() {
            let b = &self.all[&j.key];
            let full = !b.built || (n as usize + k * 3) % 8 == 0;
            items.push((&b.accel, geo(pool, j.first, b.tris, j.opaque), full));
        }
        cmd.build_dynamic(&items, scratch);
        for j in &self.now {
            if let Some(b) = self.all.get_mut(&j.key) {
                b.built = true;
            }
        }
    }
}
