//! Ein fertiges Spiel oder einen fertigen Server aus `skald build` öffnen.
use anyhow::{Context, Result, ensure};
use skald_core::files::{self, Manifest, Packs, Workspace};
use std::{path::PathBuf, sync::OnceLock};

static FINISHED: OnceLock<Manifest> = OnceLock::new();

/// Läuft hier ein fertiges Spiel aus `skald build`? Dann seine Beschreibung
pub fn finished() -> Option<&'static Manifest> {
    FINISHED.get()
}
/// Das laufende Programm. macOS nennt den Weg, über den es gestartet wurde, etwa eine Verknüpfung im Suchpfad
pub fn program() -> Result<PathBuf> {
    let p = std::env::current_exe()?;
    // Unter Windows käme `\\?\` davor
    Ok(if cfg!(unix) { p.canonicalize()? } else { p })
}
/// Ein fertiges Spiel nimmt immer den Ordner seines Programms, egal von wo es gestartet wird. Danach sind seine Pakete
/// offen.
pub fn open_finished() -> Result<Workspace> {
    let exe = program()?;
    let dir = exe.parent().context("the program has no folder")?;
    if let Some((p, m)) = Packs::single(&exe)? {
        files::mount(p)?;
        files::finish();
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
    Packs::of(dir, &m)?.map(files::mount).transpose()?;
    files::finish();
    FINISHED.set(m).ok();
    Ok(Workspace::flat(dir))
}
