use super::{Ctx, RayImages, glass::Glass, lighting::Push, sieve::CLUSTERS};
use skald_gpu::{Cmd, Pipe, PipeDesc, Pipelines};

pub struct FarMirror {
    pipe: Pipe,
    pub shown: bool,
}
impl FarMirror {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.later(PipeDesc::compute("rt_mirror.slang", "lighting_mirror")), shown: false }
    }
    pub fn pipe(&self) -> Pipe {
        self.pipe
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, g: &RayImages, visible: u64, glass: &Glass) -> bool {
        if !self.shown || !x.pl.made(self.pipe) {
            return false;
        }
        let (t, cur, old) = (x.t, x.cur, x.old);
        let last = glass.clean(x).unwrap_or(&t.hdr[old]);
        let (out, turn) = (&g.work[1][1], &g.work[0][1]);
        let read = [&t.depth[cur], &g.normal[cur], &g.material, &g.albedo, &t.vis, last, &t.depth[old], &t.motion];
        let was = &g.normal[old];
        cmd.scope("far mirrors (rt)", |cmd| {
            cmd.anew(&[turn]).sampled(&read).sampled(&[was]).storage(&[out, turn]);
            let v = [
                t.depth[cur].tex,
                g.normal[cur].tex,
                g.material.tex,
                g.albedo.tex,
                t.vis.tex,
                last.tex,
                t.depth[old].tex,
                turn.rw[0],
                out.rw[0],
                0,
                1,
                0,
                t.motion.tex,
                0,
                CLUSTERS,
                was.tex,
            ];
            let p = Push { f: x.f, pools: [0; 2], visible, v };
            cmd.dispatch_px(x.pl.get(self.pipe), &p, t.res[0], t.res[1]);
        });
        true
    }
}
