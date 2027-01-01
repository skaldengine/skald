use super::turn::{SIZE, TILE, Turn};
use crate::{
    AIR_CLOUDS, AirGpu, View,
    frame::{Ctx, pipes::F16},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec3Swizzles, Vec4};
use skald_draw::{Format, Go, Pass, Plan, Step};
use skald_gpu::{Bound, Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, Steps};

const DARK: u32 = 256;
const BAND: u32 = 16;
const KEEP: f32 = 0.5;
const LOOKS: f32 = 28.0;
const WHOLE: u32 = 1 << 31;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(super) struct CloudValues {
    at: [u32; 2],
    turned: [f32; 2],
    before: [f32; 2],
    keep: f32,
    steps: u32,
}
pub struct Clouds {
    steps: Steps,
    made: Option<[Image; 3]>,
    turn: Turn,
}
impl Clouds {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self { steps: Steps::later(pl, pass()?), made: None, turn: Turn::default() })
    }
    pub fn pipes(&self) -> &[Pipe] {
        self.steps.pipes()
    }
    pub fn fresh(&self) -> bool {
        self.turn.fresh
    }
    pub fn follow(&mut self, gpu: &Gpu, v: &View, [cam, origin]: [Vec3; 2], saves: bool) -> Result<()> {
        let a = &v.air.gpu;
        if a.on & AIR_CLOUDS == 0 {
            self.turn.rest();
            return Ok(());
        }
        if self.made.is_none() {
            let make = |name| gpu.image(&ImageDesc::d2(name, F16, SIZE, SIZE).storage());
            self.made = Some([make("cloud dome a")?, make("cloud dome b")?, make("cloud dome c")?]);
        }
        let at = (cam - origin).xz();
        let (place, above, looks) = (at - Vec2::from(a.cloud_drift), cam.y - a.cloud_low, looks(v, at));
        if saves && !a.clouded() {
            self.turn.stay_empty(place, above, looks);
        } else {
            self.turn.follow(place, above, looks);
        }
        Ok(())
    }
    pub fn fill(&self, a: &mut AirGpu) {
        let (t, Some(made)) = (&self.turn, &self.made) else { return };
        if a.on & AIR_CLOUDS == 0 {
            return;
        }
        let [was, now] = t.shown();
        (a.img[4], a.img[5]) = (made[was].tex, made[now].tex);
        a.img[14] = t.share() | if t.whole { WHOLE } else { 0 };
        (a.dome_x, a.dome_y) = (t.since(was).x, t.since(was).y);
        a.dome_now = t.since(now).into();
    }
    pub fn rests(&self) -> bool {
        self.turn.asleep()
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, dark: &Image, fine: f32) {
        let (t, Some(made)) = (&self.turn, &self.made) else { return };
        let [now, next] = t.drawn();
        let bound = Bound { buffers: &[x.f.into()], images: &[&made[now], &made[next], dark] };
        self.steps.record(cmd, x.pl, &bound, &jobs(t, (LOOKS * fine.clamp(0.6, 1.6)) as u32));
    }
}

fn looks(v: &View, at: Vec2) -> [f32; 8] {
    let a = &v.air.gpu;
    let front = Vec3::from(a.front);
    let k = ((front.z - at.dot(front.xy())) / a.front_width.max(1.0) * 0.5 + 0.5).clamp(0.0, 1.0);
    let w = Vec4::from(a.cloud_a).lerp(a.cloud_b.into(), k * k * (3.0 - 2.0 * k));
    let light = Vec3::from(v.env.sun_color).max_element() * v.env.sun_strength;
    let bright = 1.0 - 1.0 / (1.0 + light.max(0.0));
    let sun = v.env.sun_dir() * bright;
    [w.x, w.y, w.z, w.w, sun.x, sun.y, sun.z, bright]
}
pub(super) fn jobs(t: &Turn, steps: u32) -> [(Go, CloudValues); 2] {
    let [now, next] = t.drawn();
    let v = CloudValues {
        at: t.corner(),
        turned: (-t.since(next)).into(),
        before: t.between(next, now).into(),
        keep: if t.fresh { 0.0 } else { KEEP },
        steps,
    };
    let row = t.tile * BAND % DARK;
    let (dome, dark, row) = if t.fresh { (SIZE, DARK, 0) } else { (TILE, BAND, row) };
    [(Go::Over([dome, dome, 1]), v), (Go::Over([DARK, dark, 1]), CloudValues { at: [0, row], ..v })]
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<CloudValues>("raster clouds");
    let frame = p.buffer("frame");
    let old = p.image("old", Format::Rgba16F);
    let made = p.image("made", Format::Rgba16F);
    let dark = p.image("dark", Format::Rgba16F);
    let step = |entry| Step::compute("raster_clouds.slang", entry, [8, 8, 1]);
    p.step(step("dome_part").reads(&[frame, old]).writes(&[made]));
    p.step(step("dark_part").reads(&[frame]).writes(&[dark]));
    p.done()
}

#[test]
fn every_row_of_the_shadow_comes_up_in_one_dome() {
    let mut t = Turn::default();
    let mut rows = std::collections::BTreeSet::new();
    for _ in 0..=super::turn::TILES {
        t.follow(Vec2::ZERO, -900.0, [0.0; 8]);
        let [_, (Go::Over(size), v)] = jobs(&t, 28) else { panic!("the shadow is not drawn") };
        if !t.fresh {
            rows.extend(v.at[1]..v.at[1] + size[1]);
        }
    }
    assert_eq!(rows.len(), DARK as usize);
}
