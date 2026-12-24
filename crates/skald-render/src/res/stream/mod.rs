//! Geometrie nach Bedarf: Die Karte meldet, welche Seiten ein Bild gebraucht hat, Threads holen die fehlenden, und das
//! nächste Bild kopiert sie auf ihren Platz. Bis dahin zeichnet sich die gröbere Fassung.
mod fields;
mod flow;
mod hand;
mod pages;
pub mod rays;
mod soft;

pub use pages::PAGES;
use pages::{Book, CHUNK, NONE};
pub use rays::{RayGpu, Slot};

use super::{GpuMesh, Resources};
use crate::{frame::Turn, gpu_types::PagesGpu};
use anyhow::Result;
use hand::{Done, Hands, PageJob, PartJob, TRAYS};
use skald_asset::PAGE;
use skald_gpu::{Buffer, Cmd, FRAMES, Gpu, Loader, vk};
use soft::Soft;
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::Arc,
    time::Duration,
};

/// Höchstens so viele Seiten kommen in einem Bild dazu: 8 MB
const PER_FRAME: usize = 64;
/// So viele Bilder bleibt ein Strahlenteil, das niemand mehr braucht
const LINGER: u64 = 240;
/// Um so viel gröber wird alles höchstens, wenn nur die Strahlenteile zu viel sind oder andere Programme die Karte füllen.
/// Die gröbsten Teile und der Vorrat an Seiten bleiben immer da: Sonst würde alles immer gröber, ohne dass etwas frei wird
const SLIGHTLY: f32 = 1.5;
/// Danach sieht jedes Bild nur in jedem so vielten Netz
const TURNS: usize = 8;

/// Wie es um den Vorrat steht, für `skald perf`
#[derive(Clone, Copy, Default, Debug)]
pub struct StreamStats {
    pub pages: usize,
    pub room: usize,
    /// Vom letzten Bild gebraucht
    pub used: usize,
    pub missing: usize,
    pub ray_parts: usize,
    pub ray_bytes: u64,
    /// Um so viel gröber als gewünscht, weil der Speicher nicht reicht. 1 = alles passt
    pub rough: f32,
}

pub struct Stream {
    book: Book,
    soft: Soft,
    table: Buffer,
    feed: Buffer,
    asked: Buffer,
    chunks: Vec<Buffer>,
    /// Höchstens so viele Stücke
    most: usize,
    growing: bool,
    /// Erst beim ersten Bedarf
    hands: Option<Hands>,
    /// Netze mit Seiten: erste Seite → Nummer
    owners: HashMap<u32, u32>,
    /// Ausgepackt, warten auf Voraussetzungen: Seite, Bestellung, Schale
    held: Vec<(u32, u32, usize)>,
    /// Kopierte Schalen, frei ab diesem Bild
    used: VecDeque<(u64, Vec<usize>)>,
    want: BTreeMap<u32, f32>,
    want_rays: BTreeMap<(u32, u32), f32>,
    ray_bytes: u64,
    /// Strahlenteile auf der Karte, je Achtel der Netze
    counted: [usize; TURNS],
    /// Grafikspeicher der Karte, davon hängt ab, wie viel die Strahlenteile haben dürfen
    vram: u64,
    open: usize,
    /// Felder in Arbeit und fertige
    sown: Vec<u64>,
    grown: Vec<(u64, Buffer)>,
    pub stats: StreamStats,
}

