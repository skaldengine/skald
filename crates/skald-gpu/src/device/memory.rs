//! Auskunft über den Grafikspeicher.
use super::{Extra, Gpu};
use ash::vk;
use std::time::{Duration, Instant};

/// So lange gilt eine Antwort des Betriebssystems
const STALE: Duration = Duration::from_millis(100);

impl Gpu {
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
            return (0, self.limits.vram);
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
            (b.heap_usage[i], b.heap_budget[i])
        }
    }
}
