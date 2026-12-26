use anyhow::{Context, Result, ensure};
use skald_core::{
    assets::Folder,
    files::{Workspace, personal::user_dir},
};
use skald_gpu::{Gpu, ShaderPaths};
use skald_render::Renderer;
pub use skald_server::finished;
use skald_server::program;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const SYNC: &str = "VK_KHRONOS_VALIDATION_VALIDATE_SYNC";

pub fn home() -> Result<PathBuf> {
    let is = |p: &Path| p.join("shaders/common.slang").is_file();
    if let Some(h) = std::env::var_os("SKALD_HOME").map(PathBuf::from) {
        ensure!(is(&h), "SKALD_HOME is {}, but the engine is not there: shaders/ is missing", h.display());
        return Ok(std::path::absolute(h)?);
    }
    let exe = program()?;
    let at = [exe.clone(), std::env::current_dir()?];
    let found = at.iter().find_map(|a| a.ancestors().find(|p| is(p)));
    found.map(Path::to_path_buf).with_context(|| {
        format!(
            "The files of the engine are missing: there is no shaders/ beside {}. Unpack the whole ZIP file of Skald \
             into a folder, leave its files together and start it from there, or set SKALD_HOME to its folder.",
            exe.display()
        )
    })
}
pub fn own_dir(root: &Workspace, game: &str) -> Option<PathBuf> {
    user_dir(&Folder::id(root, game))
}

pub fn notes_dir(root: &Workspace) -> PathBuf {
    finished().and_then(|m| own_dir(root, &m.game)).unwrap_or_else(|| root.join("cache"))
}

pub fn gpu(display: Option<raw_window_handle::RawDisplayHandle>, validate: bool, root: &Workspace) -> Result<Arc<Gpu>> {
    if validate {
        find_layer(root);
    }
    let mut libs = skald_render::Libraries::find(&root.home);
    let gpu = Gpu::new(display, validate, &mut libs.guests())?;
    libs.keep();
    crate::crash::card(&gpu, display.is_some());
    Ok(gpu)
}

pub fn find_layer(root: &Workspace) {
    let d = root.engine("tools/vksdk/Bin");
    if d.exists() {
        unsafe { std::env::set_var("VK_ADD_LAYER_PATH", d) };
    }
    if std::env::var_os(SYNC).is_none() {
        unsafe { std::env::set_var(SYNC, "1") };
    }
}

pub fn renderer(gpu: &Arc<Gpu>, root: &Workspace) -> Result<Renderer> {
    Renderer::new(gpu, shaders_on(gpu, root))
}
pub fn shaders_on(gpu: &Gpu, root: &Workspace) -> ShaderPaths {
    let p = shaders(root);
    if gpu.is_paper() { ShaderPaths { blank: true, driver: p.spirv.join("paper.bin"), ..p } } else { p }
}
pub fn shaders(root: &Workspace) -> ShaderPaths {
    let spirv = root.join("cache/shaders");
    let own = finished().and_then(|m| own_dir(root, &m.game));
    let driver = own.unwrap_or_else(|| spirv.clone()).join("pipelines.bin");
    let (src, ready) = (root.engine("shaders"), root.engine("spirv"));
    ShaderPaths { own: Default::default(), src, ready, spirv, driver, slangc: slangc(root), blank: false }
}
pub fn slangc(root: &Workspace) -> PathBuf {
    let exe = format!("slangc{}", std::env::consts::EXE_SUFFIX);
    let own = root.engine("tools/slang/bin").join(&exe);
    std::env::var_os("SKALD_SLANGC").map(PathBuf::from).unwrap_or(if own.exists() { own } else { exe.into() })
}
