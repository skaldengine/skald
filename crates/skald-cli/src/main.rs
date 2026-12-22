//! `skald`: ein Programm für alles. Spielen, entwickeln, prüfen, ausliefern.
#![cfg_attr(not(feature = "dev"), allow(dead_code))]
#![cfg_attr(not(feature = "dev"), windows_subsystem = "windows")]
mod boot;
#[cfg(feature = "dev")]
mod client;
#[cfg(feature = "dev")]
mod commands;
#[cfg(feature = "dev")]
mod dev;
mod engine;
#[cfg(feature = "dev")]
mod film;
#[cfg(feature = "dev")]
mod import;
mod keys;
#[cfg(feature = "dev")]
mod new;
mod session;
#[cfg(feature = "dev")]
mod tools;
mod window;

use anyhow::Result;
use std::time::Instant;
#[cfg(feature = "dev")]
use {
    clap::{Parser, Subcommand},
    engine::{Engine, Eye, Img},
    glam::Vec3,
    skald_core::input::Input,
    std::path::PathBuf,
};

#[cfg(feature = "dev")]
#[derive(Parser)]
#[command(
    name = "skald",
    version,
    about = "Skald: a game engine for story games, controlled entirely through text",
    after_help = "Commands for the running dev mode (look, change, variants, set, query, eval, state, perf, press, step, strip, rewind, …): skald docs commands"
)]
struct Cli {
    /// Game in games/<name>
    #[arg(long, global = true, default_value = "winterwacht")]
    game: String,
    /// Turn on the Vulkan validation layer (slow, finds mistakes in the renderer)
    #[arg(long)]
    validate: bool,
    #[command(subcommand)]
    cmd: Cmd,
}
#[cfg(feature = "dev")]
#[derive(Subcommand)]
enum Cmd {
    /// Create a new game in games/<name>: playable, with terrain, a character, light and a script
    New {
        /// Name of the new game and its folder: a–z, digits, _ and -
        name: String,
    },
    /// Bring a glTF model (.glb, .gltf) with materials, textures and skeleton into a game
    Import(import::Opts),
    /// Play the game as players see it
    Play(Win),
    /// Develop: every saved file appears in the running game at once
    Dev {
        #[command(flatten)]
        win: Win,
        /// Without a window: works only when a command arrives
        #[arg(long)]
        headless: bool,
    },
    /// Render a picture without a window and without a running dev mode
    Shot(Shot),
    /// Render a film without a window: every frame in full quality, evenly spaced in time
    Film(film::Film),
    /// Check all files, no graphics card needed
    Check,
    /// Let the bots in bots/ play the game, no graphics card needed
    Test {
        /// Only this bot
        bot: Option<String>,
    },
    /// Compare the fixed views in pictures.toml with the stored pictures
    Compare {
        /// Only this picture
        name: Option<String>,
        /// Accept the current pictures as correct
        #[arg(long)]
        accept: bool,
    },
    /// Build the finished game into dist/
    Build {
        /// Output folder, default dist/<title>
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Read the reference. Without a topic: getting-started. 'skald docs topics' lists all, other words are searched for
    Docs { topic: Vec<String> },
    /// Tools for agents over the Model Context Protocol
    Mcp,
    #[command(external_subcommand)]
    Live(Vec<String>),
}
#[cfg(feature = "dev")]
#[derive(clap::Args)]
struct Win {
    /// Scene, default is the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// Full screen instead of a window
    #[arg(long)]
    fullscreen: bool,
    /// Size of the picture in pixels
    #[arg(long, default_value = "1920x1080", value_parser = size)]
    size: [u32; 2],
    /// Do not bind the frame rate to the screen
    #[arg(long)]
    no_vsync: bool,
    /// No sound
    #[arg(long)]
    mute: bool,
    /// Measure for this many seconds, print frame rate and frame times as JSON, then quit
    #[arg(long, value_name = "SECONDS")]
    bench: Option<f32>,
}
#[cfg(feature = "dev")]
#[derive(clap::Args)]
struct Shot {
    /// Scene, default is the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// Camera position x,y,z
    #[arg(long, value_parser = vec3, allow_hyphen_values = true)]
    cam: Option<Vec3>,
    /// Point to look at x,y,z
    #[arg(long, value_parser = vec3, allow_hyphen_values = true)]
    target: Option<Vec3>,
    /// Field of view in degrees
    #[arg(long)]
    fov: Option<f32>,
    /// Size of the picture in pixels
    #[arg(long, default_value = "1920x1080", value_parser = size)]
    size: [u32; 2],
    /// Frames before the picture, so that light and anti-aliasing settle
    #[arg(long, default_value_t = 48)]
    frames: u32,
    /// Seconds of game time before the picture
    #[arg(long, default_value_t = 0.0)]
    at: f32,
    /// Debug view 1 to 7, as in look
    #[arg(long, default_value_t = 0)]
    debug: u32,
    /// Internal resolution relative to the output
    #[arg(long)]
    scale: Option<f32>,
    /// Luau to run before the first frame, for example 'world:find("held"):play("hieb1")'
    #[arg(long)]
    eval: Vec<String>,
    /// Several moments on one sheet, for example 0.1,0.2,0.3
    #[arg(long, value_delimiter = ',')]
    strip: Vec<f32>,
    /// Columns of the sheet
    #[arg(long, default_value_t = 4)]
    cols: u32,
    /// Reduce the pictures on the sheet by this factor
    #[arg(long, default_value_t = 2)]
    shrink: u32,
    /// List graphics memory by name
    #[arg(long)]
    memory: bool,
    /// Output file
    #[arg(short, long, default_value = "cache/shot.png")]
    out: PathBuf,
}
#[cfg(feature = "dev")]
fn vec3(s: &str) -> Result<Vec3, String> {
    let v: Vec<f32> = s
        .split(',')
        .map(|x| x.trim().parse().map_err(|_| format!("'{s}': expected x,y,z")))
        .collect::<Result<_, _>>()?;
    <[f32; 3]>::try_from(v).map(Vec3::from).map_err(|_| format!("'{s}': expected three numbers x,y,z"))
}
#[cfg(feature = "dev")]
fn size(s: &str) -> Result<[u32; 2], String> {
    let (a, b) = s.split_once('x').ok_or("expected WIDTHxHEIGHT, for example 1920x1080")?;
    Ok([a.parse().map_err(|_| "invalid width")?, b.parse().map_err(|_| "invalid height")?])
}

struct Log(Instant);
impl log::Log for Log {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) && r.target().starts_with("skald") {
            eprintln!(
                "[{:6.2}] {}{}",
                self.0.elapsed().as_secs_f32(),
                if r.level() < log::Level::Info { "! " } else { "" },
                r.args()
            );
        }
    }
    fn flush(&self) {}
}

