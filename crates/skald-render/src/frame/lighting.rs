//! Licht mit Strahlen: Lichtgitter, erste Wahl der Lampen, dann Sonne, Lampen, Umgebung und Spiegelungen, noch
//! verrauscht.
use super::{Ctx, RayImages, glass::Glass};
use crate::Quality;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Extra, Image, Kind, Pipe, PipeDesc, Pipelines, vk};

pub struct Lighting {
    first: Pipe,
    pipe: Pipe,
    /// `pipe` und `sparse` mit allem, was Glas und Aufkleber an Strahlen ändern. Ohne sie zahlt niemand dafür
    clear: [Pipe; 2],
    /// Weniger als ein Strahl je Punkt
    sparse: Pipe,
    /// Mehrere, ohne und mit Glas. Gebaut wird das erst, wenn es jemand einstellt
    many: [Pipe; 2],
    /// Dasselbe Licht wie `pipe` mit einer Strahlen-Pipeline, wo sie eingeschaltet ist
    rays: Pipe,
}
pub struct How<'a> {
    pub q: &'a Quality,
    pub g: &'a RayImages,
    pub visible: u64,
    pub lamps: u32,
    pub glass: &'a Glass,
    pub was: &'a Image,
}
/// Adressen und Nummern, wie `Push` in lamp_first.slang und rt.slang sie erwartet
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    pools: [u64; 2],
    visible: u64,
    v: [u32; 14],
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
        Self {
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
        }
    }
    /// Welche Fassung zu diesen Einstellungen gehört. `clear`: Glas oder Aufkleber ändern das Licht
    fn fit(&self, q: &Quality, clear: bool) -> Pipe {
        match clear {
            clear if q.samples > 1 => self.many[clear as usize],
            true => self.clear[q.sparse() as usize],
            false if q.sparse() => self.sparse,
            false => self.pipe,
        }
    }
    /// Alles, was mit diesen Einstellungen drankommen kann
    pub fn wanted(&self, q: &Quality, clear: bool) -> impl Iterator<Item = Pipe> + use<> {
        [Some(self.fit(q, false)), clear.then(|| self.fit(q, true))].into_iter().flatten()
    }
    /// Was für die übrigen Einstellungen einspringt, solange ihre Fassung noch entsteht
    pub fn rare(&self) -> impl Iterator<Item = Pipe> + use<> {
        std::iter::once(self.clear[0])
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, how: How) {
        let How { q, g, visible, lamps, glass, was } = how;
        let (t, cur, old) = (x.t, x.cur, x.old);
        let last_hdr = glass.clean(x).unwrap_or(&t.hdr[old]);
        let read = [
            &t.depth[cur],
            &g.albedo,
            &g.normal[cur],
            &g.material,
            &t.motion,
            &g.emissive,
            &t.vis,
            &t.depth[old],
            &g.normal[old],
            last_hdr,
            was,
            &g.hist[old][2],
        ];
        // `now` lebt nur in diesem Bild, `last` trägt die Wahl ins nächste
        let [now, last] = [g.pool[0].addr, g.pool[1].addr];
        let plain = q.reference as u32;
        cmd.anew(&g.noisy.each_ref()).sampled(&read).storage(&g.noisy.each_ref());
        if lamps > 0 {
            cmd.scope("lamps", |cmd| {
                let mut v = [0; 14];
                v[..9].copy_from_slice(&[
                    t.depth[cur].tex,
                    g.normal[cur].tex,
                    g.material.tex,
                    g.albedo.tex,
                    t.motion.tex,
                    t.vis.tex,
                    was.tex,
                    g.normal[old].tex,
                    plain,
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
