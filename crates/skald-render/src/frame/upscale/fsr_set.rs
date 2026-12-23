//! Die Zwischenbilder von FSR in Renderauflösung. Es gibt sie nur, solange FSR gewählt ist.
use super::super::pipes::F16;
use anyhow::Result;
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, vk};
use std::sync::Mutex;

pub struct FsrSet {
    /// Vorderste Tiefe der Nachbarschaft und deren Bewegung
    pub near: Image,
    pub motion: Image,
    pub far: Image,
    pub far_half: Image,
    /// Unterschied im Licht, drei Stufen ab halber Größe
    pub change: Image,
    pub change_max: Image,
    pub masks: Image,
    pub flicker: Image,
    /// Neue dünne Linien, in Ausgabegröße
    pub lines: Image,
    /// Vorderste Tiefe, zurückgerechnet auf das letzte Bild
    pub recon: Buffer,
    pub past: [Past; 2],
    /// Verlauf aus der vorigen Renderauflösung, der noch umziehen muss
    pub moving: Mutex<Option<[Past; 2]>>,
}
/// Was von Bild zu Bild bleibt: Helligkeit, Vertrauen, Helligkeit der letzten vier Bilder
pub struct Past {
    pub luma: Image,
    pub kept: Image,
    pub hist: Image,
}
impl Past {
    fn new(g: &Gpu, [w, h]: [u32; 2]) -> Result<Self> {
        let img = |n: &str, f| g.image(&ImageDesc::d2(n, f, w, h).storage());
        Ok(Self {
            luma: img("fsr luma", vk::Format::R16_SFLOAT)?,
            kept: img("fsr kept", vk::Format::R8_UNORM)?,
            hist: img("fsr history", F16)?,
        })
    }
    pub fn all(&self) -> [&Image; 3] {
        [&self.luma, &self.kept, &self.hist]
    }
    pub fn free(self, g: &Gpu) {
        [self.luma, self.kept, self.hist].into_iter().for_each(|i| g.destroy_image(i));
    }
}
impl FsrSet {
    pub fn new(g: &Gpu, res: [u32; 2], out: [u32; 2]) -> Result<Self> {
        use vk::Format as F;
        let img = |n: &str, f, [w, h]: [u32; 2]| g.image(&ImageDesc::d2(n, f, w, h).storage());
        let half = res.map(|v| v / 2);
        Ok(Self {
            near: img("fsr depth", F::R32_SFLOAT, res)?,
            motion: img("fsr motion", F::R16G16_SFLOAT, res)?,
            far: img("fsr far", F::R16_SFLOAT, res)?,
            far_half: img("fsr far", F::R16_SFLOAT, half)?,
            change: g.image(&ImageDesc::d2("fsr change", F::R16G16_SFLOAT, half[0], half[1]).mips(3).storage())?,
            change_max: img("fsr change", F::R8_UNORM, half)?,
            masks: img("fsr masks", F::R8G8B8A8_UNORM, res)?,
            flicker: img("fsr flicker", F::R16_SFLOAT, res)?,
            lines: img("fsr lines", F::R8_UNORM, out)?,
            recon: g.gpu_buffer("fsr depth", res[0] as u64 * res[1] as u64 * 4)?,
            past: [Past::new(g, res)?, Past::new(g, res)?],
            moving: Mutex::new(None),
        })
    }
    /// Der Verlauf der alten Auflösung zieht beim nächsten Bild mit um, der Rest wird frei
    pub fn inherit(&self, g: &Gpu, old: Self) {
        let past = old.leave(g);
        if let Some(older) = self.moving.lock().unwrap().replace(past) {
            older.into_iter().for_each(|p| p.free(g));
        }
    }
    pub fn free(self, g: &Gpu) {
        self.leave(g).into_iter().for_each(|p| p.free(g));
    }
    fn leave(self, g: &Gpu) -> [Past; 2] {
        let all = [self.near, self.motion, self.far, self.far_half, self.change, self.change_max, self.masks];
        all.into_iter().chain([self.flicker, self.lines]).for_each(|i| g.destroy_image(i));
        g.destroy_buffer(self.recon);
        self.moving.into_inner().unwrap().into_iter().flatten().for_each(|p| p.free(g));
        self.past
    }
}
