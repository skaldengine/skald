//! Windwellen: drei Felder verschiedener Wellenlänge, im Frequenzraum gerechnet und zurückverwandelt.
use super::{
    super::{Ctx, mips::mips},
    WaterPush,
    lake::Lake,
};
use crate::water;
use skald_gpu::{Cmd, Image, Pipe, Pipelines};

pub struct Waves {
    spectrum: Pipe,
    fft: Pipe,
}
impl Waves {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { spectrum: pl.compute("water.slang", "spectrum"), fft: pl.compute("water.slang", "fft") }
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, lake: &Lake, base: &WaterPush) {
        let n = water::WAVE_N as u32;
        let all: Vec<&Image> = lake.work.iter().flatten().collect();
        cmd.storage(&all);
        for (c, w) in lake.work.iter().enumerate() {
            let q = WaterPush {
                h0: lake.h0.addr + (c * water::WAVE_N * water::WAVE_N * 8) as u64,
                src: w[0].rw[0],
                dst: w[1].rw[0],
                patch: water::PATCH[c],
                ..*base
            };
            cmd.dispatch_px(x.pl.get(self.spectrum), &q, n, n);
        }
        for dir in 0..2 {
            cmd.barrier();
            for w in &lake.work {
                cmd.dispatch(
                    x.pl.get(self.fft),
                    &WaterPush { src: w[0].rw[0], dst: w[1].rw[0], dir, ..*base },
                    [n, 1, 1],
                );
            }
        }
        cmd.barrier();
        for (w, m) in lake.work.iter().flatten().zip(lake.maps.iter().flatten()) {
            cmd.blit(w, m);
            mips(cmd, m);
        }
        let all: Vec<&Image> = lake.maps.iter().flatten().collect();
        cmd.sampled(&all);
    }
}
