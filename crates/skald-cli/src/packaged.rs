//! Start eines ausgelieferten Spiels: `skald.pack` nennt das Spiel, die Kommandozeile kennt nur `launch.rs`.
use crate::{boot, launch, window};
use anyhow::Result;

pub fn run() -> Result<()> {
    let mut words = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
    let program = words.next().unwrap_or_default();
    let l = match launch::parse(words) {
        Ok(Some(l)) => l,
        Ok(None) => {
            console();
            let name = std::path::Path::new(&program).file_name().unwrap_or_default().to_string_lossy();
            print!("{}", launch::help(&name));
            return Ok(());
        }
        // Wer Angaben macht, sitzt an einer Konsole oder ist ein Skript: kein Fenster, das jemand wegklicken müsste
        Err(e) => {
            console();
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };
    let root = boot::root()?;
    let game = boot::finished().map(|m| m.game.clone()).unwrap_or_default();
    window::run(window::Opts {
        save: Some(window::save_path(&root, &game, false)),
        prefs: Some(window::prefs_path(&root, &game, false)),
        root,
        game,
        scene: None,
        validate: false,
        mode: l.window.then_some("window"),
        size: [1600, 900],
        vsync: true,
        dev: false,
        mute: l.mute,
        bench: None,
        bot: None,
        set: vec![],
    })
}
/// Unter Windows gehört das Spiel zu keiner Konsole. Für Hilfe und Fehler leiht es sich die des Aufrufers.
fn console() {
    #[cfg(windows)]
    {
        const PARENT: u32 = u32::MAX;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn AttachConsole(process: u32) -> i32;
        }
        unsafe { AttachConsole(PARENT) };
    }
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
