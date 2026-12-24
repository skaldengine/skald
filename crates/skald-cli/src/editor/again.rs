//! Den Editor als eigenen Prozess starten: nach einem Doppelklick auf das Programm und für ein anderes Projekt. Ein
//! neuer Prozess fängt mit leerem Speicher an, vom alten Projekt bleibt nichts hängen.
use anyhow::{Context, Result};
use std::{
    ffi::OsString,
    path::PathBuf,
    process::{Command, Stdio},
};

/// So weiß der neue Prozess, dass niemand seine Konsole sieht
pub const ALONE: &str = "--alone";

/// Hat jemand das Programm doppelt angeklickt? Dann steht keine Angabe dabei, und die Konsole gehört ihm allein.
/// Wer sie aus einer Eingabeaufforderung ruft, bekommt die Hilfe, ein Skript mit umgeleiteter Ausgabe auch.
#[cfg(windows)]
pub fn double_clicked() -> bool {
    use std::io::IsTerminal;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleProcessList(list: *mut u32, most: u32) -> u32;
    }
    let mut list = [0u32; 4];
    std::env::args_os().len() == 1
        && std::io::stdout().is_terminal()
        && unsafe { GetConsoleProcessList(list.as_mut_ptr(), list.len() as u32) } == 1
}
/// Anderswo hat ein Programm ohne Terminal keine Ausgabe, von einem Skript ist das nicht zu unterscheiden
#[cfg(not(windows))]
pub fn double_clicked() -> bool {
    false
}
/// `None`: das Startfenster. Der neue Prozess hängt an keiner Konsole und läuft weiter, wenn dieser endet
pub fn start(project: Option<PathBuf>, more: &[&str]) -> Result<()> {
    let mut args: Vec<OsString> = vec![];
    if let Some(p) = &project {
        args.extend([OsString::from("--game"), p.clone().into_os_string()]);
    }
    args.extend(more.iter().filter(|m| **m == "--validate").map(OsString::from));
    args.extend(["edit", ALONE].map(OsString::from));
    args.extend(more.iter().filter(|m| **m != "--validate").map(OsString::from));
    if project.is_none() {
        args.push("--projects".into());
    }
    let mut c = Command::new(std::env::current_exe()?);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Eine unsichtbare Konsole: Was er selbst startet, etwa den Shader-Übersetzer, erbt sie und öffnet keine eigene
        c.creation_flags(0x0800_0000);
    }
    // Strg+C im Terminal des alten gilt sonst auch ihm
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    c.spawn().context("The editor could not be started again")?;
    Ok(())
}
