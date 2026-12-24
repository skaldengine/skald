//! Ein Projekt ist nur einmal offen. `cache/dev.json` sagt, von wem: Prozess, Spiel, und ob es der Editor ist.
use super::link::{connect, info};
use serde_json::Value;
use std::path::Path;

/// Wer dieses Projekt offen hält
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum By {
    Dev,
    Editor,
}
impl By {
    pub(super) fn name(self) -> &'static str {
        if self == By::Editor { "editor" } else { "dev" }
    }
}
/// Ist es schon offen? Dann, was der Benutzer dazu wissen muss
pub fn taken(root: &Path) -> Option<String> {
    connect(root)?;
    let j: Value = serde_json::from_slice(&std::fs::read(info(root)).ok()?).ok()?;
    // Derselbe Prozess versucht es noch einmal: Der Anschluss von vorhin gehört ihm selbst
    (j["pid"].as_u64() != Some(std::process::id() as u64)).then(|| words(&j))
}
fn words(j: &Value) -> String {
    let (game, pid) = (j["game"].as_str().unwrap_or("A game"), j["pid"].as_u64().unwrap_or(0));
    if j["by"] == By::Editor.name() {
        return format!(
            "{game} is already open in the editor, in another window (process {pid}). \
             Go on there, or close that window first. Nothing was changed or lost."
        );
    }
    format!("A dev mode is already running for this project (process {pid}). End it with 'skald quit'.")
}
/// Läuft er noch? Nach einem Absturz kann ein fremdes Programm den Anschluss bekommen haben
#[cfg(windows)]
pub(super) fn alive(pid: u32) -> bool {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn GetExitCodeProcess(process: *mut c_void, code: *mut u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    // Nur Auskunft. Ein beendeter Prozess kann noch zu öffnen sein, hat aber schon ein Ergebnis
    const ASK: u32 = 0x1000;
    const RUNS: u32 = 259;
    const DENIED: i32 = 5;
    unsafe {
        let p = OpenProcess(ASK, 0, pid);
        if p.is_null() {
            return std::io::Error::last_os_error().raw_os_error() == Some(DENIED);
        }
        let mut code = 0;
        let known = GetExitCodeProcess(p, &mut code) != 0;
        CloseHandle(p);
        !known || code == RUNS
    }
}
#[cfg(not(windows))]
pub(super) fn alive(pid: u32) -> bool {
    let all = Path::new("/proc");
    !all.join("self").exists() || all.join(pid.to_string()).exists()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn this_process_is_alive() {
        assert!(alive(std::process::id()));
        // Keine Nummer eines Prozesses. Anderswo lässt sich das nicht ohne Weiteres nachschlagen
        assert!(!alive(0x7fff_fffd) || !cfg!(any(windows, target_os = "linux")));
    }
    #[test]
    fn the_message_says_who_has_it() {
        let of = |by: By| words(&serde_json::json!({"game": "tal", "pid": 7, "by": by.name()}));
        assert!(of(By::Editor).starts_with("tal is already open in the editor"), "{}", of(By::Editor));
        assert!(of(By::Dev).contains("process 7") && of(By::Dev).contains("skald quit"));
    }
}
