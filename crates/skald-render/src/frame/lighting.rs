//! Licht mit Strahlen: Sonne, Lampen, Umgebung und Spiegelungen, noch verrauscht.
use super::{Ctx, glass::Glass, pipes::ids};
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Lighting {
    pipe: Pipe,
    /// Weniger oder mehr als ein Strahl je Punkt
    sparse: Pipe,
}
impl Lighting {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.compute("rt.slang", "lighting"), sparse: pl.compute("rt_sparse.slang", "lighting_sparse") }
    }
    /// `gi`: Indirektes und Spiegelungen mit Strahlen statt vorberechnetem Umgebungslicht
    /// `sparse`: Nicht jeder Punkt bekommt eigene Strahlen, siehe [`crate::Quality`]
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, gi: bool, glass: &Glass, sparse: bool) {
        let (t, cur, old) = (x.t, x.cur, x.old);
        let last = glass.clean(x).unwrap_or(&t.hdr[old]);
        let g = [
            &t.depth[cur],
            &t.albedo,
            &t.normal[cur],
            &t.material,
            &t.motion,
            &t.emissive,
            &t.depth[old],
            &t.normal[old],
            last,
        ];
        cmd.scope("light (rt)", |cmd| {
            cmd.sampled(&g).storage(&t.noisy.each_ref());
            let q = [
                t.depth[cur].tex,
                t.normal[cur].tex,
                t.material.tex,
                t.motion.tex,
                last.tex,
                t.depth[old].tex,
                t.noisy[0].rw[0],
                t.noisy[1].rw[0],
                t.noisy[2].rw[0],
                gi as u32,
            ];
            let pipe = if sparse { self.sparse } else { self.pipe };
            cmd.dispatch_px(x.pl.get(pipe), &ids(x.f, &q), t.res[0], t.res[1]);
        });
    }
}