impl Stream {
    pub fn new(gpu: &Arc<Gpu>) -> Result<Self> {
        let size = (PAGES * 4) as u64;
        let (table, feed) = (gpu.gpu_buffer("page table", size)?, gpu.gpu_buffer("page feed", size)?);
        let (a, b) = (table.raw, feed.raw);
        gpu.immediate(|d, c| unsafe {
            d.cmd_fill_buffer(c, a, 0, size, NONE);
            d.cmd_fill_buffer(c, b, 0, size, 0);
        })?;
        let vram = gpu.limits.vram;
        Ok(Self {
            book: Book::new(),
            soft: Soft::default(),
            table,
            feed,
            asked: gpu.gpu_buffer("page requests", size)?,
            chunks: vec![],
            most: (vram / 7 / (CHUNK * PAGE) as u64).clamp(4, 64) as usize,
            growing: false,
            hands: None,
            owners: HashMap::new(),
            held: vec![],
            used: VecDeque::new(),
            want: BTreeMap::new(),
            want_rays: BTreeMap::new(),
            ray_bytes: 0,
            counted: [0; TURNS],
            vram,
            open: 0,
            sown: vec![],
            grown: vec![],
            stats: StreamStats { rough: 1.0, ..Default::default() },
        })
    }
    pub fn gpu(&self) -> PagesGpu {
        let mut chunks = [0; 64];
        self.chunks.iter().zip(&mut chunks).for_each(|(c, a)| *a = c.addr);
        PagesGpu { table: self.table.addr, feed: self.feed.addr, asked: self.asked.addr, chunks }
    }
    /// Um so viel gröber soll alles sein, damit es in den Speicher passt
    pub fn rough(&self) -> f32 {
        self.stats.rough
    }

    /// Netz anmelden, bevor seine Zeile auf die Karte geht
    pub fn add(&mut self, id: u32, m: &mut GpuMesh) {
        let Some(model) = &m.model else { return };
        m.rays.iter().filter_map(|r| r.ray.as_ref()).for_each(|r| self.ray_bytes += r.bytes());
        if model.pages.is_empty() {
            return;
        }
        let spans = model.pages.iter().map(|p| [p.need, p.needs]).collect();
        match self.book.add(spans, model.needs.clone()) {
            Some(first) => {
                m.gpu.page_first = first;
                self.owners.insert(first, id);
            }
            None => {
                log::warn!("mesh '{}' cannot be shown, too much geometry is loaded at once", m.name);
                m.gpu.node_count = 0;
            }
        }
    }
    pub fn remove(&mut self, gpu: &Gpu, m: &mut GpuMesh) {
        for s in m.rays.drain(..) {
            if let Some(r) = s.ray {
                self.ray_bytes -= r.bytes();
                gpu.destroy_accel(r.blas);
                gpu.destroy_buffer(r.data);
            }
        }
        if m.gpu.page_count > 0 && self.owners.remove(&m.gpu.page_first).is_some() {
            self.book.remove(m.gpu.page_first, m.gpu.page_count);
        }
        m.model = None;
    }
    /// Was die Karte in Bild `n` gebraucht hat: Seite und Dringlichkeit als Bits einer Zahl
    pub fn answers(&mut self, all: &[[u32; 2]], n: u64) {
        self.want.clear();
        for [p, w] in all {
            self.book.touch(*p, f32::from_bits(*w), n, &mut self.want);
        }
        self.stats.used = all.len();
    }
    /// Strahlenteil gewünscht: Netz, Teil, Dringlichkeit
    pub fn want_ray(&mut self, mesh: u32, part: u32, w: f32) {
        let e = self.want_rays.entry((mesh, part)).or_insert(w);
        *e = e.max(w);
    }
    fn hire(&mut self, gpu: &Arc<Gpu>) -> Result<()> {
        if self.hands.is_none() {
            self.hands = Some(Hands::new(gpu)?);
        }
        Ok(())
    }
    /// Darf der Vorrat an Seiten noch wachsen? Die ersten Stücke braucht jedes Bild
    fn can_grow(&self, gpu: &Gpu) -> bool {
        self.chunks.len() < self.most && (self.chunks.len() < 2 || gpu.has_room((CHUNK * PAGE) as u64))
    }
    pub fn finish(&mut self) {
        if let Some(h) = &mut self.hands {
            h.stop();
        }
    }
}

