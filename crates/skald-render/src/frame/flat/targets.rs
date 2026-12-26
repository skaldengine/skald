use crate::{FlatView, frame::pipes::F16};
use anyhow::Result;
use skald_gpu::{Gpu, Image, ImageDesc, vk};

pub const SCENE: vk::Format = vk::Format::B10G11R11_UFLOAT_PACK32;

pub fn picture(wide: bool) -> vk::Format {
    if wide { F16 } else { vk::Format::R8G8B8A8_UNORM }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Want {
    pub out: [u32; 2],
    pub size: [u32; 2],
    half: bool,
    pub wide: bool,
}
impl Want {
    pub fn new(w: &FlatView, out: [u32; 2], wide: bool) -> Self {
        let edge = if w.fit.pixel { 2.0 } else { 0.0 };
        let size = w.fit.size.map(|s| (((s * w.fit.texels).round() + edge) as u32).clamp(8, 8192));
        Self { out, size, half: !w.fit.pixel, wide }
    }
    pub fn light(&self) -> [u32; 2] {
        if self.half { self.size.map(|s| s.div_ceil(2)) } else { self.size }
    }
}
pub struct Targets {
    pub want: Want,
    pub size: [u32; 2],
    pub scene: Image,
    pub behind: Option<Image>,
    pub light: [Image; 3],
    pub mask: Image,
    pub halo: Halo,
    pub bloom: Vec<Image>,
    pub bloom_up: Vec<Image>,
    pub ldr: Image,
}
impl Targets {
    pub fn need_behind(&mut self, gpu: &Gpu) -> Result<()> {
        if self.behind.is_none() {
            self.behind = Some(gpu.image(&ImageDesc::d2("flat behind", SCENE, self.size[0], self.size[1]))?);
        }
        Ok(())
    }
}
pub struct Halo {
    pub raw: Image,
    pub emit: Image,
    pub steps: [Image; 2],
    pub out: [Image; 3],
    pub levels: u32,
}
const HIGH: u32 = 270;
pub struct Cells {
    pub size: [u32; 2],
    pub wide: [u32; 2],
    pub mips: u32,
    pub levels: u32,
}
impl Cells {
    pub fn new(size: [u32; 2]) -> Self {
        let k = size[1].div_ceil(HIGH).max(1);
        let s = size.map(|s| s.div_ceil(k));
        let levels = 6;
        let wide = s.map(|v| (0..levels).map(|n| v.div_ceil(1 << n) * (2 << n)).max().unwrap());
        Self { size: s, wide, mips: levels.min(s[0].min(s[1]).ilog2() + 1), levels }
    }
}
impl Halo {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Result<Self> {
        let Cells { size: s, wide, mips, levels } = Cells::new(size);
        let d = |n: &'static str, s: [u32; 2]| ImageDesc::d2(n, F16, s[0], s[1]);
        let out = || gpu.image(&d("flat glow light", s).storage());
        Ok(Self {
            raw: gpu.image(&d("flat glow", s).color())?,
            emit: gpu.image(&d("flat glow", s).mips(mips).storage())?,
            steps: [gpu.image(&d("flat rays", wide).storage())?, gpu.image(&d("flat rays", wide).storage())?],
            out: [out()?, out()?, out()?],
            levels,
        })
    }
}
pub const GLOW: u32 = 5;

impl Targets {
    pub fn new(gpu: &Gpu, want: Want) -> Result<Self> {
        let size = want.size;
        let color = |n: &str, s: [u32; 2]| gpu.image(&ImageDesc::d2(n, F16, s[0], s[1]).color());
        let small = want.light();
        let step = |n: &str, i: u32| {
            let s = size.map(|s| (s >> (i + 1)).max(1));
            gpu.image(&ImageDesc::d2(n, F16, s[0], s[1]).storage())
        };
        let r8 = ImageDesc::d2("flat mask", vk::Format::R8_UNORM, small[0], small[1]).color();
        let ldr = ImageDesc::d2("picture", picture(want.wide), want.out[0], want.out[1]);
        Ok(Self {
            want,
            size,
            scene: gpu.image(&ImageDesc::d2("flat scene", SCENE, size[0], size[1]).color())?,
            behind: None,
            light: [color("flat light", small)?, color("flat light", small)?, color("flat light", small)?],
            mask: gpu.image(&r8)?,
            halo: Halo::new(gpu, size)?,
            bloom: (0..GLOW).map(|i| step("flat bloom", i)).collect::<Result<_>>()?,
            bloom_up: (0..GLOW - 1).map(|i| step("flat bloom", i)).collect::<Result<_>>()?,
            ldr: gpu.image(&ldr.storage().color())?,
        })
    }
}
