use super::Rare;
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

#[derive(Clone, Copy, Default)]
pub struct Soil {
    pub own: bool,
    pub stuck: bool,
}
impl Soil {
    pub fn of<T: Copy>(self, own: Option<[T; 2]>, land: [T; 2]) -> impl Iterator<Item = T> {
        let k = self.stuck as usize;
        own.filter(|_| self.own).into_iter().chain([land]).flat_map(move |p| [p[k], p[0]])
    }
}

pub(super) fn own(pl: &mut Pipelines) -> Option<[Pipe; 3]> {
    let large = later(pl, "own_resolve.slang", "resolve_own_large")?;
    Some([pl.compute("geometry.slang", "own_gather"), pl.compute("own_resolve.slang", "resolve_own"), large])
}
pub(super) fn stuck(pl: &mut Pipelines) -> Option<Pipe> {
    later(pl, "own_stuck.slang", "resolve_stuck")
}
pub(super) fn land_own(pl: &mut Pipelines) -> Option<[Pipe; 2]> {
    let [plain, stuck] = ["resolve_land_own", "resolve_land_own_stuck"].map(|e| later(pl, "own_land.slang", e));
    Some([plain?, stuck?])
}
pub(crate) fn coming(pl: &mut Pipelines, r: Rare, land: bool) {
    let large = own(pl).filter(|_| r.own_rich || r.decals || r.contact).map(|o| o[2]);
    let sticky = stuck(pl).filter(|_| r.decals);
    let ground = land_own(pl).filter(|_| land).into_iter().flat_map(|l| l.into_iter().take(1 + r.decals as usize));
    pl.soon(large.into_iter().chain(sticky).chain(ground));
}
fn later(pl: &mut Pipelines, file: &'static str, entry: &'static str) -> Option<Pipe> {
    pl.own().made.contains_key(file).then(|| pl.later(PipeDesc::compute(file, entry)))
}

#[test]
fn the_ground_takes_the_smallest_step_that_shows_everything() {
    let of = |own, stuck, has: bool| -> Vec<&str> {
        Soil { own, stuck }.of(has.then_some(["game", "game with decals"]), ["land", "land with decals"]).collect()
    };
    assert_eq!(of(false, false, true)[0], "land");
    assert_eq!(of(false, true, true)[0], "land with decals");
    assert_eq!(of(true, false, true)[0], "game");
    assert_eq!(of(true, true, true), ["game with decals", "game", "land with decals", "land"]);
    assert_eq!(of(true, true, false), ["land with decals", "land"]);
}
