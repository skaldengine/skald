//! Start: Projektordner finden, Grafikkarte öffnen, Renderer anlegen.
use anyhow::Result;
use skald_gpu::Gpu;
use skald_render::Renderer;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// Ordner mit `games/` und `shaders/`: aktueller Ordner oder einer darüber, sonst neben der Programmdatei.
pub fn root() -> Result<PathBuf> {
    let own = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    // Ein fertiges Spiel nimmt immer seinen eigenen Ordner, egal von wo es gestartet wird
    if let Some(p) = own.as_ref().filter(|p| p.join("skald.pack").exists()) {
        return Ok(p.clone());
    }
    let at = std::iter::once(std::env::current_dir()?).chain(own);
    for a in at {
        if let Some(p) =
            a.ancestors().find(|p| p.join("shaders/common.slang").exists() || p.join("skald.pack").exists())
        {
            return Ok(p.to_path_buf());
        }
    }
    anyhow::bail!(
        "No Skald project found. Run this command inside the project folder, the one that contains games/ and shaders/."
    )
}

pub fn gpu(display: Option<raw_window_handle::RawDisplayHandle>, validate: bool, root: &Path) -> Result<Arc<Gpu>> {
    if validate {
        let d = root.join("tools/vksdk/Bin");
        if d.exists() {
            unsafe { std::env::set_var("VK_ADD_LAYER_PATH", d) };
        }
    }
    Gpu::new(display, validate)
}

pub fn renderer(gpu: &Arc<Gpu>, root: &Path) -> Result<Renderer> {
    Renderer::new(gpu, &root.join("shaders"), &root.join("cache/shaders"), &slangc(root))
}
/// Shader-Übersetzer: SKALD_SLANGC, sonst der aus scripts/setup, sonst irgendeiner im Suchpfad.
pub fn slangc(root: &Path) -> PathBuf {
    let exe = format!("slangc{}", std::env::consts::EXE_SUFFIX);
    let own = root.join("tools/slang/bin").join(&exe);
    std::env::var_os("SKALD_SLANGC").map(PathBuf::from).unwrap_or(if own.exists() { own } else { exe.into() })
}
