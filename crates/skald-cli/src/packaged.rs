use crate::{alert, boot, doctor, launch, window};
use anyhow::Result;
use skald_core::files::Workspace;
use skald_server::{open_finished, run as serve};

pub fn run() -> Result<()> {
    let mut words = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
    let program = words.next().unwrap_or_default();
    let mut words = words.peekable();
    if words.next_if(|w| w == "--shoot").is_some() {
        let dir = words.next().unwrap_or_default();
        let pictures = words.nth(1).and_then(|n| n.parse().ok()).unwrap_or(10);
        return report(&open_finished()?, doctor::Opts { shoot: Some(dir.into()), pictures, ..Default::default() });
    }
    let l = match launch::parse(words) {
        Ok(Some(l)) => l,
        Ok(None) => {
            console();
            let name = std::path::Path::new(&program).file_name().unwrap_or_default().to_string_lossy();
            print!("{}", launch::help(&name));
            return Ok(());
        }
        Err(e) => {
            let read = console();
            eprintln!("Error: {e}");
            if !read && !serves() {
                alert::show("The game could not start", &e);
            }
            std::process::exit(1);
        }
    };
    if l.report {
        console();
        let pictures = l.pictures.unwrap_or(10);
        return report(&open_finished()?, doctor::Opts { report: true, out: l.out, pictures, ..Default::default() });
    }
    if l.server {
        console();
    }
    let root = open_finished()?;
    let game = boot::finished().map(|m| m.game.clone()).unwrap_or_default();
    if l.server {
        return serve(&root, &game, &l.serve());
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
        after: 0.0,
        frames: None,
        hitches: l.hitches,
        bot: None,
        set: vec![],
        link: l.link,
    })
}
pub fn serves() -> bool {
    std::env::args_os().any(|a| a == "--server")
}
fn report(root: &Workspace, o: doctor::Opts) -> Result<()> {
    let game = boot::finished().map(|m| m.game.clone()).unwrap_or_default();
    doctor::run(root, &game, false, &o)
}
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
