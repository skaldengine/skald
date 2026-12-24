//! Start eines ausgelieferten Spiels: `skald.pack` nennt das Spiel, die Kommandozeile kennt nur `launch.rs`.
use crate::{alert, boot, doctor, launch, net, window};
use anyhow::Result;
use skald_core::files::Workspace;

pub fn run() -> Result<()> {
    let mut words = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
    let program = words.next().unwrap_or_default();
    let mut words = words.peekable();
    // So ruft sich `--report` für jeden Durchlauf selbst auf
    if words.next_if(|w| w == "--shoot").is_some() {
        let dir = words.next().unwrap_or_default();
        let pictures = words.nth(1).and_then(|n| n.parse().ok()).unwrap_or(10);
        return report(
            &boot::open_finished()?,
            doctor::Opts { shoot: Some(dir.into()), pictures, ..Default::default() },
        );
    }
    // Erst das Spiel weiß, ob es nur ein Server ist. Was daran fehlt, zählt erst, wenn es losgeht
    let root = boot::open_finished();
    let only = boot::finished().is_some_and(|m| m.server);
    let l = match launch::parse(only.then(|| "--server".into()).into_iter().chain(words)) {
        Ok(Some(l)) => l,
        Ok(None) => {
            console();
            let name = std::path::Path::new(&program).file_name().unwrap_or_default().to_string_lossy();
            print!("{}", launch::help(&name, only));
            return Ok(());
        }
        // Wer Angaben macht, sitzt an einer Konsole oder ist ein Skript: kein Fenster, das jemand wegklicken müsste.
        // Nur wer sie in eine Verknüpfung schrieb, sähe sonst nichts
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
        return report(&root?, doctor::Opts { report: true, out: l.out, pictures, ..Default::default() });
    }
    if l.server {
        console();
    }
    let root = root?;
    let game = boot::finished().map(|m| m.game.clone()).unwrap_or_default();
    if l.server {
        let o = net::HostOpts::of(l.link, l.scene, l.players).keeps(l.keep, l.world.map(Into::into));
        return net::host(&root, &game, &o);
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
/// Läuft hier ein Server? Dann sitzt niemand davor, der ein Fenster mit einem Fehler schließen könnte
pub fn serves() -> bool {
    boot::finished().is_some_and(|m| m.server) || std::env::args_os().any(|a| a == "--server")
}
/// Was `skald doctor` für dieses Spiel tut
fn report(root: &Workspace, o: doctor::Opts) -> Result<()> {
    let game = boot::finished().map(|m| m.game.clone()).unwrap_or_default();
    doctor::run(root, &game, false, &o)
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
