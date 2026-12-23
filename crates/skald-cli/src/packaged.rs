//! Start eines ausgelieferten Spiels: `skald.pack` nennt das Spiel, die Kommandozeile kennt nur `launch.rs`.
use crate::{boot, doctor, launch, net, window};
use anyhow::Result;

pub fn run() -> Result<()> {
    let mut words = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
    let program = words.next().unwrap_or_default();
    let mut words = words.peekable();
    // So ruft sich `--report` für jeden Durchlauf selbst auf
    if words.next_if(|w| w == "--shoot").is_some() {
        let dir = words.next().unwrap_or_default();
        let pictures = words.nth(1).and_then(|n| n.parse().ok()).unwrap_or(10);
        return report(doctor::Opts { shoot: Some(dir.into()), pictures, ..Default::default() });
    }
    let l = match launch::parse(words) {
        Ok(Some(l)) => l,
        Ok(None) => {
            console();
            let name = std::path::Path::new(&program).file_name().unwrap_or_default().to_string_lossy();
            print!("{}", launch::help(&name));
            return Ok(());
        }
        // Wer Angaben macht, sitzt an einer Konsole oder ist ein Skript: kein Fenster, das jemand wegklicken müsste.
        // Nur wer sie in eine Verknüpfung schrieb, sähe sonst nichts
        Err(e) => {
            let read = console();
            eprintln!("Error: {e}");
            if !read {
                show(&e);
            }
            std::process::exit(1);
        }
    };
    if l.report {
        console();
        let pictures = l.pictures.unwrap_or(10);
        return report(doctor::Opts { report: true, out: l.out, pictures, ..Default::default() });
    }
    let root = boot::open_finished()?;
    let game = boot::finished().map(|m| m.game.clone()).unwrap_or_default();
    if l.server {
        console();
        return net::host(&root, &game, &net::HostOpts::of(l.link, l.scene, l.keep));
    }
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
        hitches: l.hitches,
        bot: None,
        set: vec![],
        link: l.link,
    })
}
/// Was `skald doctor` für dieses Spiel tut
fn report(o: doctor::Opts) -> Result<()> {
    let root = boot::open_finished()?;
    let game = boot::finished().map(|m| m.game.clone()).unwrap_or_default();
    doctor::run(&root, &game, false, &o)
}
/// Unter Windows gehört das Spiel zu keiner Konsole. Für Hilfe und Fehler leiht es sich die des Aufrufers. Zurück
/// kommt, ob dort oder in einer umgeleiteten Ausgabe ankommt, was es schreibt
#[cfg(windows)]
fn console() -> bool {
    const PARENT: u32 = u32::MAX;
    const ERRORS: u32 = -12i32 as u32;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
        fn GetStdHandle(which: u32) -> isize;
    }
    unsafe { AttachConsole(PARENT) != 0 || !matches!(GetStdHandle(ERRORS), 0 | -1) }
}
#[cfg(not(windows))]
fn console() -> bool {
    true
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
/// Anderswo zeigt es ein Programm des Systems, das erste, das da ist. Wer an einer Konsole sitzt, hat die Meldung schon,
/// ein Server ohne Bildschirm auch
#[cfg(not(windows))]
pub fn show(e: &str) {
    use std::{io::IsTerminal, process::Command};
    const TITLE: &str = "The game could not start";
    let mac = cfg!(target_os = "macos");
    let screen = mac || ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|v| std::env::var_os(v).is_some());
    if !screen || std::io::stderr().is_terminal() {
        return;
    }
    let alert = "display alert (item 1 of a) message (item 2 of a) as critical";
    let (title, text) = (format!("--title={TITLE}"), format!("--text={e}"));
    let ways: [(&str, Vec<&str>); 4] = [
        ("osascript", vec!["-e", "on run a", "-e", alert, "-e", "end run", TITLE, e]),
        ("zenity", vec!["--error", "--no-markup", &title, &text]),
        ("kdialog", vec!["--title", TITLE, "--error", e]),
        ("xmessage", vec!["-center", "-title", TITLE, e]),
    ];
    // 1 heißt nur, dass jemand das Fenster anders als mit OK geschlossen hat
    let shown =
        |(p, a): &(&str, Vec<&str>)| Command::new(p).args(a).status().is_ok_and(|s| matches!(s.code(), Some(0 | 1)));
    let _ = ways.iter().filter(|w| (w.0 == "osascript") == mac).any(shown);
}
