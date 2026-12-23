//! Feste Plätze für Kacheln in großen Buffern: Eine neue nimmt den Platz einer alten, sobald kein Bild sie mehr liest.
use super::pack::{Tris, shape, tris};
use anyhow::Result;
use skald_gpu::{Buffer, FRAMES, Gpu, Loader, vk};
use skald_land::tile::{Topology, topology};
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

/// Plätze je Buffer
const PAGE: usize = 64;
/// So viele Plätze bleiben leer liegen, bevor ein ganzer Buffer zurückgeht, und so oft wird danach gesehen
const SPARE: usize = PAGE * 2;
const LOOK: u64 = 60;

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
    /// `None`: zurückgegeben, bis es wieder eng wird
    list: Vec<Option<Buffer>>,
    /// Vergeben wird immer der vorderste, so leeren sich die hinteren Buffer
    free: BTreeSet<usize>,
    /// Frei, sobald dieses Bild vorbei ist
    soon: Vec<(u64, usize)>,
}
impl Pages {
    /// Ein Buffer, in dem nichts mehr liegt, obwohl anderswo noch genug frei ist
    fn spare(&mut self) -> Option<Buffer> {
        if self.free.len() < SPARE + PAGE {
            return None;
        }
        let of = |p: usize| p * PAGE..(p + 1) * PAGE;
        let p = (0..self.list.len()).rev().find(|p| self.free.range(of(*p)).count() == PAGE)?;
        self.free.retain(|n| !of(p).contains(n));
        self.list[p].take()
    }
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
        let nr = match p.free.pop_first() {
            Some(n) => n,
            None => {
                let new = self.gpu.gpu_buffer("land tiles", self.size * PAGE as u64)?;
                let gap = p.list.iter().position(Option::is_none).unwrap_or(p.list.len());
                if gap == p.list.len() {
                    p.list.push(None);
                }
                p.list[gap] = Some(new);
                let first = gap * PAGE;
                p.free.extend(first + 1..first + PAGE);
                first
            }
        };
        let b = p.list[nr / PAGE].as_ref().expect("a free place lies in a buffer");
        let at = (nr % PAGE) as u64 * self.size;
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
        if now.is_multiple_of(LOOK) {
            drop(p.spare());
        }
    }
    pub fn bytes(&self) -> u64 {
        self.pages.lock().unwrap().list.iter().flatten().map(|b| b.size).sum::<u64>() + self.tris.data.len() as u64
    }
}
impl Drop for Slots {
    fn drop(&mut self) {
        let all = std::mem::take(&mut self.pages.lock().unwrap().list);
        all.into_iter().flatten().chain(self.shared.take()).for_each(|b| self.gpu.destroy_buffer(b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_an_empty_page_too_many_goes_back() {
        let mut p = Pages { list: vec![None, None, None, None], free: (0..PAGE * 3).collect(), ..Default::default() };
        p.spare();
        assert_eq!(p.free.len(), PAGE * 2, "one of three empty ones");
        assert_eq!(p.free.last(), Some(&(PAGE * 2 - 1)), "the last one");
        p.spare();
        assert_eq!(p.free.len(), PAGE * 2, "two stay for the next tiles");
        p.free = (0..PAGE * 4).filter(|n| n % PAGE != 5).collect();
        p.spare();
        assert_eq!(p.free.len(), PAGE * 4 - 4, "something lies in each of them");
    }
}
