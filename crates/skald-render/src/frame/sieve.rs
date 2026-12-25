//! Speicher der Auswahl: Schlangen für Knoten und Cluster und die Antwort an die CPU. Gegenstück:
//! shaders/geometry_lists.slang
use super::{Ctx, portraits::Far};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, FRAMES, Gpu, gpu_location_readback};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SieveGpu {
    lists: u64,
    nodes: [u64; 2],
    clusters: u64,
    visible: u64,
    retry: u64,
    late_nodes: u64,
    late_things: u64,
    answer: u64,
    max_nodes: u32,
    max_clusters: u32,
    max_solid: u32,
    max_answer: u32,
    hzb: u32,
    hzb_mips: u32,
    hzb_size: [u32; 2],
    fields: u64,
    blocks: u64,
    late_seeds: u64,
    first_row: u32,
    max_rows: u32,
    max_late: u32,
    max_dice: u32,
    dice: u64,
    max_patches: u32,
    max_portraits: u32,
    portraits: u64,
    far_px: f32,
    lit: f32,
    own_px: u64,
}

pub const Q_NODES: u64 = 0;
pub const Q_CLUSTERS: u64 = 16;
pub const Q_SOLID: u64 = 18;
pub const Q_CUT: u64 = 20;
pub const Q_RETRY: u64 = 22;
pub const Q_LATE_NODES: u64 = 23;
pub const Q_LATE_THINGS: u64 = 24;
pub const Q_PAGES: u64 = 25;
pub const Q_BLOCKS: u64 = 26;
pub const Q_LATE_SEEDS: u64 = 27;
const Q_ROWS: u64 = 28;
pub const Q_LATE_BLOCKS: u64 = 29;
pub const Q_BLOCKS_AGAIN: u64 = 30;
pub const Q_TRIS: u64 = 31;
pub const Q_DICE: u64 = 32;
pub const Q_PATCH: u64 = 34;
pub const Q_LEAVING: u64 = 36;
pub const Q_PORTRAIT: u64 = 37;
pub const Q_ORDER: u64 = 39;
pub const Q_OWN: u64 = 40;
const QUEUES: u64 = 41;
/// Hinter den Schlangen: 64 Fächer für die Entfernung, je eine Anzahl und ein Anfang
const BINS: u64 = 64 * 8;
/// Bytes eines Zählers mit seinem indirekten Befehl
pub const QUEUE: u64 = 16;

const NODES: u32 = 1 << 19;
/// Gezeichnete Cluster eines Bildes, Dichtes und Ausgeschnittenes zusammen. Ihre Nummern haben 25 Bit
pub const CLUSTERS: u32 = 1 << 20;
const SOLID: u32 = CLUSTERS / 8 * 5;
const ANSWERS: u32 = 1 << 16;
const LATE: u32 = 1 << 20;
/// Nahe Cluster mit Relief und die Teile, in die ihre Dreiecke zerfallen
const DICE: u32 = 1 << 15;
const PATCHES: u32 = 1 << 19;
/// Ferne Bäume als Bilder
const PORTRAITS: u32 = 1 << 17;

/// Was die Auswahl eines Bildes ergab
#[derive(Clone, Copy, Default, Debug)]
pub struct Counts {
    pub clusters: u32,
    pub tris: u32,
    /// Größte Schlange im Verhältnis zu ihrem Platz. Über 1 fehlt etwas im Bild
    pub load: f32,
    /// Sichtbare Kopien aus Feldern
    pub copies: u32,
    /// Cluster, die sich gerade auflösen: So viele werden doppelt gezeichnet, siehe `levels.rs`
    pub leaving: u32,
    /// Ferne Bäume, die ein Bild sind
    pub cards: u32,
}

