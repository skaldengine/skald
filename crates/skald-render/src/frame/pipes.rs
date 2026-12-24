//! Kurze Schreibweisen für die Schritte: Zeichen-Pipelines und die Nummernliste für Rechenschritte.
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Blend, Kind, Pipe, PipeDesc, Pipelines, vk};

pub const F16: vk::Format = vk::Format::R16G16B16A16_SFLOAT;
/// Wo das Hochskalieren dem alten Bild wenig glauben soll
pub const MASK: vk::Format = vk::Format::R8G8_UNORM;
pub const D32: vk::Format = vk::Format::D32_SFLOAT;
/// Einstiegspunkte mit ihrer Stufe
type Entries = Vec<(&'static str, vk::ShaderStageFlags)>;

/// Undurchsichtiges mit Tiefe
pub fn solid(name: &'static str, file: &'static str, entries: Entries, colors: Vec<vk::Format>) -> PipeDesc {
    graphics(name, file, entries, colors, Blend::Off, Some(D32))
}

/// Von Mesh-Shadern gezeichnet. `sum`: ohne Tiefe, alles zählt zusammen
pub fn meshed(
    name: &'static str,
    file: &'static str,
    [mesh, pixel]: [&'static str; 2],
    color: vk::Format,
    sum: bool,
) -> PipeDesc {
    use vk::ShaderStageFlags as S;
    let entries = vec![(mesh, S::MESH_EXT), (pixel, S::FRAGMENT)];
    let (blend, depth) = if sum { (Blend::Add, None) } else { (Blend::Off, Some(D32)) };
    graphics(name, file, entries, vec![color], blend, depth)
}

/// Durchscheinendes ohne Tiefe, `entries`: Ecken und Pixel
pub fn overlay(name: &'static str, file: &'static str, entries: [&'static str; 2], color: vk::Format) -> PipeDesc {
    use vk::ShaderStageFlags as S;
    let entries = vec![(entries[0], S::VERTEX), (entries[1], S::FRAGMENT)];
    graphics(name, file, entries, vec![color], Blend::Premul, None)
}

/// Durchscheinendes über dem Bild in Renderauflösung. Schreibt auch die Maske, siehe shaders/mask.slang
pub fn veil(name: &'static str, file: &'static str, entries: [&'static str; 2]) -> PipeDesc {
    let mut d = overlay(name, file, entries, F16);
    if let Kind::Graphics { colors, .. } = &mut d.kind {
        colors.push(MASK);
    }
    d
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

/// Rahmenadresse plus bis zu 28 Nummern: passt für fast alle Rechenschritte.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Ids {
    f: u64,
    v: [u32; 28],
}
pub fn ids(f: u64, v: &[u32]) -> Ids {
    let mut a = [0; 28];
    a[..v.len()].copy_from_slice(v);
    Ids { f, v: a }
}

/// Dinge mit einem Shader des Spiels: ihre Bildpunkte suchen, dann ausrechnen. Die große Fassung kann auch Lack, `fabric`,
/// weitere Lagen, Aufkleber und den Übergang zum Boden
pub(super) fn own(pl: &mut Pipelines) -> Option<[Pipe; 3]> {
    let large = later(pl, "own_resolve.slang", "resolve_own_large")?;
    Some([pl.compute("geometry.slang", "own_gather"), pl.compute("own_resolve.slang", "resolve_own"), large])
}
/// Alles, was keinen Shader des Spiels hat, während ein Aufkleber mit so einem daran klebt
pub(super) fn stuck(pl: &mut Pipelines) -> Option<Pipe> {
    later(pl, "own_stuck.slang", "resolve_stuck")
}
pub(super) fn land_own(pl: &mut Pipelines) -> Option<Pipe> {
    later(pl, "own_land.slang", "resolve_land_own")
}
fn later(pl: &mut Pipelines, file: &'static str, entry: &'static str) -> Option<Pipe> {
    pl.own().made.contains_key(file).then(|| pl.later(PipeDesc::compute(file, entry)))
}
