use super::make::Part;
use crate::{pipeline::order::lines, vk};
use std::{
    collections::{BTreeMap, HashMap},
    ffi::{CStr, CString},
    fs,
    path::Path,
};

const FOR_2D: [&str; 4] = ["editor_", "flat_", "ui_", "post_"];
const FOR_3D: [&str; 2] = ["raster_", "fsr_"];

pub struct Found {
    pub name: String,
    pub parts: Vec<Part>,
    pub colors: Vec<vk::Format>,
}

pub fn part(name: &str, folder: &Path) -> Option<Part> {
    files(folder).remove(name).and_then(|f| read(&f))
}
fn files(folder: &Path) -> BTreeMap<String, std::path::PathBuf> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    let name = |p: &Path| Some(p.file_name()?.to_str()?.strip_suffix(".spv")?.rsplit_once('_')?.0.to_string());
    all.filter_map(|p| Some((name(&p)?, p))).collect()
}
fn read(file: &Path) -> Option<Part> {
    let bytes = fs::read(file).ok()?;
    let code = ash::util::read_spv(&mut std::io::Cursor::new(bytes)).ok()?;
    let w = lines(&code)?.into_iter().find(|w| w[0] & 0xffff == 15)?;
    let stage = match w.get(1)? {
        0 => vk::ShaderStageFlags::VERTEX,
        4 => vk::ShaderStageFlags::FRAGMENT,
        5 => vk::ShaderStageFlags::COMPUTE,
        _ => return None,
    };
    let name: Vec<u8> = w.get(3..)?.iter().flat_map(|w| w.to_le_bytes()).collect();
    let entry: CString = CStr::from_bytes_until_nul(&name).ok()?.into();
    Some(Part { stage, code, entry })
}
fn partner(name: &str, all: &BTreeMap<String, Part>) -> Option<String> {
    let mut rest = name.strip_suffix("_fs")?;
    loop {
        let vs = format!("{rest}_vs");
        if all.contains_key(&vs) {
            return Some(vs);
        }
        rest = rest.rsplit_once('_')?.0;
    }
}
pub fn all(folder: &Path) -> Vec<Found> {
    let mine = |n: &str| FOR_2D.iter().chain(&FOR_3D).any(|p| n.starts_with(p));
    let parts: BTreeMap<String, Part> =
        files(folder).into_iter().filter(|(n, _)| mine(n)).filter_map(|(n, f)| Some((n, read(&f)?))).collect();
    let again = |p: &Part| Part { stage: p.stage, code: p.code.clone(), entry: p.entry.clone() };
    let mut out = vec![];
    for (name, p) in &parts {
        let list = match p.stage {
            vk::ShaderStageFlags::COMPUTE => vec![again(p)],
            vk::ShaderStageFlags::FRAGMENT => match partner(name, &parts) {
                Some(vs) => vec![again(&parts[&vs]), again(p)],
                None => continue,
            },
            _ => continue,
        };
        out.push(Found { name: name.clone(), colors: colors(&p.code).unwrap_or_default(), parts: list });
    }
    out.sort_by_key(|f| FOR_3D.iter().any(|p| f.name.starts_with(p)));
    out
}
fn colors(code: &[u32]) -> Option<Vec<vk::Format>> {
    let all = lines(code)?;
    let mut places = HashMap::new();
    let mut kinds = HashMap::new();
    let mut out = BTreeMap::new();
    for w in &all {
        match (w[0] & 0xffff, &w[1..]) {
            (71, [id, 30, at]) => places.extend([(*id, *at)]),
            (22, [id, ..]) => kinds.extend([(*id, vk::Format::R16G16B16A16_SFLOAT)]),
            (21, [id, _, 0]) => kinds.extend([(*id, vk::Format::R32G32B32A32_UINT)]),
            (21, [id, _, _]) => kinds.extend([(*id, vk::Format::R32G32B32A32_SINT)]),
            (23, [id, of, _]) | (32, [id, 3, of]) => {
                if let Some(k) = kinds.get(of).copied() {
                    kinds.insert(*id, k);
                }
            }
            (59, [kind, id, 3, ..]) => {
                if let (Some(at), Some(k)) = (places.get(id), kinds.get(kind)) {
                    out.insert(*at, *k);
                }
            }
            _ => {}
        }
    }
    let most = out.keys().last().map_or(0, |l| l + 1);
    Some((0..most).map(|i| out.get(&i).copied().unwrap_or(vk::Format::UNDEFINED)).collect())
}

#[test]
fn a_color_shader_finds_the_corners_it_belongs_to() {
    let one = || Part { stage: vk::ShaderStageFlags::VERTEX, code: vec![], entry: CString::default() };
    let all: BTreeMap<_, _> = ["ui_vs", "flat_paint_vs", "flat_paint_back_vs"].map(|n| (n.to_string(), one())).into();
    let of = |n: &str| partner(n, &all);
    assert_eq!(of("flat_paint_emit_fs").as_deref(), Some("flat_paint_vs"));
    assert_eq!(of("flat_paint_back_fs").as_deref(), Some("flat_paint_back_vs"));
    assert_eq!((of("ui_fs").as_deref(), of("flat_light_cast"), of("post_fs")), (Some("ui_vs"), None, None));
}
#[test]
fn the_bare_color_shader_writes_one_color() {
    assert_eq!(
        colors(&super::bare::shader(vk::ShaderStageFlags::FRAGMENT)),
        Some(vec![vk::Format::R16G16B16A16_SFLOAT])
    );
}
