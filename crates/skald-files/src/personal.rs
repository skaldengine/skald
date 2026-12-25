//! Ordner, die dem Benutzer gehören und zu keinem Spiel: seine Dokumente, seine Projekte, was sich ein Programm merkt.
use crate::user;
use std::path::PathBuf;

/// So heißt der Ordner mit den Projekten in den Dokumenten, und der mit den Notizen des Editors
const NAME: &str = "Skald";

/// Was sich ein Programm für diesen Benutzer merkt: Spielstände, fertige Pipelines, zuletzt Geöffnetes
pub fn user_dir(name: &str) -> Option<PathBuf> {
    if !user::has_folders() {
        return Some(name.replace(['/', '\\', ':'], "_").into());
    }
    let usual = if cfg!(target_os = "macos") { "Library/Application Support" } else { ".local/share" };
    let home = || std::env::home_dir().filter(|_| cfg!(unix)).map(|h| h.join(usual).into());
    let d = std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_DATA_HOME")).or_else(home)?;
    Some(PathBuf::from(d).join(name))
}
/// Notizen des Editors, die für alle Projekte gelten
pub fn notes() -> PathBuf {
    user_dir(NAME).unwrap_or_else(|| std::env::temp_dir().join(NAME))
}
/// Hierher kommen neue Projekte, wenn niemand etwas anderes sagt: `Dokumente/Skald`
pub fn projects() -> PathBuf {
    let home = || std::env::home_dir().unwrap_or_else(|| ".".into());
    documents().unwrap_or_else(|| home().join("Documents")).join(NAME)
}
/// Unter Windows kann er woanders liegen als üblich, etwa in einem Ordner, der sich mit einem Dienst abgleicht
#[cfg(windows)]
fn documents() -> Option<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr::null_mut};
    #[repr(C)]
    #[allow(dead_code)]
    struct Guid(u32, u16, u16, [u8; 8]);
    const DOCUMENTS: Guid = Guid(0xfdd3_9ad0, 0x238f, 0x46af, [0xad, 0xb4, 0x6c, 0x85, 0x48, 0x03, 0x69, 0xc7]);
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: *mut u8, path: *mut *mut u16) -> i32;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoTaskMemFree(p: *mut u16);
    }
    let mut p: *mut u16 = null_mut();
    // Der Text endet mit einer Null und wird auch nach einem Fehler freigegeben
    unsafe {
        let good = SHGetKnownFolderPath(&DOCUMENTS, 0, null_mut(), &mut p) == 0 && !p.is_null();
        let text = good.then(|| {
            let n = (0..).take_while(|i| *p.add(*i) != 0).count();
            OsString::from_wide(std::slice::from_raw_parts(p, n))
        });
        CoTaskMemFree(p);
        text.map(PathBuf::from)
    }
}
/// Anderswo steht er, übersetzt, in einer Datei der Arbeitsfläche: `XDG_DOCUMENTS_DIR="$HOME/Dokumente"`
#[cfg(not(windows))]
fn documents() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    let text = std::fs::read_to_string(home.join(".config/user-dirs.dirs")).unwrap_or_default();
    let line = text.lines().find_map(|l| l.trim().strip_prefix("XDG_DOCUMENTS_DIR="))?;
    let at = line.trim_matches('"');
    Some(at.strip_prefix("$HOME/").map_or_else(|| at.into(), |r| home.join(r)))
}

/// Laufwerke, unter anderen Systemen als Windows keine. Fragt keines davon, denn ein fehlendes im Netz antwortet erst
/// nach Sekunden
#[cfg(windows)]
pub fn drives() -> Vec<PathBuf> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLogicalDrives() -> u32;
    }
    let have = unsafe { GetLogicalDrives() };
    ('A'..='Z').enumerate().filter(|(i, _)| (have >> i) & 1 == 1).map(|(_, c)| format!("{c}:\\").into()).collect()
}
#[cfg(not(windows))]
pub fn drives() -> Vec<PathBuf> {
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projects_have_a_place_of_their_own() {
        assert!(projects().ends_with(NAME) && projects().parent().is_some_and(|p| p.is_absolute()));
        assert!(notes().ends_with(NAME) && notes() != projects());
    }
}
