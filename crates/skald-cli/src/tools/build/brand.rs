//! Name und Symbol des Spiels in sein Programm schreiben. Windows hat dafür Funktionen, übersetzt wird nichts.
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Kopie des Programms `exe` in `dir`, die sich als `title` ausgibt. `icon`: Inhalt einer .ico-Datei
pub fn brand(exe: &Path, dir: &Path, title: &str, icon: Option<&[u8]>) -> Result<PathBuf> {
    if !cfg!(windows) {
        return Ok(exe.into());
    }
    std::fs::create_dir_all(dir)?;
    let to = dir.join("player.exe");
    let mut all = vec![(VERSION, 1, version(title))];
    all.extend(icon.map(pictures).into_iter().flatten());
    // Virenwächter halten ein frisches Programm gern noch einen Augenblick fest
    for wait in [100, 500, 2000] {
        std::fs::write(&to, std::fs::read(exe)?)?;
        if write(&to, &all).is_ok() {
            return Ok(to);
        }
        std::thread::sleep(std::time::Duration::from_millis(wait));
    }
    write(&to, &all).with_context(|| format!("The name and icon could not be written into {}", to.display()))?;
    Ok(to)
}

const ICON: u16 = 3;
const GROUP: u16 = 14;
const VERSION: u16 = 16;

/// Art, Nummer und Inhalt einer Ressource
type Resource = (u16, u16, Vec<u8>);

/// Jede Größe ist eine Ressource für sich, dazu das Verzeichnis aller Größen unter der Nummer 1. Wie in `build.rs`
fn pictures(ico: &[u8]) -> Vec<Resource> {
    let at = |i: usize| u32::from_le_bytes(ico[i..i + 4].try_into().unwrap()) as usize;
    let mut group = ico[..6].to_vec();
    let mut all: Vec<Resource> = (1..)
        .zip(ico[6..].chunks_exact(16).take(ico[4] as usize).enumerate())
        .map(|(n, (k, e))| {
            group.extend(&e[..12]);
            group.extend(u16::to_le_bytes(n));
            let (len, from) = (at(6 + k * 16 + 8), at(6 + k * 16 + 12));
            (ICON, n, ico[from..from + len].to_vec())
        })
        .collect();
    all.push((GROUP, 1, group));
    all
}
/// Was der Explorer und der Task-Manager als Namen zeigen
fn version(title: &str) -> Vec<u8> {
    let text = |s: &str| s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<_>>();
    // `unit`: Bei Texten zählt Windows die Länge in Zeichen
    let node = |key: &str, value: &[u8], unit: usize, below: &[Vec<u8>]| {
        let words = [0, (value.len() / unit) as u16, (unit == 2) as u16];
        let mut b: Vec<u8> = words.into_iter().flat_map(u16::to_le_bytes).chain(text(key)).collect();
        for part in [value].into_iter().chain(below.iter().map(Vec::as_slice)) {
            b.resize(b.len().next_multiple_of(4), 0);
            b.extend(part);
        }
        let len = b.len() as u16;
        b[..2].copy_from_slice(&len.to_le_bytes());
        b
    };
    let names = ["FileDescription", "ProductName"].map(|k| node(k, &text(title), 2, &[]));
    let strings = node("StringFileInfo", &[], 2, &[node("040904B0", &[], 2, &names)]);
    let language = node("VarFileInfo", &[], 2, &[node("Translation", &[9, 4, 0xB0, 4], 1, &[])]);
    let fixed = [0xFEEF_04BD, 0x1_0000, 0, 0, 0, 0, 0x3F, 0, 0x4_0004, 1, 0, 0, 0u32];
    let fixed: Vec<u8> = fixed.into_iter().flat_map(u32::to_le_bytes).collect();
    node("VS_VERSION_INFO", &fixed, 1, &[strings, language])
}

#[cfg(windows)]
fn write(exe: &Path, all: &[Resource]) -> std::io::Result<()> {
    use std::{io::Error, os::windows::ffi::OsStrExt};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn BeginUpdateResourceW(file: *const u16, delete: i32) -> *mut u8;
        fn UpdateResourceW(h: *mut u8, kind: usize, name: usize, lang: u16, data: *const u8, len: u32) -> i32;
        fn EndUpdateResourceW(h: *mut u8, discard: i32) -> i32;
    }
    let file: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    unsafe {
        let h = BeginUpdateResourceW(file.as_ptr(), 0);
        if h.is_null() {
            return Err(Error::last_os_error());
        }
        for (kind, name, data) in all {
            if UpdateResourceW(h, *kind as usize, *name as usize, 0, data.as_ptr(), data.len() as u32) == 0 {
                let e = Error::last_os_error();
                EndUpdateResourceW(h, 1);
                return Err(e);
            }
        }
        if EndUpdateResourceW(h, 0) == 0 { Err(Error::last_os_error()) } else { Ok(()) }
    }
}
#[cfg(not(windows))]
fn write(_: &Path, _: &[Resource]) -> std::io::Result<()> {
    Ok(())
}

#[cfg(windows)]
#[test]
fn a_program_with_a_new_name_still_starts() {
    let dir = std::env::temp_dir().join(format!("skald_brand_{}", std::process::id()));
    let ico = [&[0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0, 9, 0, 0, 0, 22, 0, 0, 0][..], b"a picture"].concat();
    let own = std::env::current_exe().unwrap();
    let new = brand(&own, &dir, "Die Höhle", Some(&ico)).unwrap();
    let b = std::fs::read(&new).unwrap();
    let title: Vec<u8> = "Die Höhle".encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert!(memchr::memmem::find(&b, &title).is_some() && memchr::memmem::find(&b, b"a picture").is_some());
    assert!(std::process::Command::new(&new).arg("--list").output().unwrap().status.success());
    // Derselbe Stand gibt dieselbe Datei, sonst wäre jedes Update größer als nötig
    assert_eq!(b, std::fs::read(brand(&own, &dir, "Die Höhle", Some(&ico)).unwrap()).unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}
