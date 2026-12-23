//! Zwischenbilder einer 2D-Szene. Im Pixelstil sind sie winzig: 322 × 182 Punkte für ein ganzes Bild.
use crate::{FlatView, frame::pipes::F16};
use anyhow::Result;
use skald_gpu::{Gpu, Image, ImageDesc, vk};

/// Halb so groß wie [`F16`]: Das fertige Bild braucht keine Deckkraft, und seine Stufen sind feiner als die von sRGB
pub const SCENE: vk::Format = vk::Format::B10G11R11_UFLOAT_PACK32;

/// Fertiges Bild, `wide`: für einen HDR-Bildschirm
pub fn picture(wide: bool) -> vk::Format {
    if wide { F16 } else { vk::Format::R8G8B8A8_UNORM }
}
/// Wovon die Größe der Bilder abhängt
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Want {
    pub out: [u32; 2],
    size: [u32; 2],
    /// Das Licht reicht in halber Auflösung
    half: bool,
    /// Mit Platz für einen HDR-Bildschirm
    pub wide: bool,
}
impl Want {
    pub fn new(w: &FlatView, out: [u32; 2], wide: bool) -> Self {
        // Im Pixelstil ein Punkt Rand auf jeder Seite, dorthin gleitet das Bild zwischen zwei Punkten der Kamera
        let edge = if w.fit.pixel { 2.0 } else { 0.0 };
        let size = w.fit.size.map(|s| (((s * w.fit.texels).round() + edge) as u32).clamp(8, 8192));
        Self { out, size, half: !w.fit.pixel, wide }
    }
}
pub struct Targets {
    pub want: Want,
    pub size: [u32; 2],
    pub scene: Image,
    /// Was hinter Wasser und eigenen Shadern liegt, erst wenn es jemand braucht
    pub behind: Option<Image>,
    /// Licht von vorn, von links nach rechts, von unten nach oben
    pub light: [Image; 3],
    /// Wo etwas Festes ist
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
/// Für das Licht von Leuchtendem, höchstens [`HIGH`] Reihen
pub struct Halo {
    /// So, wie die Bilder es zeichnen
    pub raw: Image,
    /// Dazu im vierten Wert, was fest ist, und kleinere Stufen
    pub emit: Image,
    /// Zwei im Wechsel: diese Stufe und die nächste
    pub steps: [Image; 2],
    pub out: [Image; 3],
    pub levels: u32,
}
const HIGH: u32 = 270;
impl Halo {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Result<Self> {
        let k = size[1].div_ceil(HIGH).max(1);
        let s = size.map(|s| s.div_ceil(k));
        // Jede Stufe hat viermal so viele Richtungen an einem Viertel der Stellen
        let levels = 6;
        let wide = s.map(|v| (0..levels).map(|n| v.div_ceil(1 << n) * (2 << n)).max().unwrap());
        let mips = levels.min(s[0].min(s[1]).ilog2() + 1);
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
/// Stufen beim Überstrahlen
const GLOW: u32 = 5;

impl Targets {
    pub fn new(gpu: &Gpu, want: Want) -> Result<Self> {
        let size = want.size;
        let color = |n: &str, s: [u32; 2]| gpu.image(&ImageDesc::d2(n, F16, s[0], s[1]).color());
        let small = if want.half { size.map(|s| s.div_ceil(2)) } else { size };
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
