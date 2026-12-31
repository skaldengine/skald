#[cfg(feature = "cook")]
mod compress;
#[cfg(not(feature = "cook"))]
#[path = "unprepared.rs"]
mod compress;
mod cube;
mod file;
mod lamp;
mod plane;
mod set;
mod sky;
use anyhow::Result;
use compress::pack;
pub use compress::thin_volume;
pub use cube::parse_cube;
pub use lamp::{LAMP_VERSION, cook_lamp, lamp_fits};
pub use plane::Plane;
use serde::{Deserialize, Serialize};
pub(crate) use set::pack_set;
pub use set::{cook_set, cook_set_to, set_flaws, set_size};
pub use sky::{cook_sky, sky_fits};
use std::path::Path;

pub const TEX_VERSION: u32 = 3;
pub const SKY_VERSION: u32 = 1;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum Format {
    Bc7Srgb,
    Bc7,
    Bc5,
    Bc4,
    Rgba16f,
    R8,
    Rg8,
    Bc6h,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Texture {
    pub version: u32,
    pub format: Format,
    pub size: [u32; 3],
    pub offsets: Vec<u64>,
    pub mean: [f32; 4],
    #[serde(skip)]
    pub data: Vec<u8>,
}

impl Texture {
    pub fn halved(mut self) -> Self {
        let Some(cut) = self.offsets.get(1).copied() else { return self };
        self.data.drain(..cut as usize);
        self.offsets.remove(0);
        self.offsets.iter_mut().for_each(|o| *o -= cut);
        let [w, h, d] = self.size;
        self.size = [(w / 2).max(1), (h / 2).max(1), d];
        self
    }
}

pub fn cook_single(path: &Path, f: Format) -> Result<Texture> {
    let p = Plane::load(path, f == Format::Bc7Srgb)?;
    let mean = p.mean();
    pack(p.chain(), f, mean)
}

pub fn picture(file: &[u8]) -> Result<([u32; 2], Vec<u8>)> {
    let i = image::load_from_memory(file)?.into_rgba8();
    Ok(([i.width(), i.height()], i.into_raw()))
}

pub fn png([w, h]: [u32; 2], rgba: &[u8]) -> Result<Vec<u8>> {
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = std::io::Cursor::new(vec![]);
    image::write_buffer_with_format(&mut out, &rgb, w, h, image::ExtendedColorType::Rgb8, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

pub fn volume(size: [u32; 3], format: Format, data: Vec<u8>) -> Texture {
    Texture { version: TEX_VERSION, format, size, offsets: vec![0], mean: [0.0; 4], data }
}
