//! Die Kommandozeile von `skald`: welche Unterbefehle es gibt und wer sie ausführt.
mod shot;
pub mod values;

use crate::{boot, client, dev, doctor, editor, film, import, link::Link, mcp, net, new, tools, upscale, window};
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use std::path::Path;

#[derive(Parser)]
#[command(
    name = "skald",
    version,
    about = "Skald: a game engine for every kind of game, controlled entirely through text",
    after_help = "Commands for the running dev mode (look, change, variants, set, query, eval, state, perf, press, \
                  step, strip, rewind, …): skald docs commands"
)]
struct Cli {
    /// Game in games/<name>. Default: the one whose folder you are in, else the only one there is, else winterwacht
    #[arg(long, global = true)]
    game: Option<String>,
    /// Turn on the Vulkan validation layer (slow, finds mistakes in the renderer)
    #[arg(long)]
    validate: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create a new game in games/<name>: small, playable, with a bot that plays it. See skald docs kinds-of-games
    #[command(after_help = format!("Kinds of games:\n{}", new::list()))]
    New {
        /// Name of the new game and its folder: a–z, digits, _ and -
        name: String,
        /// Which kind of game, see the list below
        #[arg(long, default_value = skald_start::DEFAULT)]
        kind: String,
    },
    /// Bring a glTF model (.glb, .gltf) with materials, textures and skeleton into a game, or motions (.bvh, .glb)
    Import(import::Opts),
    /// List recorded motions, or draw them as a sheet
    Motions(tools::motions::Opts),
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
    /// Open the editor: the game in the middle, panels around it, writes the same text files
    Edit(editor::Opts),
    /// Render a picture without a window and without a running dev mode
    Shot(shot::Shot),
    /// Render a film without a window: every frame in full quality, evenly spaced in time
    Film(film::Film),
    /// Compare the upscalers on a moving scene: sharpness, flicker and time per mode, with pictures
    Upscale(upscale::Opts),
    /// Check all files, no graphics card needed
    Check,
    /// Let the bots in bots/ play the game, no graphics card needed
    Test {
        /// Only this bot
        bot: Option<String>,
        /// How many bots play at the same time. A large scene needs 2 to 3 GB for each
        #[arg(long, default_value_t = tools::side_by_side::usual())]
        jobs: usize,
    },
    /// Let players of different styles wander through the game and report what goes wrong, with recordings and maps
    Playtest(tools::playtest::Opts),
    /// Compare the fixed views in pictures.toml with the stored pictures
    Compare {
        /// Only this picture
        name: Option<String>,
        /// Accept the current pictures as correct
        #[arg(long)]
        accept: bool,
    },
    /// Say what this computer can do, and write a report for somebody who looks for a mistake on it
    Doctor(doctor::Opts),
    /// Edit the text of a scene thing by thing: list, get, set, add, move, delete, split, … Answers with JSON
    Scene(tools::scene::Opts),
    /// Build the finished game into dist/
    Build(tools::BuildOpts),
    /// Render the sound of a scene to a WAV file and a picture, or look at a sound file. No graphics card needed
    Listen(tools::Listen),
    /// Translate the game: export, import and check the texts of all languages
    #[command(subcommand)]
    Text(tools::text::Cmd),
    /// Packages: folders with parts, scripts and models that several games use
    #[command(subcommand)]
    Package(tools::package::Cmd),
    /// Look into the pack files (.skp) of a finished game
    #[command(subcommand)]
    Pack(tools::pack::Cmd),
    /// Speak a text with a simple synthetic voice, as a placeholder for a recording
    Voice(tools::VoiceOpts),
    /// Show which sounds were recognised in a recording from speech/, and when
    Lips {
        /// Name of the recording without its ending
        name: String,
    },
    /// Read the reference. Without a topic: getting-started. 'skald docs topics' lists all,
    /// other words are searched for
    Docs { topic: Vec<String> },
    /// Running examples of every engine feature with files, keys, picture and cost. Without a name: list them
    Recipe {
        /// Name of the example, or a key or function it uses
        topic: Option<String>,
        /// Take the pictures and measure the cost on this computer, into cache/recipes/
        #[arg(long)]
        measure: bool,
    },
    /// Surfaces in stock, made from rules: brick, asphalt, rust, leather, … Write one into the game as a material
    #[command(subcommand)]
    Material(tools::material::Cmd),
    /// Run a server without graphics and sound. Others join with 'skald play --join ADDRESS'
    Host(net::HostOpts),
    /// Playing together: try a bad line, look for games, make tickets
    #[command(subcommand)]
    Net(net::Cmd),
    /// Keep a list of open games, for games whose net.toml names this computer as its directory
    Directory(net::DirectoryOpts),
    /// Tools for agents over the Model Context Protocol
    Mcp,
    #[command(external_subcommand)]
    Live(Vec<String>),
}

#[derive(clap::Args)]
struct Win {
    /// Scene, default is the start scene of the game
    #[arg(long)]
    scene: Option<String>,
    /// Full screen instead of a window
    #[arg(long)]
    fullscreen: bool,
    /// Size of the picture in pixels
    /// [default: 1920x1080]
    #[arg(long, value_parser = values::size)]
    size: Option<[u32; 2]>,
    /// Do not bind the frame rate to the screen
    #[arg(long)]
    no_vsync: bool,
    /// No sound
    #[arg(long)]
    mute: bool,
    /// Measure for this many seconds, print frame rate and frame times as JSON, then quit
    #[arg(long, value_name = "SECONDS")]
    bench: Option<f32>,
    /// Let a bot from bots/ play
    #[arg(long)]
    bot: Option<String>,
    /// One setting of the player, for example graphics.upscaler=fsr. May be repeated. The saved settings are then
    /// neither read nor written
    #[arg(long, value_name = "KEY=VALUE")]
    set: Vec<String>,
    #[command(flatten)]
    link: Link,
}

