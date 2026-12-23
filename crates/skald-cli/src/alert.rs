//! Ein Fehler, den sonst niemand sähe: Das Programm wurde ohne Konsole gestartet, also kommt er in ein eigenes Fenster.
#[cfg(windows)]
pub fn show(title: &str, e: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(h: *const u8, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null(), w(e).as_ptr(), w(title).as_ptr(), 0x10) };
}
/// Anderswo zeigt es ein Programm des Systems, das erste, das da ist. Wer an einer Konsole sitzt, hat die Meldung schon,
/// ein Server ohne Bildschirm auch
#[cfg(not(windows))]
pub fn show(name: &str, e: &str) {
    use std::{io::IsTerminal, process::Command};
    let mac = cfg!(target_os = "macos");
    let screen = mac || ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|v| std::env::var_os(v).is_some());
    if !screen || std::io::stderr().is_terminal() {
        return;
    }
    let alert = "display alert (item 1 of a) message (item 2 of a) as critical";
    let (title, text) = (format!("--title={name}"), format!("--text={e}"));
    let ways: [(&str, Vec<&str>); 4] = [
        ("osascript", vec!["-e", "on run a", "-e", alert, "-e", "end run", name, e]),
        ("zenity", vec!["--error", "--no-markup", &title, &text]),
        ("kdialog", vec!["--title", name, "--error", e]),
        ("xmessage", vec!["-center", "-title", name, e]),
    ];
    // 1 heißt nur, dass jemand das Fenster anders als mit OK geschlossen hat
    let shown =
        |(p, a): &(&str, Vec<&str>)| Command::new(p).args(a).status().is_ok_and(|s| matches!(s.code(), Some(0 | 1)));
    let _ = ways.iter().filter(|w| (w.0 == "osascript") == mac).any(shown);
}