/// Ausgeliefertes Spiel: startet sofort, ohne Kommandozeile.
#[cfg(not(feature = "dev"))]
fn run() -> Result<()> {
    let root = boot::root()?;
    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(root.join("skald.pack"))?)?;
    let game = j["game"].as_str().unwrap_or("").to_string();
    let has = |n: &str| std::env::args().any(|a| a == n);
    let windowed = has("--window");
    window::run(window::Opts {
        save: Some(window::save_path(&root, &game, false)),
        root,
        game,
        scene: None,
        validate: false,
        fullscreen: !windowed,
        size: [1600, 900],
        vsync: true,
        dev: false,
        mute: has("--mute"),
        bench: None,
    })
}
/// Ohne Konsole braucht ein Fehler ein eigenes Fenster.
#[cfg(all(not(feature = "dev"), windows))]
fn show(e: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(h: *const u8, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null(), w(e).as_ptr(), w("The game could not start").as_ptr(), 0x10) };
}

fn main() {
    log::set_boxed_logger(Box::new(Log(Instant::now()))).ok();
    log::set_max_level(log::LevelFilter::Info);
    if let Err(e) = run() {
        eprintln!("Error: {e:#}");
        #[cfg(all(not(feature = "dev"), windows))]
        show(&format!("{e:#}"));
        std::process::exit(1);
    }
}

