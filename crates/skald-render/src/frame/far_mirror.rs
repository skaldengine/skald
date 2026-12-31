use super::{Ctx, RayImages, glass::Glass, sieve::CLUSTERS};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Pipe, PipeDesc, Pipelines};

pub struct FarMirror {
    pipe: Pipe,
    pub shown: bool,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    pools: [u64; 2],
    visible: u64,
    v: [u32; 14],
}
impl FarMirror {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.later(PipeDesc::compute("rt_mirror.slang", "lighting_mirror")), shown: false }
    }
    pub fn pipe(&self) -> Pipe {
        self.pipe
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, g: &RayImages, visible: u64, glass: &Glass) {
        if !self.shown || !x.pl.made(self.pipe) {
            return;
        }
        let (t, cur, old) = (x.t, x.cur, x.old);
        let last = glass.clean(x).unwrap_or(&t.hdr[old]);
        let out = &g.work[1][1];
        let read = [&t.depth[cur], &g.normal[cur], &g.material, &g.albedo, &t.vis, last, &t.depth[old], &t.motion];
        cmd.scope("far mirrors (rt)", |cmd| {
            cmd.sampled(&read).storage(&[out]);
            let v = [
                t.depth[cur].tex,
                g.normal[cur].tex,
                g.material.tex,
                g.albedo.tex,
                t.vis.tex,
                last.tex,
                t.depth[old].tex,
                0,
                out.rw[0],
                0,
                1,
                0,
                t.motion.tex,
                CLUSTERS,
            ];
            let p = Push { f: x.f, pools: [0; 2], visible, v };
            cmd.dispatch_px(x.pl.get(self.pipe), &p, t.res[0], t.res[1]);
        });
    }
}
