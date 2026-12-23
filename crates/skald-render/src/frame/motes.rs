//! Staub, der im Licht tanzt: `env.dust` und `dust` an einem Dunst.
use super::{Ctx, fog::Fog, pipes::veil};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Pipe, Pipelines};

const MOTES: u32 = 12000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    fog: u32,
    depth: u32,
    dust: f32,
    pad: u32,
}
pub struct Motes {
    pipe: Pipe,
}
impl Motes {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.add(veil("motes", "motes.slang", ["motes_vs", "motes_fs"])) }
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, fog: &Fog) {
        let dust = x.v.env.dust;
        if dust <= 0.0 && x.v.mists.iter().all(|m| m.dust <= 0.0) {
            return;
        }
        cmd.scope("dust", |cmd| {
            let p = Push { f: x.f, fog: fog.light(x.cur).tex, depth: x.t.depth[x.cur].tex, dust, pad: 0 };
            let onto = [&x.t.hdr[x.cur], &x.t.mask].map(|img| Attach { img, clear: None });
            cmd.render(&onto, None, |c| {
                c.bind(x.pl.get(self.pipe), &p);
                c.draw(MOTES * 6, 1);
            });
        });
    }
}