pub fn run() -> Result<()> {
    let c = Cli::parse();
    // Nachschlagen geht auch außerhalb eines Projekts
    if let Cmd::Docs { topic } = &c.cmd {
        print!("{}", tools::docs(Some(topic.join(" ")).filter(|t| !t.is_empty()).as_deref())?);
        return Ok(());
    }
    if let Cmd::Pack(p) = &c.cmd {
        return tools::pack::run(p);
    }
    if let Cmd::Directory(o) = &c.cmd {
        return net::directory(o);
    }
    let root = boot::root()?;
    let game = c.game.unwrap_or_else(|| boot::game(&root));
    let (game, validate) = (game.as_str(), c.validate);
    match c.cmd {
        Cmd::New { name, kind } => new::create(&root, &name, &kind),
        Cmd::Import(o) => import::run(&root, game, &o),
        Cmd::Motions(o) => tools::motions::run(&root, game, &o),
        Cmd::Play(w) => open(&root, game, validate, w, false),
        Cmd::Dev { win, headless: false } => open(&root, game, validate, win, true),
        Cmd::Dev { win, .. } => {
            let size = win.size.unwrap_or([1920, 1080]);
            dev::headless(&root, game, win.scene.as_deref(), size, validate, &win.link)
        }
        Cmd::Edit(o) => editor::run(&root, game, validate, o),
        Cmd::Shot(s) => shot::run(&root, game, validate, &s),
        Cmd::Film(s) => film::run(&root, game, validate, &s),
        Cmd::Upscale(o) => upscale::run(&root, game, validate, &o),
        Cmd::Check => check(&root, game),
        Cmd::Test { bot, jobs } => test(&root, game, bot.as_deref(), jobs),
        Cmd::Playtest(o) => {
            let r = tools::playtest::playtest(&root, game, &o)?;
            println!("{}", client::pretty(&r));
            let n = tools::playtest::bad(&r);
            ensure!(n == 0, "{n} finding{} must be fixed", if n == 1 { "" } else { "s" });
            Ok(())
        }
        Cmd::Compare { name, accept } => {
            let good = tools::compare(&root, game, accept, name.as_deref(), validate)?;
            ensure!(good, "Pictures differ. If that is intended: skald compare --accept");
            Ok(())
        }
        Cmd::Listen(o) => tools::listen(&root, game, &o),
        Cmd::Doctor(o) => doctor::run(&root, game, validate, &o),
        Cmd::Scene(o) => {
            println!("{}", client::pretty(&tools::scene::run(&root, game, o)?));
            Ok(())
        }
        Cmd::Material(o) => {
            println!("{}", client::pretty(&tools::material::run(&root, game, &o)?));
            Ok(())
        }
        Cmd::Build(o) => tools::build(&root, game, o),
        Cmd::Text(t) => tools::text::run(&root, game, &t),
        Cmd::Package(p) => tools::package::run(&root, game, &p),
        Cmd::Host(o) => net::host(&root, game, &o),
        Cmd::Net(c) => net::run(&root, game, c),
        Cmd::Docs { .. } | Cmd::Pack(_) | Cmd::Directory(_) => Ok(()),
        Cmd::Voice(o) => tools::voice(&root, game, &o),
        Cmd::Lips { name } => tools::lips(&root, game, &name),
        Cmd::Recipe { topic, measure: true } => tools::recipe::measure(&root, topic.as_deref()),
        Cmd::Recipe { topic, .. } => {
            print!("{}", tools::recipe::recipe(&root, topic.as_deref())?);
            Ok(())
        }
        Cmd::Mcp => mcp::serve(&root, game),
        Cmd::Live(w) => client::call(&root, &w),
    }
}
/// Spiel im Fenster, `dev`: mit Nachladen und Befehlen
fn open(root: &Path, game: &str, validate: bool, w: Win, dev: bool) -> Result<()> {
    window::run(window::Opts {
        root: root.into(),
        game: game.into(),
        scene: w.scene.or_else(|| tools::bot_scene(root, game, w.bot.as_deref()?)),
        validate,
        mode: if w.fullscreen { Some("borderless") } else { w.size.map(|_| "window") },
        size: w.size.unwrap_or([1920, 1080]),
        vsync: !w.no_vsync,
        // Ein Messlauf fasst den Spielstand nicht an
        save: Some(window::save_path(root, game, dev)).filter(|_| w.bench.is_none()),
        prefs: Some(window::prefs_path(root, game, dev)).filter(|_| w.bench.is_none() && w.set.is_empty()),
        dev,
        mute: w.mute,
        bench: w.bench,
        hitches: true,
        bot: w.bot,
        set: w.set,
        link: w.link,
    })
}
fn check(root: &Path, game: &str) -> Result<()> {
    let e = tools::check(root, game)?;
    tools::long_files(root, game)?.iter().for_each(|h| println!("{h}"));
    e.iter().for_each(|e| println!("{e}"));
    ensure!(e.is_empty(), "{} error{} found", e.len(), if e.len() == 1 { "" } else { "s" });
    println!("Everything is fine");
    Ok(())
}
fn test(root: &Path, game: &str, bot: Option<&str>, jobs: usize) -> Result<()> {
    let r = tools::test(root, game, bot, jobs)?;
    r.iter().for_each(|r| println!("{}", r.line()));
    let bad = r.iter().filter(|r| !r.ok).count();
    ensure!(bad == 0, "{bad} of {} bots failed", r.len());
    Ok(())
}
