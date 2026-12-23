//! Feste Plätze für Kacheln in großen Buffern: Eine neue nimmt den Platz einer alten, sobald kein Bild sie mehr liest.
use super::pack::{Tris, shape, tris};
use anyhow::Result;
use skald_gpu::{Buffer, FRAMES, Gpu, Loader, vk};
use skald_land::tile::{Topology, topology};
use std::sync::{Arc, Mutex};

/// Plätze je Buffer
const PAGE: usize = 64;

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub nr: usize,
    pub buf: vk::Buffer,
    /// Beginn im Buffer und Adresse
    pub at: u64,
    pub addr: u64,
}
#[derive(Default)]
struct Pages {
    list: Vec<Buffer>,
    free: Vec<usize>,
    /// Frei, sobald dieses Bild vorbei ist
    soon: Vec<(u64, usize)>,
}
pub struct Slots {
    gpu: Arc<Gpu>,
    pages: Mutex<Pages>,
    pub topo: Topology,
    pub tris: Tris,
    /// Die gemeinsamen Dreiecke, fehlt nur beim Aufräumen
    shared: Option<Buffer>,
    size: u64,
}
impl Slots {
    pub fn new(l: &mut Loader) -> Result<Self> {
        let topo = topology(&[]);
        let tris = tris(&topo, false);
        let shared = Some(l.buffer("land triangles", &tris.data)?);
        let size = shape(topo.clusters.len()).size;
        Ok(Self { gpu: l.gpu.clone(), pages: Default::default(), topo, tris, shared, size })
    }
    /// Adresse der gemeinsamen Dreiecke
    pub fn addr(&self) -> u64 {
        self.shared.as_ref().map_or(0, |b| b.addr)
    }
    pub fn take(&self) -> Result<Slot> {
        let mut p = self.pages.lock().unwrap();
        let nr = match p.free.pop() {
            Some(n) => n,
            None => {
                let first = p.list.len() * PAGE;
                p.list.push(self.gpu.gpu_buffer("land tiles", self.size * PAGE as u64)?);
                p.free.extend((first + 1..first + PAGE).rev());
                first
            }
        };
        let (b, at) = (&p.list[nr / PAGE], (nr % PAGE) as u64 * self.size);
        Ok(Slot { nr, buf: b.raw, at, addr: b.addr + at })
    }
    /// `now`: Nummer dieses Bildes. Bis die Karte damit fertig ist, bleibt der Platz belegt
    pub fn give(&self, nr: usize, now: u64) {
        self.pages.lock().unwrap().soon.push((now + FRAMES as u64 + 2, nr));
    }
    pub fn tidy(&self, now: u64) {
        let mut p = self.pages.lock().unwrap();
        let (gone, stay): (Vec<_>, Vec<_>) = std::mem::take(&mut p.soon).into_iter().partition(|s| s.0 <= now);
        p.soon = stay;
        p.free.extend(gone.into_iter().map(|s| s.1));
    }
    pub fn bytes(&self) -> u64 {
        self.pages.lock().unwrap().list.iter().map(|b| b.size).sum::<u64>() + self.tris.data.len() as u64
    }
}
impl Drop for Slots {
    fn drop(&mut self) {
        let all = std::mem::take(&mut self.pages.lock().unwrap().list);
        all.into_iter().chain(self.shared.take()).for_each(|b| self.gpu.destroy_buffer(b));
    }
}
