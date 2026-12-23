//! Regen, Hagel, Flocken und Sand zeichnen. Die Teile entstehen im Shader, hier steht nur, wie viele es sind.
use super::super::{Ctx, pipes::veil};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Pipe, Pipelines};

pub struct Rain {
    fall: Pipe,
    splash: Pipe,
    drip: Pipe,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    depth: u32,
    kind: u32,
    count: u32,
    /// Siehe `Glass::side`
    pane: u32,
}
impl Rain {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut add = |name, vs| pl.add(veil(name, "rain.slang", [vs, "fall_fs"]));
        Self { fall: add("rain", "fall_vs"), splash: add("splashes", "splash_vs"), drip: add("drips", "drip_vs") }
    }
    /// `most`: Teile bei voller Stärke
    pub fn draw(&self, c: &Cmd, x: &Ctx, fine: f32, pane: u32) {
        let a = &x.v.air.gpu;
        let run = |pipe: Pipe, kind: u32, k: f32, most: f32| {
            let count = (k.clamp(0.0, 1.5) * most * fine) as u32;
            if count > 0 {
                c.bind(x.pl.get(pipe), &Push { f: x.f, depth: x.t.depth[x.cur].tex, kind, count, pane });
                c.draw(count * 6, 1);
            }
        };
        run(self.splash, 0, a.rain, 9000.0);
        run(self.splash, 1, a.hail, 5000.0);
        run(self.drip, 0, if a.drip > 0.01 { 1.0 } else { 0.0 }, 7000.0);
        run(self.fall, 0, a.rain, 30_000.0);
        run(self.fall, 1, a.hail, 9000.0);
        run(self.fall, 2, a.snow, 26_000.0);
        run(self.fall, 3, a.sand, 24_000.0);
    }
}
