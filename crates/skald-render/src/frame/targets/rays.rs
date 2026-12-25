use super::exact;
use crate::frame::pipes::F16;
use anyhow::Result;
use skald_gpu::{Buffer, Gpu, Image, ImageDesc, vk};

pub struct RayImages {
    pub albedo: Image,
    pub normal: [Image; 2],
    pub material: Image,
    pub emissive: Image,
    pub noisy: [Image; 3],
    /// Ping-Pong: diffus, Spiegelung, Sonne
    pub work: [[Image; 3]; 2],
    pub hist: [[Image; 3]; 2],
    pub len: [Image; 2],
    /// Vorrat an Lampen je Pixel: erste Wahl, endgültige Wahl für das nächste Bild
    pub pool: [Buffer; 2],
}
#[derive(Clone, Copy, Default)]
pub struct Read {
    pub albedo: u32,
    pub normal: u32,
    pub material: u32,
    pub emissive: u32,
    pub around: u32,
    pub mirror: u32,
    pub sun: u32,
}

impl RayImages {
    pub fn new(g: &Gpu, [w, h]: [u32; 2], noisy: Vec<Image>, first: Vec<Image>) -> Result<Self> {
        let sto = |n: &str, f| g.image(&ImageDesc::d2(n, f, w, h).storage());
        let bytes = vk::Format::R8G8B8A8_UNORM;
        let normal = || sto("normal", vk::Format::R16G16B16A16_UNORM);
        let trio =
            |n: &str| -> Result<[Image; 3]> { Ok([sto(n, F16)?, sto(n, F16)?, sto(n, vk::Format::R16G16_SFLOAT)?]) };
        let pool = || g.gpu_buffer("lamp pool", w as u64 * h as u64 * 16);
        Ok(Self {
            albedo: sto("albedo", vk::Format::R8G8B8A8_SRGB)?,
            normal: [normal()?, normal()?],
            material: sto("material", bytes)?,
            emissive: sto("emissive", vk::Format::B10G11R11_UFLOAT_PACK32)?,
            noisy: exact(noisy),
            work: [exact(first), trio("work b")?],
            hist: [trio("hist a")?, trio("hist b")?],
            len: [sto("len", bytes)?, sto("len", bytes)?],
            pool: [pool()?, pool()?],
        })
    }
    pub fn read(&self, cur: usize) -> Read {
        let [around, mirror, sun] = self.work[1].each_ref().map(|i| i.tex);
        Read {
            albedo: self.albedo.tex,
            normal: self.normal[cur].tex,
            material: self.material.tex,
            emissive: self.emissive.tex,
            around,
            mirror,
            sun,
        }
    }
    pub fn surface<'a>(&'a self, motion: &'a Image, cur: usize) -> [&'a Image; 5] {
        [&self.albedo, &self.normal[cur], &self.material, motion, &self.emissive]
    }
    pub fn free(self, g: &Gpu) {
        self.pool.into_iter().for_each(|b| g.destroy_buffer(b));
        let mut all = vec![self.albedo, self.material, self.emissive];
        all.extend(self.normal);
        all.extend(self.noisy);
        all.extend(self.work.into_iter().flatten());
        all.extend(self.hist.into_iter().flatten());
        all.extend(self.len);
        all.into_iter().for_each(|i| g.destroy_image(i));
    }
}
