use crate::{AIR_WEATHER, AirGpu, View, frame::Ctx};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Blend, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Bound, Cmd, Pipe, Pipelines, Steps};

const DRAWS: [(&str, &str); 3] = [("splashes", "splash_vs"), ("drips", "drip_vs"), ("rain", "fall_vs")];

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct RainValues {
    kind: u32,
}
pub struct Rain(Steps);
impl Rain {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self(Steps::later(pl, pass()?)))
    }
    pub fn pipes(&self) -> &[Pipe] {
        self.0.pipes()
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, fine: f32) {
        let a = &x.v.air.gpu;
        let snow = if plain_snow(x.v) { x.v.env.snowfall } else { a.snow };
        let bound = Bound { buffers: &[x.f.into()], images: &[&x.t.hdr[x.cur], &x.t.mask, &x.t.depth[x.cur]] };
        for (kind, counts) in falls([a.rain, a.hail, snow, a.sand], a.drip, fine).into_iter().enumerate() {
            let go = |n| if n > 0 { Go::Draw { corners: n * 6, copies: 1 } } else { Go::Skip };
            self.0.record(cmd, x.pl, &bound, &counts.map(|n| (go(n), RainValues { kind: kind as u32 })));
        }
    }
}
fn plain_snow(v: &View) -> bool {
    v.env.snowfall > 0.0 && v.air.gpu.on & AIR_WEATHER == 0
}
pub fn air_of(v: &View) -> u32 {
    v.air.gpu.on | if plain_snow(v) { AIR_WEATHER } else { 0 }
}
pub fn blow(v: &View, a: &mut AirGpu) {
    if plain_snow(v) {
        a.wind = [v.env.wind * 0.9, v.env.wind * 0.4];
        a.snow_path = [a.drift[0] * 0.5625, v.time * -0.775, a.drift[1] * 0.6252];
    }
}
fn falls([rain, hail, snow, sand]: [f32; 4], drip: f32, fine: f32) -> [[u32; 3]; 4] {
    let n = |k: f32, most: f32| (k.clamp(0.0, 1.5) * most * fine) as u32;
    let drips = if drip > 0.01 { 1.0 } else { 0.0 };
    [
        [n(rain, 9000.0), n(drips, 7000.0), n(rain, 30_000.0)],
        [n(hail, 5000.0), 0, n(hail, 9000.0)],
        [0, 0, n(snow, 26_000.0)],
        [0, 0, n(sand, 24_000.0)],
    ]
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<RainValues>("raster rain");
    let frame = p.buffer("frame");
    let targets = [("color", Format::Rgba16F), ("mask", Format::Rg8)].map(|(n, f)| p.image(n, f));
    let depth = p.image("depth", Format::Depth32F);
    let draws = DRAWS.map(|(name, vs)| Draw::new(name, "raster_rain.slang", [vs, "fall_fs"]).blend(Blend::Premul));
    p.step(Step::raster(&targets.map(|image| Target { image, clear: None }), None, &draws).reads(&[frame, depth]));
    p.done()
}

#[test]
fn only_what_falls_is_drawn() {
    assert_eq!(falls([0.0; 4], 0.0, 1.0), [[0; 3]; 4]);
    assert_eq!(falls([0.0, 0.0, 1.0, 0.0], 0.0, 0.5), [[0; 3], [0; 3], [0, 0, 13_000], [0; 3]]);
    assert_eq!(falls([1.0, 0.0, 0.0, 0.0], 0.5, 1.0)[0], [9000, 7000, 30_000]);
}
