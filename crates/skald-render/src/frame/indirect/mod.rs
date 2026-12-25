//! Licht aus der Umgebung: wo drinnen ist, der Lichtspeicher für alles, was die Kamera nicht sieht (`cache_*.slang`),
//! und das Lichtfeld für die freie Luft (`volume.slang`). Beide hängen an der Welt und ziehen mit ihr um.
mod data;
mod sudden;
mod volume;

pub use data::RoomGpu;

use super::Ctx;
use crate::View;
use anyhow::Result;
use data::{CELLS, IndirectGpu, LIT, ROOMS};
use glam::Vec3;
use skald_gpu::{Buffer, Cmd, Gpu, Pipe, Pipelines};
use sudden::Sudden;
use volume::Volume;

pub struct Indirect {
    list: Pipe,
    update: Pipe,
    volume: [Pipe; 2],
    store: Option<Store>,
    /// Alles vergessen: andere Szene
    fresh: bool,
    sudden: Sudden,
}
struct Store {
    keys: Buffer,
    seen: Buffer,
    cells: Buffer,
    list: Buffer,
    /// Zwei Zählwerke, für dieses und das letzte Bild
    counts: Buffer,
    volume: Volume,
}
impl Indirect {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            list: pl.compute("cache_list.slang", "cache_list"),
            update: pl.compute("cache_update.slang", "cache_update"),
            volume: ["volume_update", "volume_show"].map(|e| pl.compute("volume_update.slang", e)),
            store: None,
            fresh: true,
            sudden: Sudden::default(),
        }
    }
    /// Beim nächsten Bild von vorn beginnen
    pub fn forget(&mut self) {
        self.fresh = true;
    }
    /// Speicher freigeben, solange niemand hinsieht. Die Karte muss damit fertig sein
    pub fn rest(&mut self, gpu: &Gpu) {
        self.store.take().into_iter().for_each(|s| s.free(gpu));
    }
    /// Platz schaffen oder freigeben. `at`: Kamera ab dem Ursprung der Welt, `n`: Nummer des Bildes
    pub fn prepare(&mut self, gpu: &Gpu, on: bool, (v, at): (&View, Vec3), n: u64) -> Result<()> {
        if !on {
            self.rest(gpu);
            return Ok(());
        }
        if self.store.is_none() {
            self.store = Some(Store::new(gpu)?);
            self.fresh = true;
        }
        self.sudden.watch(&v.env, self.fresh);
        self.store.iter_mut().for_each(|s| s.volume.plan(at, n, self.fresh));
        Ok(())
    }
    /// Adresse von allem, was die Shader über das Licht der Umgebung wissen
    pub fn data(&self, cmd: &Cmd, v: &View, cam: Vec3, n: u64) -> u64 {
        let mut g = indoors(cmd, v, cam);
        if let Some(s) = &self.store {
            (g.keys, g.seen, g.cells, g.list) = (s.keys.addr, s.seen.addr, s.cells.addr, s.list.addr);
            (g.now, g.last) = (s.counts.addr + (n & 1) * 16, s.counts.addr + (1 - (n & 1)) * 16);
            s.volume.fill(&mut g);
            (g.on, g.fresh) = (1, self.sudden.now);
        }
        cmd.data(&[g])
    }
    /// Sobald die Strahlenwelt steht, vor allem, was Licht braucht
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, n: u64) {
        let Some(s) = &self.store else { return };
        cmd.scope("light cache", |cmd| {
            if self.fresh {
                cmd.fill(&s.keys, 0, s.keys.size, 0);
                // Wer eine Zelle liest, die ein anderer gerade erst belegt, fände sonst, was vorher im Speicher lag
                cmd.fill(&s.cells, 0, s.cells.size, 0);
            }
            let all = if self.fresh { (0, 32) } else { ((n & 1) * 16, 16) };
            cmd.fill(&s.counts, all.0, all.1, 0);
            cmd.barrier();
            cmd.dispatch(x.pl.get(self.list), &x.f, [CELLS / 2 / 64, 1, 1]);
            cmd.barrier();
            cmd.dispatch(x.pl.get(self.update), &x.f, [LIT / 64, 1, 1]);
            cmd.barrier();
        });
        cmd.scope("light field", |cmd| s.volume.record(cmd, x, self.volume));
        self.fresh = false;
    }
}
impl Store {
    fn new(gpu: &Gpu) -> Result<Self> {
        let n = CELLS as u64;
        Ok(Self {
            keys: gpu.gpu_buffer("light cache keys", n * 4)?,
            seen: gpu.gpu_buffer("light cache seen", n * 4)?,
            cells: gpu.gpu_buffer("light cache", n * 24)?,
            list: gpu.gpu_buffer("light cache list", LIT as u64 * 4)?,
            counts: gpu.gpu_buffer("light cache counts", 32)?,
            volume: Volume::new(gpu)?,
        })
    }
    fn free(self, gpu: &Gpu) {
        [self.keys, self.seen, self.cells, self.list, self.counts].into_iter().for_each(|b| gpu.destroy_buffer(b));
        self.volume.free(gpu);
    }
}
fn indoors(cmd: &Cmd, v: &View, cam: Vec3) -> IndirectGpu {
    let list = rooms(v, cam);
    IndirectGpu {
        rooms: if list.is_empty() { 0 } else { cmd.data(&list) },
        rooms_n: list.len() as u32,
        indoor: v.env.indoor.clamp(0.0, 1.0),
        ..bytemuck::Zeroable::zeroed()
    }
}
pub fn without_rays(cmd: &Cmd, v: &View, cam: Vec3) -> u64 {
    cmd.data(&[indoors(cmd, v, cam)])
}
fn rooms(v: &View, cam: Vec3) -> Vec<RoomGpu> {
    let mut rooms: Vec<_> = v.rooms.iter().filter(|r| r.amount > 0.0).collect();
    let far = |r: &crate::Room| (r.pos.distance(cam) - r.half.length()).max(0.0);
    rooms.sort_by(|a, b| far(a).total_cmp(&far(b)));
    rooms.truncate(ROOMS);
    rooms.into_iter().map(|r| r.gpu()).collect()
}
