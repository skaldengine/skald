//! Start: die Dateien der Engine finden, Grafikkarte öffnen, Renderer anlegen.
use anyhow::{Context, Result, ensure};
use skald_core::files::{self, Manifest, Packs, Workspace};
use skald_gpu::{Gpu, ShaderPaths};
use skald_render::Renderer;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

/// Schalter der Prüfschicht
const SYNC: &str = "VK_KHRONOS_VALIDATION_VALIDATE_SYNC";

static FINISHED: OnceLock<Manifest> = OnceLock::new();

/// Läuft hier ein fertiges Spiel aus `skald build`? Dann seine Beschreibung
pub fn finished() -> Option<&'static Manifest> {
    FINISHED.get()
}

/// Das laufende Programm. macOS nennt den Weg, über den es gestartet wurde, etwa eine Verknüpfung im Suchpfad
fn program() -> Result<PathBuf> {
    let p = std::env::current_exe()?;
    // Unter Windows käme `\\?\` davor
    Ok(if cfg!(unix) { p.canonicalize()? } else { p })
}
/// Ein fertiges Spiel nimmt immer den Ordner seines Programms, egal von wo es gestartet wird. Danach sind seine Pakete
/// offen.
#[cfg_attr(feature = "dev", allow(dead_code))]
pub fn open_finished() -> Result<Workspace> {
    let exe = program()?;
    let dir = exe.parent().context("the program has no folder")?;
    if let Some((p, m)) = Packs::single(&exe)? {
        files::mount(p)?;
        FINISHED.set(m).ok();
        return Ok(Workspace::flat(dir));
    }
    let m = Manifest::read(dir)?.context(
        "This program plays finished games of Skald, but there is none beside it. To make a game, start skald.",
    )?;
    ensure!(
        !m.building,
        "The game in {} is incomplete, its build was interrupted. Run 'skald build' again.",
        dir.display()
    );
    match Packs::of(dir, &m)? {
        Some(p) => files::mount(p)?,
        None => files::loose(),
    }
    FINISHED.set(m).ok();
    Ok(Workspace::flat(dir))
}
/// Ordner mit den Dateien der Engine: `SKALD_HOME`, sonst neben dem Programm oder darüber. Beim Entwickeln der Engine ist
/// das ihr Repository. Wer ihr Programm woanders hin übersetzt, steht selbst darin.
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
            "The files of the engine are missing: there is no shaders/ beside {}. Unpack Skald again and leave its \
             files together, or set SKALD_HOME to its folder.",
            exe.display()
        )
    })
}
/// Ordner des Benutzers für dieses Spiel: Spielstand und fertige Pipelines
pub fn user_dir(game: &str) -> Option<PathBuf> {
    let usual = if cfg!(target_os = "macos") { "Library/Application Support" } else { ".local/share" };
    let home = || std::env::home_dir().filter(|_| cfg!(unix)).map(|h| h.join(usual).into());
    let d = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_DATA_HOME")).or_else(home)?;
    Some(PathBuf::from(d).join(game))
}

/// Ordner für Absturzberichte und Ruckler: beim Entwickeln `cache/`, bei einem fertigen Spiel der des Benutzers
pub fn notes_dir(root: &Path) -> PathBuf {
    finished().and_then(|m| user_dir(&m.game)).unwrap_or_else(|| root.join("cache"))
}

pub fn gpu(display: Option<raw_window_handle::RawDisplayHandle>, validate: bool, root: &Workspace) -> Result<Arc<Gpu>> {
    if validate {
        let d = root.engine("tools/vksdk/Bin");
        if d.exists() {
            unsafe { std::env::set_var("VK_ADD_LAYER_PATH", d) };
        }
        // Auch Barrieren, die fehlen: Auf der eigenen Karte sieht man davon oft nichts
        if std::env::var_os(SYNC).is_none() {
            unsafe { std::env::set_var(SYNC, "1") };
        }
    }
    let mut libs = skald_render::Libraries::find(&root.home);
    let gpu = Gpu::new(display, validate, &mut libs.guests())?;
    libs.keep();
    crate::crash::card(format!("{} ({})", gpu.limits.name, gpu.limits.driver));
    Ok(gpu)
}

pub fn renderer(gpu: &Arc<Gpu>, root: &Workspace) -> Result<Renderer> {
    Renderer::new(gpu, shaders(root))
}
/// Shader liest die Engine bei sich, was sie neu übersetzt, landet beim Benutzer
pub fn shaders(root: &Workspace) -> ShaderPaths {
    let spirv = root.join("cache/shaders");
    // Ein fertiges Spiel schreibt nichts in seinen Ordner
    let own = finished().and_then(|m| user_dir(&m.game));
    let driver = own.unwrap_or_else(|| spirv.clone()).join("pipelines.bin");
    let (src, ready) = (root.engine("shaders"), root.engine("spirv"));
    ShaderPaths { own: Default::default(), src, ready, spirv, driver, slangc: slangc(root) }
}
/// Shader-Übersetzer: SKALD_SLANGC, sonst der aus scripts/setup, sonst irgendeiner im Suchpfad.
pub fn slangc(root: &Workspace) -> PathBuf {
    let exe = format!("slangc{}", std::env::consts::EXE_SUFFIX);
    let own = root.engine("tools/slang/bin").join(&exe);
    std::env::var_os("SKALD_SLANGC").map(PathBuf::from).unwrap_or(if own.exists() { own } else { exe.into() })
}
