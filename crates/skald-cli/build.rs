//! Das Symbol des Programms: aus einer .ico-Datei die Ressourcen machen, die der Binder unter Windows anhängt.
//! `skald build` nennt mit SKALD_ICON das Symbol des Spiels, sonst ist es das von Skald.
use std::{env, fs, path::PathBuf};

const ICON: u16 = 3;
const GROUP: u16 = 14;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=SKALD_ICON");
    let own = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../assets/icon.ico");
    let ico = env::var_os("SKALD_ICON").map_or(own, PathBuf::from);
    println!("cargo:rerun-if-changed={}", ico.display());
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let b = fs::read(&ico).unwrap_or_else(|e| panic!("{} cannot be read: {e}", ico.display()));
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("icon.res");
    fs::write(&out, resources(&b)).unwrap();
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
/// Jede Größe ist eine Ressource für sich, dazu das Verzeichnis aller Größen unter der Nummer 1
fn resources(ico: &[u8]) -> Vec<u8> {
    let u16_at = |i: usize| u16::from_le_bytes([ico[i], ico[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes(ico[i..i + 4].try_into().unwrap()) as usize;
    let mut out = vec![];
    // Der leere Eintrag am Anfang sagt, dass es 32 Bit sind
    add(&mut out, 0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for k in 0..u16_at(4) {
        let e = 6 + k as usize * 16;
        let (len, at) = (u32_at(e + 8), u32_at(e + 12));
        add(&mut out, ICON, k + 1, &ico[at..at + len]);
        group.extend_from_slice(&ico[e..e + 12]);
        group.extend_from_slice(&(k + 1).to_le_bytes());
    }
    add(&mut out, GROUP, 1, &group);
    out
}
fn add(out: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    let mut n = |b: &[u8]| out.extend_from_slice(b);
    n(&(data.len() as u32).to_le_bytes());
    n(&32u32.to_le_bytes());
    for id in [kind, name] {
        n(&u16::MAX.to_le_bytes());
        n(&id.to_le_bytes());
    }
    // Fassung, Speicher, Sprache, Fassung, Merkmale
    n(&[0; 16]);
    n(data);
    out.resize(out.len().next_multiple_of(4), 0);
}
