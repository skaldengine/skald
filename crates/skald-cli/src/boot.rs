//! Start: Projektordner finden, Grafikkarte öffnen, Renderer anlegen.
use anyhow::{Result, ensure};
use skald_core::files::{self, MANIFEST, Manifest, Packs};
use skald_gpu::{Gpu, ShaderPaths};
use skald_render::Renderer;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

static FINISHED: OnceLock<Manifest> = OnceLock::new();

/// Läuft hier ein fertiges Spiel aus `skald build`? Dann seine Beschreibung
pub fn finished() -> Option<&'static Manifest> {
    FINISHED.get()
}

/// Ordner mit `games/` und `shaders/`: aktueller Ordner oder einer darüber, sonst neben der Programmdatei.
/// Ist es ein fertiges Spiel, sind danach auch seine Pakete offen.
pub fn root() -> Result<PathBuf> {
    let exe = std::env::current_exe().ok();
    let own = exe.as_ref().and_then(|e| e.parent().map(Path::to_path_buf));
    if let (Some(e), Some(own)) = (&exe, &own)
        && let Some((p, m)) = Packs::single(e)?
    {
        files::mount(p)?;
        FINISHED.set(m).ok();
        return Ok(own.clone());
    }
    // Ein fertiges Spiel nimmt immer seinen eigenen Ordner, egal von wo es gestartet wird
    if let Some(p) = own.as_ref().filter(|p| p.join(MANIFEST).exists()) {
        return start(p);
    }
    let at = std::iter::once(std::env::current_dir()?).chain(own);
    for a in at {
        if let Some(p) = a.ancestors().find(|p| p.join("shaders/common.slang").exists() || p.join(MANIFEST).exists()) {
            return start(p);
        }
    }
    anyhow::bail!(
        "No Skald project found. Run this command inside the project folder, the one that contains games/ and shaders/."
    )
}
/// Um welches Spiel es geht, wenn es niemand sagt: das, in dessen Ordner man steht, sonst das einzige, das es gibt
pub fn game(root: &Path) -> String {
    let games = root.join("games");
    let is = |n: &str| games.join(n).join("game.toml").exists();
    let at = std::env::current_dir().ok();
    let here = at.as_ref().and_then(|d| d.strip_prefix(&games).ok()?.iter().next()?.to_str());
    if let Some(n) = here.filter(|n| is(n)) {
        return n.into();
    }
    let all = std::fs::read_dir(&games).into_iter().flatten().flatten();
    let mut all = all.filter_map(|d| d.file_name().into_string().ok()).filter(|n| is(n));
    match (all.next(), all.next()) {
        (Some(n), None) => n,
        _ => "winterwacht".into(),
    }
}
/// Ein fertiges Spiel öffnet hier seine Pakete
fn start(root: &Path) -> Result<PathBuf> {
    if let Some(m) = Manifest::read(root)? {
        ensure!(!m.building, "The game in {} is incomplete, its build was interrupted.", root.display());
        Packs::of(root, &m)?.map(files::mount).transpose()?;
        FINISHED.set(m).ok();
    }
    Ok(root.into())
}
/// Ordner des Benutzers für dieses Spiel: Spielstand und fertige Pipelines
pub fn user_dir(game: &str) -> Option<PathBuf> {
    let home = || std::env::home_dir().filter(|_| cfg!(unix)).map(|h| h.join(".local/share").into());
    let d = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_DATA_HOME")).or_else(home)?;
    Some(PathBuf::from(d).join(game))
}

/// Ordner für Absturzberichte und Ruckler: im Projekt `cache/`, bei einem fertigen Spiel der des Benutzers
pub fn notes_dir(root: &Path) -> PathBuf {
    finished().and_then(|m| user_dir(&m.game)).unwrap_or_else(|| root.join("cache"))
}

pub fn gpu(display: Option<raw_window_handle::RawDisplayHandle>, validate: bool, root: &Path) -> Result<Arc<Gpu>> {
    if validate {
        let d = root.join("tools/vksdk/Bin");
        if d.exists() {
            unsafe { std::env::set_var("VK_ADD_LAYER_PATH", d) };
        }
    }
    let mut libs = skald_render::Libraries::find(root);
    let gpu = Gpu::new(display, validate, &mut libs.guests())?;
    libs.keep();
    crate::crash::card(format!("{} ({})", gpu.limits.name, gpu.limits.driver));
    Ok(gpu)
}

pub fn renderer(gpu: &Arc<Gpu>, root: &Path) -> Result<Renderer> {
    let spirv = root.join("cache/shaders");
    // Ein fertiges Spiel schreibt nichts in seinen Ordner
    let own = finished().and_then(|m| user_dir(&m.game));
    let driver = own.unwrap_or_else(|| spirv.clone()).join("pipelines.bin");
    Renderer::new(gpu, ShaderPaths { src: root.join("shaders"), spirv, driver, slangc: slangc(root) })
}
/// Shader-Übersetzer: SKALD_SLANGC, sonst der aus scripts/setup, sonst irgendeiner im Suchpfad.
pub fn slangc(root: &Path) -> PathBuf {
    let exe = format!("slangc{}", std::env::consts::EXE_SUFFIX);
    let own = root.join("tools/slang/bin").join(&exe);
    std::env::var_os("SKALD_SLANGC").map(PathBuf::from).unwrap_or(if own.exists() { own } else { exe.into() })
}
