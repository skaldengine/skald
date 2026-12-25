use anyhow::{Context, Result};
use std::{
    ffi::OsString,
    path::PathBuf,
    process::{Command, Stdio},
};

pub const ALONE: &str = "--alone";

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
#[cfg(not(windows))]
pub fn double_clicked() -> bool {
    false
}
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
        c.creation_flags(0x0800_0000);
    }
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    c.spawn().context("The editor could not be started again")?;
    Ok(())
}
