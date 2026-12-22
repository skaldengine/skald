//! Start eines ausgelieferten Spiels: `skald.pack` nennt das Spiel.
use crate::{boot, window};
use anyhow::Result;

pub fn run() -> Result<()> {
    let has = |w: &str| std::env::args().any(|a| a == w);
    let root = boot::root()?;
    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("skald.pack"))?)?;
    let game = j["game"].as_str().unwrap_or("").to_string();
    window::run(window::Opts {
        save: Some(window::save_path(&root, &game, false)),
        root,
        game,
        scene: None,
        validate: false,
        fullscreen: !has("--window"),
        size: [1600, 900],
        vsync: true,
        dev: false,
        mute: has("--mute"),
        bench: None,
    })
}
/// Ohne Konsole braucht ein Fehler ein eigenes Fenster.
#[cfg(windows)]
pub fn show(e: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(h: *const u8, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null(), w(e).as_ptr(), w("The game could not start").as_ptr(), 0x10) };
}
