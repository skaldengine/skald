//! Fester Zufall für die Shader.
use anyhow::Result;
use skald_gpu::{Gpu, Image, ImageDesc, vk};

/// Zufallswürfel für `vnoise` in noise.slang, das ihn als Bild 0 erwartet
pub fn cube(gpu: &Gpu) -> Result<Image> {
    let noise = gpu.image(&ImageDesc::d3("noise", vk::Format::R16_UNORM, 64, 64, 64))?;
    let mut x = 0x2545_f491u32;
    let cells: Vec<u8> = (0..64 * 64 * 64)
        .flat_map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            ((x >> 8) as u16).to_le_bytes()
        })
        .collect();
    gpu.fill_image(&noise, &cells, &[0])?;
    gpu.fixed_image(&noise, 0);
    Ok(noise)
}
