use bytemuck::{Pod, Zeroable};
use skald_gpu::{Blend, Kind, Pipe, PipeDesc, Pipelines, vk};

pub const F16: vk::Format = vk::Format::R16G16B16A16_SFLOAT;
pub const MASK: vk::Format = vk::Format::R8G8_UNORM;
pub const D32: vk::Format = vk::Format::D32_SFLOAT;
type Entries = Vec<(&'static str, vk::ShaderStageFlags)>;

pub fn solid(name: &'static str, file: &'static str, entries: Entries, colors: Vec<vk::Format>) -> PipeDesc {
    graphics(name, file, entries, colors, Blend::Off, Some(D32))
}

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

pub fn overlay(name: &'static str, file: &'static str, entries: [&'static str; 2], color: vk::Format) -> PipeDesc {
    use vk::ShaderStageFlags as S;
    let entries = vec![(entries[0], S::VERTEX), (entries[1], S::FRAGMENT)];
    graphics(name, file, entries, vec![color], Blend::Premul, None)
}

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

pub(super) fn own(pl: &mut Pipelines) -> Option<[Pipe; 3]> {
    let large = later(pl, "own_resolve.slang", "resolve_own_large")?;
    Some([pl.compute("geometry.slang", "own_gather"), pl.compute("own_resolve.slang", "resolve_own"), large])
}
pub(super) fn stuck(pl: &mut Pipelines) -> Option<Pipe> {
    later(pl, "own_stuck.slang", "resolve_stuck")
}
pub(super) fn land_own(pl: &mut Pipelines) -> Option<Pipe> {
    later(pl, "own_land.slang", "resolve_land_own")
}
fn later(pl: &mut Pipelines, file: &'static str, entry: &'static str) -> Option<Pipe> {
    pl.own().made.contains_key(file).then(|| pl.later(PipeDesc::compute(file, entry)))
}
