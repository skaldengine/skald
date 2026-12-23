//! Bilder in die Blockformate der Grafikkarte umrechnen und mit ihren Mip-Stufen zu einer Textur packen.
use super::{Format, Plane, TEX_VERSION, Texture};
use crate::color::srgb;
use half::f16;
use rayon::prelude::*;

/// Streifenweise parallel komprimieren.
fn compress(p: &Plane, f: Format) -> Vec<u8> {
    let (w, h) = (p.w, p.h);
    let bytes: Vec<u8> =
        p.px.par_iter()
            .flat_map_iter(|c| {
                let c = if f == Format::Bc7Srgb { [srgb(c[0]), srgb(c[1]), srgb(c[2]), c[3]] } else { *c };
                c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
            })
            .collect();
    let rows = 64.min(h);
    bytes
        .par_chunks(w * 4 * rows)
        .flat_map_iter(|s| {
            let sh = (s.len() / (w * 4)) as u32;
            match f {
                Format::Bc7 | Format::Bc7Srgb => {
                    let surf = intel_tex_2::RgbaSurface { data: s, width: w as u32, height: sh, stride: w as u32 * 4 };
                    intel_tex_2::bc7::compress_blocks(&intel_tex_2::bc7::alpha_basic_settings(), &surf)
                }
                Format::Bc5 => {
                    let rg: Vec<u8> = s.chunks_exact(4).flat_map(|c| [c[0], c[1]]).collect();
                    intel_tex_2::bc5::compress_blocks(&intel_tex_2::RgSurface {
                        data: &rg,
                        width: w as u32,
                        height: sh,
                        stride: w as u32 * 2,
                    })
                }
                Format::Bc4 => {
                    let r: Vec<u8> = s.chunks_exact(4).map(|c| c[0]).collect();
                    intel_tex_2::bc4::compress_blocks(&intel_tex_2::RSurface {
                        data: &r,
                        width: w as u32,
                        height: sh,
                        stride: w as u32,
                    })
                }
                Format::R8 => s.chunks_exact(4).map(|c| c[0]).collect(),
                Format::Rg8 => s.chunks_exact(4).flat_map(|c| [c[0], c[1]]).collect(),
                Format::Rgba16f | Format::Bc6h => unreachable!(),
            }
        })
        .collect()
}

fn compress_hdr(p: &Plane) -> Vec<u8> {
    let half: Vec<u8> =
        p.px.par_iter()
            .flat_map_iter(|c| {
                [c[0], c[1], c[2], 1.0].into_iter().flat_map(|v| f16::from_f32(v.clamp(0.0, 65000.0)).to_le_bytes())
            })
            .collect();
    half.par_chunks(p.w * 8 * 64.min(p.h))
        .flat_map_iter(|s| {
            intel_tex_2::bc6h::compress_blocks(
                &intel_tex_2::bc6h::basic_settings(),
                &intel_tex_2::RgbaSurface {
                    data: s,
                    width: p.w as u32,
                    height: (s.len() / (p.w * 8)) as u32,
                    stride: p.w as u32 * 8,
                },
            )
        })
        .collect()
}

/// `mips`: das Bild und seine kleineren Stufen. Jede geht, sobald sie gepackt ist
pub(super) fn pack(mips: Vec<Plane>, f: Format, mean: [f32; 4]) -> Texture {
    let size = [mips[0].w as u32, mips[0].h as u32, 1];
    let mut data = vec![];
    let mut offsets = vec![];
    for m in mips {
        offsets.push(data.len() as u64);
        if f == Format::Rgba16f {
            for p in &m.px {
                for c in p {
                    data.extend(f16::from_f32(*c).to_le_bytes());
                }
            }
        } else if f == Format::Bc6h {
            data.extend(compress_hdr(&m));
        } else {
            data.extend(compress(&m, f));
        }
        while data.len() % 16 != 0 {
            data.push(0);
        }
    }
    Texture { version: TEX_VERSION, format: f, size, offsets, mean, data }
}