impl Resources {
    /// Stand des Nachladens, für Messungen
    pub fn streaming(&self) -> StreamStats {
        self.stream.stats
    }
    /// Alle Strahlenteile eines Netzes neu bauen, weil Glas daran kam oder ging. Was fein war, kommt wieder nach
    pub(super) fn rebuild_rays(&mut self, mesh: usize) -> Result<()> {
        let m = &mut self.meshes[mesh];
        let Some(model) = m.model.clone() else { return Ok(()) };
        if self.loader.is_none() {
            self.loader = Some(Loader::new(&self.gpu)?);
        }
        let l = self.loader.as_mut().unwrap();
        let new = RayGpu::build(l, &model, &m.fixed, m.clear.kinds != 0)?;
        for s in &mut m.rays {
            if let Some(r) = std::mem::take(s).ray {
                self.stream.ray_bytes -= r.bytes();
                self.gpu.destroy_accel(r.blas);
                self.gpu.destroy_buffer(r.data);
            }
        }
        for (k, r) in m.fixed.iter().zip(new) {
            self.stream.ray_bytes += r.bytes();
            m.rays[*k as usize].ray = Some(r);
        }
        Ok(())
    }
    /// Fertiges einbauen und Fehlendes bestellen. Einmal je Bild, bevor die Tabelle der Netze übertragen wird. `turn`:
    /// ob in diesem Bild ein Übergang der Detailstufen beginnt
    pub fn stream(&mut self, cmd: &Cmd, n: u64, turn: Turn) -> Result<()> {
        self.order(n, true)?;
        let copies = self.take(n, PER_FRAME, Duration::ZERO)?;
        let s = &mut self.stream;
        let news = s.soft.rows(last(std::mem::take(&mut s.book.news)), turn);
        if copies.is_empty() && news.is_empty() {
            return Ok(());
        }
        cmd.barrier();
        if let (Some(h), false) = (&s.hands, copies.is_empty()) {
            for [tray, slot] in &copies {
                let (c, at) = (&s.chunks[slot / CHUNK], (slot % CHUNK * PAGE) as u64);
                cmd.copy_buffer(&h.staging, (tray * PAGE) as u64, c, at, PAGE as u64);
            }
            s.used.push_back((n + FRAMES as u64, copies.iter().map(|c| c[0]).collect()));
        }
        // Zusammenhängende Zeilen in einem Stück
        let news: Vec<_> = news.into_iter().collect();
        for run in news.chunk_by(|a, b| a.0 + 1 == b.0) {
            cmd.upload(&s.table, run[0].0 as u64 * 4, &run.iter().map(|r| r.1).collect::<Vec<_>>());
        }
        cmd.barrier();
        Ok(())
    }
    /// Einzelbilder: Alles holen, was das letzte Bild vermisst hat, und darauf warten. Rückgabe: Es kam etwas dazu.
    pub fn stream_all(&mut self, n: u64) -> Result<bool> {
        let mut any = false;
        loop {
            self.order(n, false)?;
            if self.stream.open == 0 && self.stream.held.is_empty() && self.stream.want.is_empty() {
                return Ok(any);
            }
            let copies = self.take(n, TRAYS, Duration::from_millis(100))?;
            any = true;
            let s = &mut self.stream;
            let Some(h) = &s.hands else { continue };
            let news = s.soft.rows(last(std::mem::take(&mut s.book.news)), Turn::Now);
            let (src, table) = (h.staging.raw, s.table.raw);
            self.gpu.immediate(|d, c| unsafe {
                for [tray, slot] in &copies {
                    let r = vk::BufferCopy {
                        src_offset: (tray * PAGE) as u64,
                        dst_offset: (slot % CHUNK * PAGE) as u64,
                        size: PAGE as u64,
                    };
                    d.cmd_copy_buffer(c, src, s.chunks[slot / CHUNK].raw, &[r]);
                }
                for (p, s) in news {
                    d.cmd_update_buffer(c, table, p as u64 * 4, &s.to_le_bytes());
                }
            })?;
            h.give_back(copies.iter().map(|c| c[0]));
        }
    }
}

/// Von mehreren Änderungen derselben Zeile zählt die letzte
fn last(news: Vec<(u32, u32)>) -> BTreeMap<u32, u32> {
    news.into_iter().collect()
}
