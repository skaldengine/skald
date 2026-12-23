//! Licht mit Strahlen: Sonne, Lampen, Umgebung und Spiegelungen, noch verrauscht.
use super::{Ctx, glass::Glass, pipes::ids};
use skald_gpu::{Cmd, Extra, Kind, Pipe, PipeDesc, Pipelines, vk};

pub struct Lighting {
    pipe: Pipe,
    /// Weniger oder mehr als ein Strahl je Punkt
    sparse: Pipe,
    /// Dasselbe Licht wie `pipe` mit einer Strahlen-Pipeline, wo sie eingeschaltet ist
    rays: Pipe,
}
impl Lighting {
    pub fn new(pl: &mut Pipelines) -> Self {
        use vk::ShaderStageFlags as S;
        let entries = vec![
            ("lighting_rays", S::RAYGEN_KHR),
            ("sky_seen", S::MISS_KHR),
            ("surface", S::CLOSEST_HIT_KHR),
            ("leaf", S::ANY_HIT_KHR),
        ];
        let file = "rt_rays.slang";
        let rays = pl.add(PipeDesc { name: "lighting_rays", file, entries, kind: Kind::Rays { depth: 1 } });
        let sparse = pl.compute("rt_sparse.slang", "lighting_sparse");
        Self { pipe: pl.compute("rt.slang", "lighting"), sparse, rays }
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
            match x.pl.rays(self.rays).filter(|_| !sparse && cmd.gpu.extras.on(Extra::RayPipeline)) {
                Some(r) => cmd.trace(r, &ids(x.f, &q), t.res[0], t.res[1]),
                None => cmd.dispatch_px(x.pl.get(pipe), &ids(x.f, &q), t.res[0], t.res[1]),
            }
        });
    }
}
