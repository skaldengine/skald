use crate::boot;
use anyhow::Result;
use skald_core::files::Workspace;
use skald_editor::paint::Painter;
use skald_gpu::ShaderPaths;
use skald_render::Renderer;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub fn shaders(root: &Workspace, out: &Path) -> Result<usize> {
    let all = every(boot::shaders(root), out)?;
    Ok(all.len())
}
fn every(paths: ShaderPaths, out: &Path) -> Result<BTreeSet<PathBuf>> {
    let (ready, spirv, driver) = (out.to_path_buf(), out.to_path_buf(), out.join("paper.bin"));
    let gpu = skald_render::paper(false)?;
    let paths = ShaderPaths { ready, spirv, driver, blank: true, ..paths };
    let game = Renderer::new(&gpu, paths.clone())?.every_shader()?;
    let editor = Painter::new(&gpu, paths)?.pipelines.files()?;
    Ok(game.into_iter().chain(editor).collect())
}

#[test]
fn the_package_gets_every_shader_and_nothing_else_is_written() {
    let out = std::env::temp_dir().join(format!("skald_shaders_{}", std::process::id()));
    let root = Workspace::flat(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let paths = ShaderPaths { slangc: "no_compiler".into(), ..boot::shaders(&root) };
    ShaderPaths { ready: out.clone(), spirv: out.clone(), ..paths.clone() }.stand_ins().unwrap();
    let before = std::fs::read_dir(&out).unwrap().count();
    let all = every(paths, &out).unwrap();
    assert!(all.iter().all(|f| f.starts_with(&out) && f.is_file()));
    let name = |f: &PathBuf| f.file_name().unwrap().to_string_lossy().into_owned();
    let names: Vec<_> = all.iter().map(name).collect();
    for want in ["glass_shade_glass_", "geometry_own_gather_", "editor_pass_pick_", "editor_ui_fs_", "flat_paint_vs_"] {
        assert!(names.iter().any(|n| n.starts_with(want)), "{want} is missing in {names:?}");
    }
    assert!(!names.iter().any(|n| n.starts_with("glass_shade_shade_glass_")), "a part of a shader is not loaded");
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), before);
    std::fs::remove_dir_all(&out).ok();
}