pub struct Sieve {
    pub lists: Buffer,
    nodes: [Buffer; 2],
    clusters: Buffer,
    pub visible: Buffer,
    dice: Buffer,
    retry: Buffer,
    late_nodes: Buffer,
    late_things: Buffer,
    /// Erst, wenn es Felder gibt: Blöcke und verdeckte Kopien
    fields: Option<[Buffer; 2]>,
    /// Erst, wenn das Spiel eigene Shader hat: Bildpunkte, die sie ausrechnen
    own_px: Option<Buffer>,
    /// Zähler und angeforderte Seiten jedes Bildes, zum Zurücklesen
    stats: [Buffer; FRAMES],
    answers: [Buffer; FRAMES],
}
impl Sieve {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let list = |name: &str, n: u32| gpu.gpu_buffer(name, n as u64 * 8);
        let back = |n: u64| gpu.buffer("stats", n, gpu_location_readback()).unwrap();
        Ok(Self {
            lists: gpu.gpu_buffer("lists", QUEUES * QUEUE + BINS)?,
            nodes: [list("nodes", NODES)?, list("nodes", NODES)?],
            clusters: list("clusters", CLUSTERS)?,
            visible: list("visible", CLUSTERS + PATCHES + PORTRAITS)?,
            dice: list("dice", DICE)?,
            retry: list("retry", CLUSTERS)?,
            late_nodes: list("late nodes", NODES)?,
            late_things: gpu.gpu_buffer("late things", NODES as u64 * 4)?,
            fields: None,
            own_px: None,
            stats: [(); FRAMES].map(|_| back(QUEUES * QUEUE + BINS)),
            answers: [(); FRAMES].map(|_| back(ANSWERS as u64 * 8)),
        })
    }
    pub fn stats(&self, n: u64) -> &Buffer {
        &self.stats[(n % FRAMES as u64) as usize]
    }
    fn read(&self, n: u64, q: u64) -> u32 {
        let s: &[u32] = bytemuck::cast_slice(&self.stats(n).read()[..(QUEUES * QUEUE) as usize]);
        s[(q * 4 + 3) as usize]
    }
    /// Was das Bild zeichnete, das zuletzt an diesem Platz stand
    pub fn counts(&self, n: u64) -> Counts {
        let q = |k| self.read(n, k);
        let part = |n: u32, of: u32| n as f32 / of as f32;
        let (solid, cut) = (q(Q_SOLID) + q(Q_SOLID + 1), q(Q_CUT) + q(Q_CUT + 1));
        let mut load = part(solid, SOLID).max(part(cut, CLUSTERS - SOLID)).max(part(q(Q_RETRY), CLUSTERS));
        load = load.max(part(q(Q_CLUSTERS).max(q(Q_CLUSTERS + 1)), CLUSTERS));
        for k in 0..16 {
            load = load.max(part(q(Q_NODES + k), NODES));
        }
        // Alle Blöcke teilen sich eine Liste
        let blocks = q(Q_BLOCKS) + q(Q_LATE_BLOCKS) + q(Q_BLOCKS_AGAIN);
        load = load.max(part(q(Q_LATE_SEEDS), LATE)).max(part(blocks, NODES));
        load = load.max(part(q(Q_LATE_NODES).max(q(Q_LATE_THINGS)), NODES));
        load = load.max(part(q(Q_DICE) + q(Q_DICE + 1), DICE)).max(part(q(Q_PATCH) + q(Q_PATCH + 1), PATCHES));
        let cards = q(Q_PORTRAIT) + q(Q_PORTRAIT + 1);
        load = load.max(part(cards, PORTRAITS));
        Counts { clusters: solid + cut, tris: q(Q_TRIS), load, copies: q(Q_ROWS), leaving: q(Q_LEAVING), cards }
    }
    /// Seiten, die es brauchte, mit ihrer Dringlichkeit
    pub fn answers(&self, n: u64) -> &[[u32; 2]] {
        let all: &[[u32; 2]] = bytemuck::cast_slice(self.answers[(n % FRAMES as u64) as usize].read());
        &all[..(self.read(n, Q_PAGES).min(ANSWERS)) as usize]
    }
    pub fn allow_fields(&mut self, gpu: &Gpu) -> Result<()> {
        if self.fields.is_none() {
            self.fields =
                Some([gpu.gpu_buffer("blocks", NODES as u64 * 8)?, gpu.gpu_buffer("late seeds", LATE as u64 * 8)?]);
        }
        Ok(())
    }
    pub fn allow_own(&mut self, gpu: &Gpu, [w, h]: [u32; 2]) -> Result<()> {
        let need = w as u64 * h as u64 * 4;
        if self.own_px.as_ref().is_none_or(|b| b.size < need) {
            self.own_px = Some(gpu.gpu_buffer("own pixels", need)?);
        }
        Ok(())
    }
    /// `fields`: Adresse der Felder dieses Bildes, `rows`: erste freie Zeile der Instanztabelle und wie viele
    pub fn gpu(&self, x: &Ctx, n: u64, fields: u64, rows: [u32; 2], far: &Far) -> SieveGpu {
        let hz = &x.t.hzb;
        let extra = |k: usize| self.fields.as_ref().map_or(0, |f| f[k].addr);
        SieveGpu {
            lists: self.lists.addr,
            nodes: [self.nodes[0].addr, self.nodes[1].addr],
            clusters: self.clusters.addr,
            visible: self.visible.addr,
            retry: self.retry.addr,
            late_nodes: self.late_nodes.addr,
            late_things: self.late_things.addr,
            answer: self.answers[(n % FRAMES as u64) as usize].addr,
            max_nodes: NODES,
            max_clusters: CLUSTERS,
            max_solid: SOLID,
            max_answer: ANSWERS,
            hzb: hz.tex,
            hzb_mips: hz.mips,
            hzb_size: [hz.w(), hz.h()],
            fields,
            blocks: extra(0),
            late_seeds: extra(1),
            first_row: rows[0],
            max_rows: rows[1],
            max_late: LATE,
            max_dice: DICE,
            dice: self.dice.addr,
            max_patches: PATCHES,
            max_portraits: PORTRAITS,
            portraits: far.at,
            far_px: far.px,
            lit: far.lit,
            own_px: self.own_px.as_ref().map_or(0, |b| b.addr),
        }
    }
}
