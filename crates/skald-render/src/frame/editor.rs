//! Zusätze des Editors im Bild: Umrisse der Auswahl, Raster, und welches Ding wo liegt. Kostet ohne Editor nichts.
use super::{
    Ctx,
    pipes::{ids, overlay},
};
use crate::{
    Instance,
    view::{EditView, Pick, Picked},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use skald_gpu::{Attach, Buffer, Cmd, FRAMES, Gpu, Image, ImageDesc, Pipe, Pipelines, gpu_location_readback, vk};

/// Kopf der Antwort, danach ein Bit je Ding
const HEAD: usize = 16;
const SIZE: u64 = (HEAD as u64 + crate::MAX_INST as u64 / 32) * 4;
const FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TopPush {
    f: u64,
    mask: u32,
    depth: u32,
    outline: u32,
    axis: u32,
    at: f32,
    cell: f32,
    strength: f32,
    width: f32,
}
struct Asked {
    pick: Pick,
    /// Ding zu jeder Nummer in der Tabelle dieses Bildes
    ids: Vec<u32>,
}

pub struct Editor {
    pick: Pipe,
    mask: Pipe,
    top: Pipe,
    bits: Buffer,
    back: [Buffer; FRAMES],
    asked: [Option<Asked>; FRAMES],
    masks: Option<[Image; 2]>,
    /// Blick des letzten Bildes: Solange er steht, beruhigen sich die Umrisse
    seen: Mat4,
    pub answer: Option<Picked>,
}
impl Editor {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let file = "editor_pass.slang";
        Ok(Self {
            pick: pl.compute(file, "pick"),
            mask: pl.compute(file, "mask"),
            top: pl.add(overlay("editor overlay", file, ["vs", "fs"], FORMAT)),
            bits: gpu.gpu_buffer("editor pick", SIZE)?,
            back: [(); FRAMES].map(|_| gpu.buffer("editor answer", SIZE, gpu_location_readback()).unwrap()),
            asked: [(); FRAMES].map(|_| None),
            masks: None,
            seen: Mat4::ZERO,
            answer: None,
        })
    }
    /// Wartet noch eine Frage auf ihre Antwort?
    pub fn busy(&self) -> bool {
        self.asked.iter().any(|a| a.is_some())
    }

    /// `visible`: Liste der Cluster, auf die das Bild der Dreiecke zeigt. `vp`: Blick ohne Versatz
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, things: &[Instance], visible: u64, vp: Mat4, n: u64) {
        let slot = (n % FRAMES as u64) as usize;
        if let Some(a) = self.asked[slot].take() {
            self.answer = Some(read(&self.back[slot], &a));
        }
        let Some(e) = &x.v.edit else { return };
        cmd.scope("editor", |cmd| {
            cmd.sampled(&[&x.t.vis, &x.t.depth[x.cur]]);
            if let Some(p) = e.pick {
                self.ask(cmd, x, p, visible, slot);
                self.asked[slot] = Some(Asked { pick: p, ids: things.iter().map(|i| i.id).collect() });
            }
            let outline = things.iter().any(|i| e.marks.contains_key(&i.id));
            if outline {
                self.outline(cmd, x, e, things, visible, vp);
            }
            self.seen = vp;
            self.top(cmd, x, e, outline);
        });
    }
    fn ask(&self, cmd: &Cmd, x: &Ctx, p: Pick, visible: u64, slot: usize) {
        let (t, k) = (x.t, x.t.res[0] as f32 / x.t.out[0] as f32);
        let px = |v: f32, i: usize| (v * k).clamp(0.0, t.res[i] as f32 - 1.0) as u32;
        let from = [px(p.from[0].min(p.to[0]), 0), px(p.from[1].min(p.to[1]), 1)];
        let to = [px(p.from[0].max(p.to[0]), 0), px(p.from[1].max(p.to[1]), 1)];
        cmd.fill(&self.bits, 0, SIZE, 0);
        cmd.barrier();
        let half = |v: u64| [v as u32, (v >> 32) as u32];
        let ([a, b], [c, d]) = (half(visible), half(self.bits.addr));
        let list = [
            a,
            b,
            c,
            d,
            t.vis.tex,
            t.depth[x.cur].tex,
            from[0],
            from[1],
            to[0],
            to[1],
            px(p.from[0], 0),
            px(p.from[1], 1),
        ];
        cmd.dispatch_px(x.pl.get(self.pick), &ids(x.f, &list), to[0] - from[0] + 1, to[1] - from[1] + 1);
        cmd.barrier();
        cmd.copy_buffer(&self.bits, 0, &self.back[slot], 0, SIZE);
    }
    /// Deckung der markierten Dinge je Pixel der Ausgabe, über mehrere Bilder gemittelt
    fn outline(&mut self, cmd: &Cmd, x: &Ctx, e: &EditView, things: &[Instance], visible: u64, vp: Mat4) {
        let [w, h] = x.t.out;
        if self.masks.as_ref().is_none_or(|m| [m[0].w(), m[0].h()] != x.t.out) {
            self.masks.take().into_iter().flatten().for_each(|i| cmd.gpu.destroy_image(i));
            let mk = |n| cmd.gpu.image(&ImageDesc::d2(n, FORMAT, w, h).storage());
            let (Ok(a), Ok(b)) = (mk("editor mask a"), mk("editor mask b")) else { return };
            self.masks = Some([a, b]);
            self.seen = Mat4::ZERO;
        }
        let Some(m) = &self.masks else { return };
        cmd.sampled(&[&m[x.old]]).storage(&[&m[x.cur]]);
        let marks: Vec<u32> = things.iter().map(|i| e.marks.get(&i.id).copied().unwrap_or(0)).collect();
        let half = |v: u64| [v as u32, (v >> 32) as u32];
        let ([a, b], [c, d]) = (half(visible), half(cmd.data(&marks)));
        let keep = if self.seen.abs_diff_eq(vp, 1e-5) { 0.88f32 } else { 0.0 };
        let list = [a, b, c, d, x.t.vis.tex, m[x.old].tex, m[x.cur].rw[0], w, h, keep.to_bits()];
        cmd.dispatch_px(x.pl.get(self.mask), &ids(x.f, &list), w, h);
        cmd.sampled(&[&m[x.cur]]);
    }
    fn top(&self, cmd: &Cmd, x: &Ctx, e: &EditView, outline: bool) {
        if !outline && e.grid.is_none() {
            return;
        }
        let g = e.grid;
        let p = TopPush {
            f: x.f,
            mask: self.masks.as_ref().filter(|_| outline).map_or(0, |m| m[x.cur].tex),
            depth: x.t.depth[x.cur].tex,
            outline: outline as u32,
            axis: g.map_or(1, |g| g.axis),
            at: g.map_or(0.0, |g| g.at),
            cell: g.map_or(1.0, |g| g.cell),
            strength: g.map_or(0.0, |g| g.strength),
            width: (x.t.out[1] as f32 / 900.0).clamp(1.0, 2.5),
        };
        cmd.render(&[Attach { img: &x.t.full.ldr, clear: None }], None, |c| {
            c.bind(x.pl.get(self.top), &p);
            c.draw(3, 1);
        });
    }
}

fn read(b: &Buffer, a: &Asked) -> Picked {
    let d: &[u32] = bytemuck::cast_slice(&b.read()[..SIZE as usize]);
    let v = |i: usize| Vec3::new(f32::from_bits(d[i]), f32::from_bits(d[i + 1]), f32::from_bits(d[i + 2]));
    let mut all: Vec<u32> =
        (0..a.ids.len()).filter(|i| d[HEAD + i / 32] >> (i % 32) & 1 != 0).map(|i| a.ids[i]).collect();
    all.sort_unstable();
    all.dedup();
    Picked {
        tag: a.pick.tag,
        id: (d[0] > 0).then(|| a.ids.get(d[0] as usize - 1).copied()).flatten(),
        at: (d[1] > 0).then(|| (v(2), v(5))),
        ids: all,
    }
}
