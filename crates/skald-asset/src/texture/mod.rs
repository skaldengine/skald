//! Texturen: PNG-Karten werden zu BC-komprimierten Mip-Ketten (`.skt`).
//! `name_base.png` (Farbe), `name_height.png`, `name_norm.png`, `name_orm.png` (Verdeckung, Rauheit, Metall)
//! ergeben einen Satz aus drei GPU-Texturen: Farbe+Höhe, Normale, ORM+Maske.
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
pub use lamp::{LAMP_VERSION, cook_lamp};
pub use plane::Plane;
use serde::{Deserialize, Serialize};
pub(crate) use set::pack_set;
pub use set::{cook_set, cook_set_to, set_size};
pub use sky::cook_sky;
use std::path::Path;

pub const TEX_VERSION: u32 = 3;
pub const SKY_VERSION: u32 = 1;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum Format {
    /// RGBA, Farbe sRGB-kodiert
    Bc7Srgb,
    Bc7,
    /// Zwei Kanäle (Normale)
    Bc5,
    Bc4,
    Rgba16f,
    R8,
    /// Zwei Bytes, z. B. Flamme und Rauch
    Rg8,
    /// HDR-Farbe ohne Alpha, für Himmel
    Bc6h,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Texture {
    pub version: u32,
    pub format: Format,
    pub size: [u32; 3],
    pub offsets: Vec<u64>,
    /// Mittlere lineare Farbe bzw. ORM. Das Raytracing nutzt sie als billigen Ersatz.
    pub mean: [f32; 4],
    #[serde(skip)]
    pub data: Vec<u8>,
}

impl Texture {
    /// Ohne die feinste Stufe, also halb so breit und ein Viertel so groß. Gibt es nur eine, bleibt sie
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

/// Einzelbild ohne Materialbezug, z. B. Schmutz- oder Schriftkarten.
pub fn cook_single(path: &Path, f: Format) -> Result<Texture> {
    let p = Plane::load(path, f == Format::Bc7Srgb)?;
    let mean = p.mean();
    pack(p.chain(), f, mean)
}

/// Bild für die Oberfläche: Größe und RGBA, ein Byte je Kanal, aus einer PNG- oder JPEG-Datei
pub fn picture(file: &[u8]) -> Result<([u32; 2], Vec<u8>)> {
    let i = image::load_from_memory(file)?.into_rgba8();
    Ok(([i.width(), i.height()], i.into_raw()))
}

/// RGBA als PNG-Datei, Deckkraft bleibt weg
pub fn png([w, h]: [u32; 2], rgba: &[u8]) -> Result<Vec<u8>> {
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = std::io::Cursor::new(vec![]);
    image::write_buffer_with_format(&mut out, &rgb, w, h, image::ExtendedColorType::Rgb8, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

/// Volumen (z. B. Rauch oder Feuer), ohne Mips.
pub fn volume(size: [u32; 3], format: Format, data: Vec<u8>) -> Texture {
    Texture { version: TEX_VERSION, format, size, offsets: vec![0], mean: [0.0; 4], data }
}
