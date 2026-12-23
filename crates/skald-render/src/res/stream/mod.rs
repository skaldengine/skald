//! Geometrie nach Bedarf: Die Karte meldet, welche Seiten ein Bild gebraucht hat, Threads holen die fehlenden, und das
//! nächste Bild kopiert sie auf ihren Platz. Bis dahin zeichnet sich die gröbere Fassung.
mod fields;
mod hand;
mod pages;
pub mod rays;

pub use pages::PAGES;
use pages::{Book, CHUNK, NONE};
pub use rays::{RayGpu, Slot};

use super::{GpuMesh, Resources};
use crate::gpu_types::PagesGpu;
use anyhow::Result;
use hand::{Done, Hands, PageJob, PartJob, TRAYS};
use skald_asset::PAGE;
use skald_gpu::{Buffer, Cmd, FRAMES, Gpu, vk};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::Arc,
    time::Duration,
};

/// Höchstens so viele Seiten kommen in einem Bild dazu: 8 MB
const PER_FRAME: usize = 64;
/// So viele Bilder bleibt ein Strahlenteil, das niemand mehr braucht
const LINGER: u64 = 240;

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
    ray_most: u64,
    open: usize,
    /// Zählt, wie oft Strahlenteile kamen und gingen
    pub parts: u64,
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
            ray_most: vram / 9,
            open: 0,
            parts: 0,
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
    /// Fertiges einbauen und Fehlendes bestellen. Einmal je Bild, bevor die Tabelle der Netze übertragen wird.
    pub fn stream(&mut self, cmd: &Cmd, n: u64) -> Result<()> {
        self.order(n, true)?;
        let copies = self.take(n, PER_FRAME, Duration::ZERO)?;
        let s = &mut self.stream;
        let news = std::mem::take(&mut s.book.news);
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
        let news: Vec<_> = last(news).into_iter().collect();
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
            let news = std::mem::take(&mut s.book.news);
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
                for (p, s) in last(news) {
                    d.cmd_update_buffer(c, table, p as u64 * 4, &s.to_le_bytes());
                }
            })?;
            h.give_back(copies.iter().map(|c| c[0]));
        }
    }

    fn order(&mut self, n: u64, calm: bool) -> Result<()> {
        let s = &mut self.stream;
        if s.want.is_empty() && s.want_rays.is_empty() && s.hands.is_none() {
            return Ok(());
        }
        s.hire(&self.gpu)?;
        let h = s.hands.as_ref().unwrap();
        while s.used.front().is_some_and(|u| u.0 <= n) {
            h.give_back(s.used.pop_front().unwrap().1);
        }
        // Platz schaffen, bevor er fehlt
        let full = s.book.resident() + s.open + s.want.len().min(CHUNK) > s.book.capacity();
        if full && !s.growing && s.chunks.len() < s.most {
            s.growing = true;
            h.ask_chunk();
        }
        let room = TRAYS.saturating_sub(s.open);
        let mut list: Vec<(u32, f32)> = std::mem::take(&mut s.want).into_iter().collect();
        s.stats.missing = list.len();
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut jobs = vec![];
        if !calm {
            s.want.extend(list.iter().skip(room).copied());
        }
        for (p, _) in list.into_iter().take(room) {
            let Some(first) = s.book.owner(p) else { continue };
            let Some(model) = s.owners.get(&first).and_then(|m| self.meshes[*m as usize].model.clone()) else { continue };
            jobs.push(PageJob { page: p, order: s.book.order(p), model, nr: p - first });
        }
        s.open += jobs.len();
        let mut parts: Vec<_> = std::mem::take(&mut s.want_rays).into_iter().collect();
        parts.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let busy = h.backlog().1;
        let parts = parts.into_iter().take(if calm { 24usize.saturating_sub(busy) } else { usize::MAX });
        let mut list = vec![];
        for ((mesh, part), _) in parts {
            let m = &mut self.meshes[mesh as usize];
            let (Some(model), Some(slot)) = (&m.model, m.rays.get_mut(part as usize)) else { continue };
            if !slot.ordered && slot.ray.is_none() {
                slot.ordered = true;
                list.push(PartJob { mesh, key: m.key, model: model.clone(), part });
            }
        }
        // Teile eines Netzes hintereinander, dann baut die Karte sie gemeinsam
        list.sort_by_key(|j| j.key);
        s.open += list.len();
        h.ask(jobs, list, calm);
        Ok(())
    }

    /// Fertiges abholen. Liefert Schale und Platz der Seiten, die zu kopieren sind
    fn take(&mut self, n: u64, most: usize, wait: Duration) -> Result<Vec<[usize; 2]>> {
        let s = &mut self.stream;
        let Some(h) = &s.hands else { return Ok(vec![]) };
        let mut wait = wait;
        let mut got = 0;
        while got < most.max(TRAYS) {
            let Ok(d) = h.rx.recv_timeout(wait) else { break };
            wait = Duration::ZERO;
            got += 1;
            match d {
                Done::Chunk(b) => {
                    s.growing = false;
                    s.chunks.push(b?);
                    s.book.grow();
                }
                Done::Field(key, b) => {
                    s.open -= 1;
                    s.sown.retain(|k| *k != key);
                    s.grown.push((key, b?));
                }
                Done::Page(p, order, tray) => {
                    s.open -= 1;
                    let tray = match tray {
                        Ok(t) => t,
                        Err(e) => {
                            // Bleibt bestellt: Ein zweiter Versuch ginge genauso aus. Meist wird die Datei gerade erneuert
                            log::warn!("A part of a model could not be read, it stays coarse: {e:#}");
                            continue;
                        }
                    };
                    if s.book.waits(p, order) { s.held.push((p, order, tray)) } else { h.give_back([tray]) }
                }
                Done::Part { mesh, key, part, ray } => {
                    s.open -= 1;
                    let ray = match ray {
                        Ok(r) => r,
                        Err(e) => {
                            log::warn!("Ray tracing data of a model could not be read, it stays coarse: {e:#}");
                            continue;
                        }
                    };
                    let m = &mut self.meshes[mesh as usize];
                    if m.key == key && m.model.is_some() {
                        s.ray_bytes += ray.bytes();
                        s.parts += 1;
                        m.rays[part as usize] = Slot { ray: Some(ray), ordered: false, used: n };
                    } else {
                        self.gpu.destroy_accel(ray.blas);
                        self.gpu.destroy_buffer(ray.data);
                    }
                }
            }
        }
        let mut copies = vec![];
        // Eine Seite kann auf eine andere aus demselben Schwung warten
        loop {
            let before = copies.len();
            for (p, order, tray) in std::mem::take(&mut s.held) {
                let ready = if s.book.waits(p, order) { s.book.ready(p) } else { None };
                match ready {
                    Some(true) if copies.len() < most => match s.book.seat(p, n) {
                        Some(slot) => copies.push([tray, slot as usize]),
                        None if s.growing => s.held.push((p, order, tray)),
                        None => {
                            s.book.cancel(p, order);
                            h.give_back([tray]);
                        }
                    },
                    Some(_) => s.held.push((p, order, tray)),
                    None => {
                        s.book.cancel(p, order);
                        h.give_back([tray]);
                    }
                }
            }
            if copies.len() == before {
                break;
            }
        }
        self.trim(n);
        Ok(copies)
    }

    /// Strahlenteile abgeben, die lange niemand brauchte, und den Speicher im Auge behalten
    fn trim(&mut self, n: u64) {
        let s = &mut self.stream;
        let tight = s.ray_bytes > s.ray_most;
        let keep = if tight { 8 } else { LINGER };
        let mut parts = 0;
        for m in &mut self.meshes {
            for (k, r) in m.rays.iter_mut().enumerate() {
                parts += r.ray.is_some() as usize;
                if r.used + keep < n && !m.fixed.contains(&(k as u32))
                    && let Some(r) = r.ray.take()
                {
                    s.ray_bytes -= r.bytes();
                    s.parts += 1;
                    self.gpu.destroy_accel(r.blas);
                    self.gpu.destroy_buffer(r.data);
                }
            }
        }
        // Reicht der Platz für das Gewünschte nicht, wird alles ein wenig gröber, bis es passt
        let short = s.chunks.len() >= s.most && s.stats.used + s.stats.missing > s.book.capacity() * 9 / 10;
        let easy = s.stats.used + s.stats.missing < s.book.capacity() * 7 / 10 && s.ray_bytes < s.ray_most * 8 / 10;
        let k = if short || tight { 1.02 } else if easy { 0.99 } else { 1.0 };
        s.stats.rough = (s.stats.rough * k).clamp(1.0, 16.0);
        s.stats.pages = s.book.resident();
        s.stats.room = s.book.capacity();
        (s.stats.ray_parts, s.stats.ray_bytes) = (parts, s.ray_bytes);
    }
}

/// Von mehreren Änderungen derselben Zeile zählt die letzte
fn last(news: Vec<(u32, u32)>) -> BTreeMap<u32, u32> {
    news.into_iter().collect()
}
