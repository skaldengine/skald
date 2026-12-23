//! Licht von allem, was leuchtet oder angestrahlt ist: erst ein kleines Bild davon, dann Strahlen in Stufen, von den
//! fernen zu den nahen. Die Kosten sind immer gleich, egal was leuchtet.
use super::{
    Ctx,
    paint::{Lists, Paint},
    targets::Halo,
};
use crate::frame::pipes::{F16, overlay};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Blend, Cmd, Kind, Pipe, Pipelines};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GlowPush {
    f: u64,
    emit: u32,
    far: u32,
    dst: u32,
    level: u32,
    out: [u32; 3],
    last: u32,
    size: [f32; 2],
    per: f32,
    near: u32,
    src_rw: u32,
    dst_rw: u32,
    dst_size: [f32; 2],
}
/// So weit zählt, was im Weg steht, für dunkle Ecken: Meter
const CLOSE: f32 = 2.5;

pub struct Glow {
    pack: Pipe,
    shrink: Pipe,
    cascade: Pipe,
    collect: Pipe,
    add: Pipe,
}
impl Glow {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "flat_glow.slang";
        let mut add = overlay("flat glow", file, ["add_vs", "add_fs"], F16);
        if let Kind::Graphics { colors, blend, .. } = &mut add.kind {
            (*colors, *blend) = (vec![F16; 3], Blend::Add);
        }
        Self {
            pack: pl.compute(file, "pack"),
            shrink: pl.compute(file, "shrink"),
            cascade: pl.compute(file, "cascade"),
            collect: pl.compute(file, "collect"),
            add: pl.add(add),
        }
    }
    /// Nach den Lampen und vor den Bildern
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, paint: &Paint, lists: &Lists) {
        let h: &Halo = &x.t.halo;
        let size = [h.emit.w(), h.emit.h()];
        let fsize = size.map(|s| s as f32);
        let per = fsize[1] / (x.t.size[1] as f32 / x.w.fit.texels);
        // Ohne Lücke bis über das ganze Bild
        let long = fsize[0].hypot(fsize[1]);
        let last = (0..h.levels).find(|n| 0.5 * 4f32.powi(*n as i32 + 1) >= long).unwrap_or(h.levels - 1);
        let near = (0..last).find(|n| 0.5 * 4f32.powi(*n as i32 + 1) >= CLOSE * per).unwrap_or(last);
        let base = GlowPush { f: x.f, size: fsize, per, last, near, ..Zeroable::zeroed() };
        cmd.render(&[Attach { img: &h.raw, clear: Some([0.0; 4]) }], None, |c| paint.emit(c, x, lists));
        cmd.sampled(&[&h.raw]).storage(&[&h.emit]);
        let q = GlowPush { far: h.raw.tex, dst_rw: h.emit.rw[0], ..base };
        cmd.dispatch_px(x.pl.get(self.pack), &q, size[0], size[1]);
        for m in 1..h.emit.mips as usize {
            cmd.barrier();
            let s = |m: usize| size.map(|s| (s >> m).max(1));
            let (a, b) = (s(m - 1).map(|v| v as f32), s(m));
            let dst_size = b.map(|v| v as f32);
            let q = GlowPush { size: a, dst_size, src_rw: h.emit.rw[m - 1], dst_rw: h.emit.rw[m], ..base };
            cmd.dispatch_px(x.pl.get(self.shrink), &q, b[0], b[1]);
        }
        cmd.sampled(&[&h.emit]);
        let mut far = &h.steps[1];
        for n in (0..=last).rev() {
            let dst = &h.steps[n as usize & 1];
            cmd.sampled(&[far]).storage(&[dst]);
            let whole = [dst.w(), dst.h()];
            let q = GlowPush {
                emit: h.emit.tex,
                far: far.tex,
                level: n,
                dst_rw: dst.rw[0],
                dst_size: whole.map(|v| v as f32),
                ..base
            };
            let used = size.map(|s| s.div_ceil(1 << n) * (2 << n));
            cmd.dispatch_px(x.pl.get(self.cascade), &q, used[0].min(whole[0]), used[1].min(whole[1]));
            far = dst;
        }
        let [a, b, c] = &h.out;
        cmd.sampled(&[far]).storage(&[a, b, c]);
        let dst_size = [far.w() as f32, far.h() as f32];
        let q = GlowPush { far: far.tex, out: [a.rw[0], b.rw[0], c.rw[0]], dst_size, ..base };
        cmd.dispatch_px(x.pl.get(self.collect), &q, size[0], size[1]);
        cmd.sampled(&[a, b, c]);
        let l = &x.t.light;
        let q = GlowPush { out: [a.tex, b.tex, c.tex], ..base };
        cmd.render(&[&l[0], &l[1], &l[2]].map(|img| Attach { img, clear: None }), None, |c| {
            c.bind(x.pl.get(self.add), &q);
            c.draw(3, 1);
        });
        cmd.sampled(&[&l[0], &l[1], &l[2]]);
    }
}
