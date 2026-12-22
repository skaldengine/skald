//! Tiefenpyramide: je Stufe die fernste Tiefe. Damit lässt sich Verdecktes mit einem Blick erkennen.
use super::Ctx;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct HzbPush {
    src: u32,
    dst: u32,
    size: [u32; 2],
    first: u32,
    src_size: [u32; 2],
}

pub struct Pyramid {
    pipe: Pipe,
}
impl Pyramid {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("hzb.slang", "hzb") }
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx) {
        let (depth, hz) = (&x.t.depth[x.cur], &x.t.hzb);
        cmd.sampled(&[depth]).storage(&[hz]);
        for m in 0..hz.mips {
            let size = [(hz.w() >> m).max(1), (hz.h() >> m).max(1)];
            let p = HzbPush {
                src: if m == 0 { depth.tex } else { hz.rw[m as usize - 1] },
                dst: hz.rw[m as usize],
                size,
                first: (m == 0) as u32,
                src_size: [depth.w(), depth.h()],
            };
            cmd.dispatch_px(x.pl.get(self.pipe), &p, size[0], size[1]);
            cmd.storage(&[hz]);
        }
    }
}
