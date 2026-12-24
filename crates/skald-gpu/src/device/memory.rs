//! Auskunft über den Grafikspeicher, und was geschieht, wenn er nicht reicht.
use super::{Extra, Gpu};
use ash::vk;
use gpu_allocator::{
    MemoryLocation,
    vulkan::{Allocation, AllocationCreateDesc},
};
use std::time::{Duration, Instant};

/// So lange gilt eine Antwort des Betriebssystems
const STALE: Duration = Duration::from_millis(100);
/// So lange gilt der Speicher nach einer Absage als voll
const SULK: Duration = Duration::from_secs(5);
/// Dieser Teil des Erlaubten bleibt frei: für Bilder in neuer Größe und für das, was ein Bild unbedingt braucht
const FREE: u64 = 24;

/// Absagen der Karte: wie viele, und die letzte
#[derive(Default)]
pub(crate) struct Refused {
    times: u64,
    last: Option<Instant>,
}

/// Passt so viel noch hinein, ohne an die Grenze zu gehen?
fn fits(size: u64, (used, total): (u64, u64)) -> bool {
    used + size <= total - total / FREE
}

impl Gpu {
    /// Speicher für einen Buffer oder ein Bild. Ist der auf der Karte voll, kommt es in den Hauptspeicher: Das ist
    /// langsam, aber das Spiel läuft weiter, und bis dahin haben Texturen und Netze Platz gemacht
    pub(super) fn allocate(&self, d: &AllocationCreateDesc) -> gpu_allocator::Result<Allocation> {
        let first = self.alloc.lock().allocate(d);
        let e = match first {
            Ok(a) => return Ok(a),
            Err(e) => e,
        };
        let new = {
            let mut r = self.refused.lock();
            let new = r.last.is_none_or(|t| t.elapsed() > SULK);
            (r.times, r.last) = (r.times + 1, Some(Instant::now()));
            new
        };
        if d.location != MemoryLocation::GpuOnly {
            return Err(e);
        }
        let mut d = d.clone();
        d.location = MemoryLocation::GpuToCpu;
        let a = self.alloc.lock().allocate(&d).map_err(|_| e)?;
        if new {
            let mb = d.requirements.size >> 20;
            log::warn!("Graphics memory is full, '{}' with {mb} MB goes to main memory and is slower there", d.name);
        }
        Ok(a)
    }
    /// So oft reichte der Grafikspeicher bisher nicht
    pub fn refusals(&self) -> u64 {
        self.refused.lock().times
    }
    /// Ist Platz für etwas, ohne das es auch geht, nur gröber?
    pub fn has_room(&self, size: u64) -> bool {
        self.refused.lock().last.is_none_or(|t| t.elapsed() > SULK) && fits(size, self.memory())
    }

    /// Speicher nach Namen: (Name, Anzahl, Bytes), größter zuerst.
    pub fn memory_by_name(&self) -> Vec<(String, u32, u64)> {
        let mut m = std::collections::HashMap::<String, (u32, u64)>::new();
        let r = self.alloc.lock().generate_report();
        for a in &r.allocations {
            let e = m.entry(a.name.clone()).or_default();
            *e = (e.0 + 1, e.1 + a.size);
        }
        m.insert("(unused reserve)".into(), (1, r.total_capacity_bytes - r.total_allocated_bytes));
        let mut v: Vec<_> = m.into_iter().map(|(n, (c, b))| (n, c, b)).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.2));
        v
    }

    /// Ein Satz für den Fall, dass `what` nicht mehr auf die Karte passt. Der Zuteiler hält dabei seine Sperre
    pub(super) fn full(&self, what: String) -> String {
        let (used, most) = self.ask_memory();
        format!(
            "The graphics memory is full: {what} does not fit into memory, {} of {} MB are in use. Lower the quality \
             of textures or the resolution, or close other programs",
            used >> 20,
            most >> 20
        )
    }

    /// Belegter und erlaubter Grafikspeicher in Bytes. Windows danach zu fragen dauert, deshalb gilt eine Antwort eine
    /// Weile
    pub fn memory(&self) -> (u64, u64) {
        let mut last = self.asked.lock();
        match *last {
            Some((t, m)) if t.elapsed() < STALE => m,
            _ => {
                let m = self.ask_memory();
                *last = Some((Instant::now(), m));
                m
            }
        }
    }
    fn ask_memory(&self) -> (u64, u64) {
        if !self.extras.has(Extra::MemoryBudget) {
            return (self.alloc.lock().capacity(), self.limits.vram);
        }
        unsafe {
            let mut b = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
            let mut p = vk::PhysicalDeviceMemoryProperties2::default().push_next(&mut b);
            self.instance.get_physical_device_memory_properties2(self.phys, &mut p);
            let mp = p.memory_properties;
            let i = mp
                .memory_heaps_as_slice()
                .iter()
                .enumerate()
                .filter(|(_, h)| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
                .max_by_key(|(_, h)| h.size)
                .map(|(i, _)| i)
                .unwrap_or(0);
            // Kleiner ist die Karte nur, wenn jemand das will, siehe `card.rs`
            (b.heap_usage[i], b.heap_budget[i].min(self.limits.vram))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_little_memory_stays_free() {
        let gb = 1u64 << 30;
        assert!(fits(64 << 20, (5 * gb, 6 * gb)));
        assert!(!fits(gb, (5 * gb, 6 * gb)));
        assert!(!fits(0, (6 * gb, 6 * gb)) && !fits(1, (7 * gb, 6 * gb)));
    }
}
