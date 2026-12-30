use crate::{Instance, View, frame::Ctx, res::any};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use skald_draw::{Format, Go, Pass, Plan, Step};
use skald_gpu::{Bound, Buffer, Cmd, Image, Pipe, Pipelines, Steps};

const FILE: &str = "raster_shade.slang";
const ENTRIES: [(&str, &str); 6] = [
    (FILE, "shade_plain"),
    (FILE, "shade_marked"),
    (FILE, "shade_rich"),
    (FILE, "shade_rich_marked"),
    ("raster_land.slang", "shade_land"),
    ("raster_far.slang", "shade_far"),
];

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct ShadeValues {
    split: u32,
    mirror: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kinds {
    pub rich: bool,
    pub marked: bool,
    pub land: bool,
    pub far: bool,
}
impl Kinds {
    pub fn of(v: &View, rich: bool) -> Self {
        let stuck = !v.decals.is_empty() || any(&v.instances, Instance::is_marked);
        Self { rich, marked: stuck || v.plan.is_some(), land: v.land.is_some(), far: false }
    }
    fn used(self) -> [bool; ENTRIES.len()] {
        let Self { rich, marked, land, far } = self;
        [!marked, marked, rich && !marked, rich && marked, land, far]
    }
}
pub struct Shade(Steps);
impl Shade {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        let made = Self(Steps::later(pl, pass()?));
        pl.soon(made.wanted(Kinds::default()));
        Ok(made)
    }
    pub fn wanted(&self, k: Kinds) -> impl Iterator<Item = Pipe> + use<> {
        let all: Vec<_> = self.0.pipes().iter().copied().zip(k.used()).collect();
        all.into_iter().filter(|p| p.1).map(|p| p.0)
    }
    pub fn record(
        &self,
        cmd: &Cmd,
        x: &Ctx,
        (visible, portraits, close): (&Buffer, u64, &Image),
        k: Kinds,
        mirror: bool,
    ) -> Result<()> {
        let t = x.t;
        let surface = t.surface.as_ref().context("the way without rays has no image for its surfaces")?;
        let color = t.made.as_ref().unwrap_or(&t.hdr[x.cur]);
        let images = [&t.vis, color, &t.motion, surface, close, &t.depth[x.cur], &t.full.taa[x.old]];
        let bound = Bound { buffers: &[x.f.into(), visible.into(), portraits.into()], images: &images };
        self.0.record(cmd, x.pl, &bound, &jobs(k, mirror && x.reset != 1, t.res));
        t.made.iter().for_each(|made| cmd.blit(made, &t.hdr[x.cur]));
        Ok(())
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<ShadeValues>("raster shade");
    let [frame, visible, portraits] = ["frame", "visible", "portraits"].map(|n| p.buffer(n));
    let numbers = p.image("numbers", Format::R32U);
    let (color, motion) = (p.image("color", Format::Rgba16F), p.image("motion", Format::Rgba16F));
    let surface = p.image("surface", Format::Rgba8);
    let close = p.image("close", Format::Rgba8);
    let depth = p.image("depth", Format::Depth32F);
    let before = p.image("before", Format::Rgba16F);
    for (file, entry) in ENTRIES {
        let step = Step::compute(file, entry, [8, 8, 1]);
        p.step(
            step.reads(&[frame, visible, portraits, numbers, close, depth, before]).writes(&[color, motion, surface]),
        );
    }
    p.done()
}
pub(super) fn jobs(k: Kinds, mirror: bool, [w, h]: [u32; 2]) -> [(Go, ShadeValues); ENTRIES.len()] {
    let values = ShadeValues { split: k.rich as u32, mirror: mirror as u32 };
    k.used().map(|on| (if on { Go::Over([w, h, 1]) } else { Go::Skip }, values))
}

#[test]
fn every_pixel_is_shaded_once() {
    let on =
        |rich, marked, land, far| jobs(Kinds { rich, marked, land, far }, false, [64, 32]).map(|j| j.0 != Go::Skip);
    assert_eq!(on(false, false, false, false), [true, false, false, false, false, false]);
    assert_eq!(on(true, false, false, true), [true, false, true, false, false, true]);
    assert_eq!(on(true, true, true, false), [false, true, false, true, true, false]);
    let first = jobs(Kinds::default(), true, [64, 32])[0];
    assert_eq!(first, (Go::Over([64, 32, 1]), ShadeValues { split: 0, mirror: 1 }));
}
