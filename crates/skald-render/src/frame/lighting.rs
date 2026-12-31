use super::{Ctx, RayImages, glass::Glass, sieve::CLUSTERS};
use crate::Quality;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Extra, Image, Kind, Pipe, PipeDesc, Pipelines, vk};

pub struct Lighting {
    first: Pipe,
    pipe: Pipe,
    clear: [Pipe; 2],
    sparse: Pipe,
    many: [Pipe; 2],
    rays: Pipe,
    dead: Vec<Pipe>,
}
pub struct How<'a> {
    pub q: &'a Quality,
    pub g: &'a RayImages,
    pub visible: u64,
    pub lamps: u32,
    pub glass: &'a Glass,
    pub was: &'a Image,
    pub fog: &'a Image,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Push {
    pub f: u64,
    pub pools: [u64; 2],
    pub visible: u64,
    pub v: [u32; 16],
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
        let mut new = Self {
            first: pl.compute("lamp_first.slang", "lamp_first"),
            pipe: pl.compute("rt.slang", "lighting"),
            clear: [
                pl.later(PipeDesc::compute("rt_clear.slang", "lighting_clear")),
                pl.later(PipeDesc::compute("rt_sparse_clear.slang", "lighting_sparse_clear")),
            ],
            sparse: pl.later(PipeDesc::compute("rt_sparse.slang", "lighting_sparse")),
            many: [("rt_many.slang", "lighting_many"), ("rt_many_clear.slang", "lighting_many_clear")]
                .map(|(file, entry)| pl.later(PipeDesc::compute(file, entry))),
            rays: pl.add(PipeDesc { name: "lighting_rays", file, entries, kind: Kind::Rays { depth: 1 } }),
            dead: vec![],
        };
        let small = [new.sparse, new.clear[1], new.many[0], new.many[1]];
        new.dead = small.into_iter().filter(|p| pl.died(*p)).collect();
        new
    }
    fn fit(&self, q: &Quality, clear: bool) -> Pipe {
        match clear {
            clear if q.samples > 1 => self.many[clear as usize],
            true => self.clear[q.sparse() as usize],
            false if q.sparse() => self.sparse,
            false => self.pipe,
        }
    }
    pub fn wanted(&self, q: &Quality, clear: bool) -> impl Iterator<Item = Pipe> + use<> {
        let there = |p: &Pipe| !self.dead.contains(p);
        let all = [Some(self.fit(q, false)), clear.then(|| self.fit(q, true))];
        all.map(|p| p.filter(there)).into_iter().flatten()
    }
    pub fn rare(&self) -> impl Iterator<Item = Pipe> + use<> {
        std::iter::once(self.clear[0])
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, how: How) {
        let How { q, g, visible, lamps, glass, was, fog } = how;
        let (t, cur, old) = (x.t, x.cur, x.old);
        let last_hdr = glass.clean(x).unwrap_or(&t.hdr[old]);
        let read = [
            &t.depth[cur],
            &g.albedo,
            &g.normal[cur],
            &g.material,
            &t.motion,
            &g.drift,
            &g.emissive,
            &t.vis,
            &t.depth[old],
            &g.normal[old],
            last_hdr,
            was,
            &g.hist[old][2],
            fog,
        ];
        let [now, last] = [g.pool[0].addr, g.pool[1].addr];
        let plain = q.reference as u32;
        cmd.anew(&g.noisy.each_ref()).sampled(&read).storage(&g.noisy.each_ref());
        if lamps > 0 {
            cmd.scope("lamps", |cmd| {
                let mut v = [0; 16];
                v[..10].copy_from_slice(&[
                    t.depth[cur].tex,
                    g.normal[cur].tex,
                    g.material.tex,
                    g.albedo.tex,
                    t.motion.tex,
                    t.vis.tex,
                    was.tex,
                    g.normal[old].tex,
                    plain,
                    g.drift.tex,
                ]);
                let p = Push { f: x.f, pools: [last, now], visible, v };
                cmd.dispatch_px(x.pl.get(self.first), &p, t.res[0], t.res[1]);
                cmd.barrier();
            });
        }
        cmd.scope("light (rt)", |cmd| {
            let v = [
                t.depth[cur].tex,
                g.normal[cur].tex,
                g.material.tex,
                g.albedo.tex,
                t.vis.tex,
                last_hdr.tex,
                t.depth[old].tex,
                g.noisy[0].rw[0],
                g.noisy[1].rw[0],
                g.noisy[2].rw[0],
                q.gi as u32,
                plain,
                t.motion.tex,
                g.hist[old][2].tex,
                CLUSTERS,
                0,
            ];
            let p = Push { f: x.f, pools: [now, last], visible, v };
            let clear = glass.marks();
            let full = if clear { self.clear[0] } else { self.pipe };
            let pipe = Some(self.fit(q, clear)).filter(|p| x.pl.made(*p)).unwrap_or(full);
            let whole = pipe == self.pipe;
            match x.pl.rays(self.rays).filter(|_| whole && cmd.gpu.extras.on(Extra::RayPipeline)) {
                Some(r) => cmd.trace(r, &p, t.res[0], t.res[1]),
                None => cmd.dispatch_px(x.pl.get(pipe), &p, t.res[0], t.res[1]),
            }
            cmd.barrier();
        });
    }
}