#[cfg(feature = "dev")]
fn run() -> Result<()> {
    let c = Cli::parse();
    if let Cmd::Docs { topic } = &c.cmd {
        print!("{}", tools::docs(Some(topic.join(" ")).filter(|t| !t.is_empty()).as_deref())?);
        return Ok(());
    }
    let root = boot::root()?;
    let open = |w: Win, dev: bool| {
        let save = window::save_path(&root, &c.game, dev);
        window::run(window::Opts {
            root: root.clone(),
            game: c.game.clone(),
            scene: w.scene,
            validate: c.validate,
            fullscreen: w.fullscreen,
            size: w.size,
            vsync: !w.no_vsync,
            save: Some(save).filter(|_| w.bench.is_none()),
            dev,
            mute: w.mute,
            bench: w.bench,
        })
    };
    match c.cmd {
        Cmd::New { name } => new::create(&root, &name)?,
        Cmd::Import(o) => import::run(&root, &c.game, &o)?,
        Cmd::Play(w) => open(w, false)?,
        Cmd::Dev { win, headless: false } => open(win, true)?,
        Cmd::Dev { win, .. } => dev::Dev::headless(&root, &c.game, win.scene.as_deref(), win.size, c.validate)?,
        Cmd::Check => {
            let e = tools::check(&root, &c.game)?;
            e.iter().for_each(|e| println!("{e}"));
            anyhow::ensure!(e.is_empty(), "{} error{} found", e.len(), if e.len() == 1 { "" } else { "s" });
            println!("Everything is fine");
        }
        Cmd::Test { bot } => {
            let r = tools::test(&root, &c.game, bot.as_deref())?;
            r.iter().for_each(|r| println!("{}", r.line()));
            anyhow::ensure!(
                r.iter().all(|r| r.ok),
                "{} of {} bots failed",
                r.iter().filter(|r| !r.ok).count(),
                r.len()
            );
        }
        Cmd::Compare { name, accept } => anyhow::ensure!(
            tools::compare(&root, &c.game, accept, name.as_deref(), c.validate)?,
            "Pictures differ. If that is intended: skald compare --accept"
        ),
        Cmd::Build { out } => tools::build(&root, &c.game, out)?,
        Cmd::Docs { .. } => {}
        Cmd::Mcp => client::mcp(&root, &c.game)?,
        Cmd::Live(w) => client::call(&root, &w)?,
        Cmd::Film(s) => film::run(Engine::headless(&root, &c.game, s.scene.as_deref(), s.size, c.validate)?, &s)?,
        Cmd::Shot(s) => {
            let mut e = Engine::headless(&root, &c.game, s.scene.as_deref(), s.size, c.validate)?;
            if let Some(k) = s.scale {
                e.r.quality.scale = k;
            }
            for l in &s.eval {
                println!("{}", e.game.script.eval(l)?);
            }
            let eye = Eye { pos: s.cam, target: s.target, fov: s.fov, debug: s.debug };
            let dt = 1.0 / 60.0;
            let at = if s.strip.is_empty() { vec![s.at] } else { s.strip.clone() };
            let (mut now, mut out) = (0, vec![]);
            for t in &at {
                let goal = (t / dt).round() as u32 + if s.strip.is_empty() { s.frames } else { 0 };
                while now < goal || now == 0 {
                    e.tick(Input { dt, ..Default::default() })?;
                    now += 1;
                    // Kurz vor der Aufnahme mitzeichnen, damit Spuren und Verlauf stimmen
                    if now + s.frames.min(if s.strip.is_empty() { 48 } else { 14 }) >= goal {
                        if !s.strip.is_empty() {
                            e.label(&format!("{t:.2} s"));
                        }
                        e.draw(None, &eye)?;
                    }
                }
                out.push(e.capture()?);
            }
            let img = if out.len() == 1 {
                out.pop().unwrap()
            } else {
                Img::sheet(&out.iter().map(|i| i.half(s.shrink)).collect::<Vec<_>>(), s.cols)
            };
            img.save(&s.out)?;
            println!(
                "{} | {} entities, {} clusters, {} triangles",
                s.out.display(),
                e.game.world.borrow().entities.len(),
                e.r.stats_clusters,
                e.r.stats_tris
            );
            println!("{}", e.timings().iter().map(|(n, v)| format!("{n} {v:.2}")).collect::<Vec<_>>().join(" | "));
            if s.memory {
                let (u, t) = e.gpu.memory();
                println!("The driver reports {} of {} MB", u >> 20, t >> 20);
                for (n, c, b) in e.gpu.memory_by_name().iter().take(40) {
                    println!("{:6} MB  {c:4}×  {n}", b >> 20);
                }
            }
            for x in e.gpu.messages.0.lock().iter().take(12) {
                println!("VULKAN: {x}");
            }
        }
    }
    Ok(())
}
