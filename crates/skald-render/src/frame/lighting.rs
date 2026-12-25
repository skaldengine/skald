//! Licht mit Strahlen: Lichtgitter, erste Wahl der Lampen, dann Sonne, Lampen, Umgebung und Spiegelungen, noch
//! verrauscht.
use super::{Ctx, glass::Glass};
use crate::{Quality, lamps::Store};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Extra, Gpu, Image, Kind, Pipe, PipeDesc, Pipelines, vk};

pub struct Lighting {
    first: Pipe,
    pipe: Pipe,
    /// `pipe` und `sparse` mit allem, was Glas und Aufkleber an Strahlen ändern. Ohne sie zahlt niemand dafür
    clear: [Pipe; 2],
    pub(crate) lamps: Store,
    /// Weniger als ein Strahl je Punkt
    sparse: Pipe,
    /// Mehrere, ohne und mit Glas. Gebaut wird das erst, wenn es jemand einstellt
    many: [Pipe; 2],
    /// Dasselbe Licht wie `pipe` mit einer Strahlen-Pipeline, wo sie eingeschaltet ist
    rays: Pipe,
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
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        use vk::ShaderStageFlags as S;
        let entries = vec![
            ("lighting_rays", S::RAYGEN_KHR),
            ("sky_seen", S::MISS_KHR),
            ("surface", S::CLOSEST_HIT_KHR),
            ("leaf", S::ANY_HIT_KHR),
        ];
        let file = "rt_rays.slang";
        Ok(Self {
            first: pl.compute("lamp_first.slang", "lamp_first"),
            pipe: pl.compute("rt.slang", "lighting"),
            clear: [
                pl.later(PipeDesc::compute("rt_clear.slang", "lighting_clear")),
                pl.later(PipeDesc::compute("rt_sparse_clear.slang", "lighting_sparse_clear")),
            ],
            lamps: Store::new(gpu, pl)?,
            sparse: pl.later(PipeDesc::compute("rt_sparse.slang", "lighting_sparse")),
            many: [("rt_many.slang", "lighting_many"), ("rt_many_clear.slang", "lighting_many_clear")]
                .map(|(file, entry)| pl.later(PipeDesc::compute(file, entry))),
            rays: pl.add(PipeDesc { name: "lighting_rays", file, entries, kind: Kind::Rays { depth: 1 } }),
        })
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
    /// `visible`: Liste der gezeichneten Cluster. `glass`: ob es Glas oder Aufkleber gibt. `was`: Tiefe des
    /// letzten Bildes ohne Bilder, die in der Welt stehen
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, q: &Quality, visible: u64, glass: &Glass, was: &Image) {
        let (t, cur, old) = (x.t, x.cur, x.old);
        let last_hdr = glass.clean(x).unwrap_or(&t.hdr[old]);
        let g = [
            &t.depth[cur],
            &t.albedo,
            &t.normal[cur],
            &t.material,
            &t.motion,
            &t.emissive,
            &t.vis,
            &t.depth[old],
            &t.normal[old],
            last_hdr,
            was,
            &t.hist[old][2],
        ];
        // `now` lebt nur in diesem Bild, `last` trägt die Wahl ins nächste
        let [now, last] = [t.pool[0].addr, t.pool[1].addr];
        let plain = q.reference as u32;
        cmd.anew(&t.noisy.each_ref()).sampled(&g).storage(&t.noisy.each_ref());
        if self.lamps.now.count > 0 {
            cmd.scope("lamps", |cmd| {
                let mut v = [0; 14];
                v[..9].copy_from_slice(&[
                    t.depth[cur].tex,
                    t.normal[cur].tex,
                    t.material.tex,
                    t.albedo.tex,
                    t.motion.tex,
                    t.vis.tex,
                    was.tex,
                    t.normal[old].tex,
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
                t.normal[cur].tex,
                t.material.tex,
                t.albedo.tex,
                t.vis.tex,
                last_hdr.tex,
                t.depth[old].tex,
                t.noisy[0].rw[0],
                t.noisy[1].rw[0],
                t.noisy[2].rw[0],
                q.gi as u32,
                plain,
                t.motion.tex,
                t.hist[old][2].tex,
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
