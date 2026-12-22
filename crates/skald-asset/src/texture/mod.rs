//! Texturen: PNG-Karten werden zu BC-komprimierten Mip-Ketten (`.skt`).
//! `name_base.png` (Farbe), `name_height.png`, `name_norm.png`, `name_orm.png` (Verdeckung, Rauheit, Metall)
//! ergeben einen Satz aus drei GPU-Texturen: Farbe+Höhe, Normale, ORM+Maske.
mod compress;
mod plane;
mod set;
mod sky;
use crate::packed;
use anyhow::{Result, ensure};
use compress::pack;
pub use plane::Plane;
use serde::{Deserialize, Serialize};
pub use set::cook_set;
pub use sky::cook_sky;
use std::{io::Read, path::Path};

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
    pub fn save(&self, path: &Path) -> Result<()> {
        packed::save(path, 1, self, &[&self.data])
    }
    pub fn load(path: &Path) -> Result<Self> {
        let (mut z, head) = packed::open(path)?;
        let mut t: Texture = serde_json::from_slice(&head)?;
        ensure!(t.version == TEX_VERSION, "outdated texture format");
        z.read_to_end(&mut t.data)?;
        Ok(t)
    }
}

/// Einzelbild ohne Materialbezug, z. B. Schmutz- oder Schriftkarten.
pub fn cook_single(path: &Path, f: Format) -> Result<Texture> {
    let p = Plane::load(path, f == Format::Bc7Srgb)?;
    let mean = p.mean();
    Ok(pack(&p.chain(), f, mean))
}

/// Volumen (z. B. Rauch oder Feuer), ohne Mips.
pub fn volume(size: [u32; 3], format: Format, data: Vec<u8>) -> Texture {
    Texture { version: TEX_VERSION, format, size, offsets: vec![0], mean: [0.0; 4], data }
}
