use super::{
    super::{Ctx, mips::mips},
    WaterPush,
    cover::{Seen, TURNS, WAVES},
    lake::Lake,
};
use crate::water;
use bytemuck::Zeroable;
use skald_gpu::{Cmd, Image, Pipe, Pipelines};

pub struct Waves {
    spectrum: Pipe,
    fft: Pipe,
}
impl Waves {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { spectrum: pl.compute("water.slang", "spectrum"), fft: pl.compute("water.slang", "fft") }
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, lake: &Lake, base: &WaterPush, seen: &Seen) {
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
            cmd.dispatch_indirect(x.pl.get(self.spectrum), &q, seen.args, WAVES);
        }
        self.turn(cmd, x, &lake.work, |q| cmd.dispatch_indirect(x.pl.get(self.fft), q, seen.args, TURNS));
        for (w, m) in lake.work.iter().flatten().zip(lake.maps.iter().flatten()) {
            cmd.blit(w, m);
            mips(cmd, m);
        }
        let all: Vec<&Image> = lake.maps.iter().flatten().collect();
        cmd.sampled(&all);
    }
    pub fn back(&self, cmd: &Cmd, x: &Ctx, work: &[[Image; 2]]) {
        self.turn(cmd, x, work, |q| cmd.dispatch(x.pl.get(self.fft), q, [water::WAVE_N as u32, 1, 1]));
    }
    fn turn(&self, cmd: &Cmd, x: &Ctx, work: &[[Image; 2]], run: impl Fn(&WaterPush)) {
        for dir in 0..2 {
            cmd.barrier();
            for w in work {
                let q = WaterPush { f: x.f, src: w[0].rw[0], dst: w[1].rw[0], dir, ..Zeroable::zeroed() };
                run(&q);
            }
        }
        cmd.barrier();
    }
}
