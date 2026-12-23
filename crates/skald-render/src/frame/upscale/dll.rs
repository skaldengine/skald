//! Fremde Bibliotheken finden, laden und bis zum Ende behalten. Skald liefert keine mit:
//! Sie liegen neben dem Programm oder in tools/upscalers, siehe scripts/upscalers und docs/en/upscaling.md
use super::{dlss::DlssLib, xess::XessLib};
use anyhow::{Context, Result};
use libloading::Library;
use skald_gpu::Guest;
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

static LIBS: OnceLock<Libraries> = OnceLock::new();

/// Was gefunden wurde, oder warum es fehlt
pub struct Libraries {
    pub(super) xess: Result<XessLib, String>,
    pub(super) dlss: Result<DlssLib, String>,
}
impl Libraries {
    /// `home`: Ordner der Engine. Vor [`skald_gpu::Gpu::new`] aufrufen: Die Bibliotheken wollen beim Anlegen des Geräts mitreden
    pub fn find(home: &Path) -> Self {
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(Into::into));
        let dirs: Vec<PathBuf> = exe.into_iter().chain([home.join("tools/upscalers")]).collect();
        let why = |e: anyhow::Error| format!("{e:#}");
        Self { xess: XessLib::load(&dirs).map_err(why), dlss: DlssLib::load(&dirs).map_err(why) }
    }
    pub fn guests(&mut self) -> Vec<&mut dyn Guest> {
        let mut v: Vec<&mut dyn Guest> = vec![];
        v.extend(self.xess.as_mut().ok().map(|x| x as &mut dyn Guest));
        v.extend(self.dlss.as_mut().ok().map(|x| x as &mut dyn Guest));
        v
    }
    /// Nach dem Gerät: Ab jetzt findet der Renderer sie
    pub fn keep(self) {
        for (n, l) in [("XeSS", self.xess.as_ref().map(|_| ())), ("DLSS", self.dlss.as_ref().map(|_| ()))] {
            match l {
                Ok(()) => log::info!("{n} found"),
                Err(e) => log::debug!("{n}: {e}"),
            }
        }
        let _ = LIBS.set(self);
    }
}
pub(super) fn kept() -> Option<&'static Libraries> {
    LIBS.get()
}

/// Nur mit vollem Pfad laden, damit nie eine gleichnamige Datei von anderswo ins Programm kommt
pub(super) fn open(dirs: &[PathBuf], file: &str) -> Result<(Library, PathBuf)> {
    let p = dirs.iter().map(|d| d.join(file)).find(|p| p.is_file());
    let p = p.with_context(|| format!("{file} is not installed, see: skald docs upscaling."))?;
    let p = std::path::absolute(p)?;
    #[cfg(windows)]
    let lib = {
        use libloading::os::windows as w;
        let from = w::LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | w::LOAD_LIBRARY_SEARCH_DEFAULT_DIRS;
        unsafe { w::Library::load_with_flags(&p, from) }.map(Library::from)
    };
    #[cfg(not(windows))]
    let lib = unsafe { Library::new(&p) };
    Ok((lib.with_context(|| format!("{} cannot be loaded", p.display()))?, p))
}

/// Eine Tabelle von Funktionen aus einer Bibliothek
macro_rules! functions {
    ($t:ident { $($n:ident = $c:literal: fn($($a:ty),*) -> $r:ty),* $(,)? }) => {
        pub struct $t { $(pub $n: unsafe extern "C" fn($($a),*) -> $r),* }
        impl $t {
            pub fn of(l: &libloading::Library) -> anyhow::Result<Self> {
                use anyhow::Context;
                Ok(Self { $($n: *unsafe { l.get($c) }
                    .with_context(|| format!("the library has no {}", String::from_utf8_lossy($c)))?),* })
            }
        }
    };
}
pub(super) use functions;
