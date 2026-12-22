//! Kurze Schreibweisen für die Schritte: Zeichen-Pipelines und die Nummernliste für Rechenschritte.
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Blend, Kind, PipeDesc, vk};

pub const F16: vk::Format = vk::Format::R16G16B16A16_SFLOAT;
pub const D32: vk::Format = vk::Format::D32_SFLOAT;
/// Einstiegspunkte mit ihrer Stufe
type Entries = Vec<(&'static str, vk::ShaderStageFlags)>;

/// Undurchsichtiges mit Tiefe
pub fn solid(name: &'static str, file: &'static str, entries: Entries, colors: Vec<vk::Format>) -> PipeDesc {
    graphics(name, file, entries, colors, Blend::Off, Some(D32))
}

/// Durchscheinendes ohne Tiefe, `entries`: Ecken und Pixel
pub fn overlay(name: &'static str, file: &'static str, entries: [&'static str; 2], color: vk::Format) -> PipeDesc {
    use vk::ShaderStageFlags as S;
    let entries = vec![(entries[0], S::VERTEX), (entries[1], S::FRAGMENT)];
    graphics(name, file, entries, vec![color], Blend::Premul, None)
}

fn graphics(
    name: &'static str,
    file: &'static str,
    entries: Entries,
    colors: Vec<vk::Format>,
    blend: Blend,
    depth: Option<vk::Format>,
) -> PipeDesc {
    PipeDesc {
        name,
        file,
        entries,
        kind: Kind::Graphics {
            colors,
            blend,
            depth,
            depth_write: true,
            depth_test: vk::CompareOp::GREATER_OR_EQUAL,
            cull: vk::CullModeFlags::NONE,
        },
    }
}

/// Rahmenadresse plus bis zu 26 Nummern: passt für fast alle Rechenschritte.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Ids {
    f: u64,
    v: [u32; 26],
}
pub fn ids(f: u64, v: &[u32]) -> Ids {
    let mut a = [0; 26];
    a[..v.len()].copy_from_slice(v);
    Ids { f, v: a }
}
