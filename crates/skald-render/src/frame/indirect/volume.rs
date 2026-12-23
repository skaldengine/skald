//! Lichtfeld: fünf Würfel aus Proben um die Kamera, jeder doppelt so grob wie der vorige. Die Zellen laufen im Kreis,
//! beim Gehen kommt nur ein Rand neu hinzu.
use super::data::{IndirectGpu, LEVELS, SIZE, VolumePush};
use crate::frame::{Ctx, pipes::F16};
use anyhow::Result;
use glam::{IVec3, Vec3};
use skald_gpu::{Buffer, Cmd, Gpu, Image, ImageDesc, Pipe};

/// Strahlen je Probe und Bild
const RAYS: u32 = 4;

pub struct Volume {
    store: Buffer,
    img: [[Image; 2]; LEVELS],
    /// Mitte jedes Würfels in seinen Zellen: beim letzten und beim vorletzten Messen
    mid: [IVec3; LEVELS],
    old: [IVec3; LEVELS],
    /// Welche Würfel in diesem Bild dran sind
    turn: Vec<usize>,
    fresh: bool,
}
fn edge(k: usize) -> f32 {
    (1u32 << k) as f32
}
impl Volume {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        let [w, h, d] = SIZE;
        let mk = |n| gpu.image(&ImageDesc::d3(n, F16, w, h, d).storage());
        let img: Vec<[Image; 2]> =
            (0..LEVELS).map(|_| Ok([mk("light field")?, mk("light field to")?])).collect::<Result<_>>()?;
        Ok(Self {
            store: gpu.gpu_buffer("light field", LEVELS as u64 * (w * h * d) as u64 * 32)?,
            img: img.try_into().ok().unwrap(),
            mid: Default::default(),
            old: Default::default(),
            turn: vec![],
            fresh: true,
        })
    }
    /// `at`: Kamera, gemessen ab dem Punkt, an dem alle Muster hängen
    pub fn plan(&mut self, at: Vec3, n: u64, fresh: bool) {
        self.fresh = fresh;
        // Der feinste jedes zweite Bild, die anderen teilen sich den Rest
        let k = if n & 1 == 0 { 0 } else { 1 + (n / 2) as usize % (LEVELS - 1) };
        self.turn = if fresh { (0..LEVELS).collect() } else { vec![k] };
        for &k in &self.turn {
            self.old[k] = self.mid[k];
            self.mid[k] = (at / edge(k)).round().as_ivec3();
        }
    }
    pub fn fill(&self, g: &mut IndirectGpu) {
        for (k, m) in self.mid.iter().enumerate() {
            g.vol[k] = m.as_vec3().extend(edge(k)).into();
            g.vol_tex[k] = [self.img[k][0].tex, self.img[k][1].tex];
        }
    }
    /// `ask`: Strahlen schicken, `show`: das Gemessene in die Bilder schreiben, aus denen alle lesen
    pub fn record(&self, cmd: &Cmd, x: &Ctx, [ask, show]: [Pipe; 2]) {
        // Beim Messen fragen die Strahlen auch das Lichtfeld selbst. Ganz am Anfang steht dort noch nichts
        if self.fresh {
            self.run(cmd, x, show, true, 2);
        }
        let all: Vec<&Image> = self.img.iter().flatten().collect();
        cmd.sampled(&all);
        self.run(cmd, x, ask, false, self.fresh as u32);
        cmd.barrier();
        self.run(cmd, x, show, true, 0);
        cmd.sampled(&all);
    }
    fn run(&self, cmd: &Cmd, x: &Ctx, pipe: Pipe, writes: bool, mode: u32) {
        for &k in &self.turn {
            let [a, b] = &self.img[k];
            if writes {
                cmd.storage(&[a, b]);
            }
            let each = (SIZE[0] * SIZE[1] * SIZE[2]) as u64 * 32;
            let q = VolumePush {
                f: x.f,
                store: self.store.addr + each * k as u64,
                level: k as u32,
                rays: RAYS,
                mid: self.mid[k].into(),
                old: self.old[k].into(),
                out: [a.rw[0], b.rw[0]],
                fresh: mode,
                pad: 0,
            };
            cmd.dispatch(x.pl.get(pipe), &q, SIZE.map(|v| v / 4));
        }
    }
    pub fn free(self, gpu: &Gpu) {
        gpu.destroy_buffer(self.store);
        self.img.into_iter().flatten().for_each(|i| gpu.destroy_image(i));
    }
}
