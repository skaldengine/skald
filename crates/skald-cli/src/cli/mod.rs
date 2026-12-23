//! Die Kommandozeile von `skald`: welche Unterbefehle es gibt und wer sie ausführt.
mod shot;
mod trial;
pub mod values;
mod win;

use crate::{boot, calm, client, dev, doctor, editor, film, import, mcp, net, new, place, tools, upscale};
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use skald_core::files::Workspace;
use win::{Win, open};

#[derive(Parser)]
#[command(
    name = "skald",
    version,
    about = "Skald: a game engine for 3D and 2D games of every kind, controlled entirely through text",
    after_help = "Commands for the running dev mode (look, change, variants, set, query, eval, state, perf, press, \
                  step, strip, rewind, …): skald docs commands"
)]
struct Cli {
    /// The game: its folder, or its name in a workspace. Default: the game you are in, else the only one here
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
    /// Create a new game in the folder <name>: small, playable, with a bot that plays it. See skald docs kinds-of-games
    #[command(after_help = format!("Kinds of games:\n{}", new::list()))]
    New {
        /// Name of the new game and its folder: a–z, digits, _ and -
        name: String,
        /// Which kind of game, see the list below
        #[arg(long, default_value = skald_start::DEFAULT)]
        kind: String,
    },
    /// Bring a model (.glb, .gltf, .vrm, .fbx, .obj) with materials, textures and skeleton into a game, or motions (also .bvh)
    Import(import::Opts),
    /// List recorded motions, or draw them as a sheet
    Motions(tools::motions::Opts),
    /// List cars, measure them on a test field, compare them. No graphics card needed
    #[command(subcommand)]
    Car(tools::car::Cmd),
    /// Show a race track as a map, check it, lay the terrain against it
    #[command(subcommand)]
    Track(tools::track::Cmd),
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
    /// Open the editor: the game in the middle, panels around it, writes the same text files. Outside of a game it
    /// begins with a window to create a project or to open one
    Edit(editor::Opts),
    /// Render a picture without a window and without a running dev mode
    Shot(shot::Shot),
    /// Render a film without a window: every frame in full quality, evenly spaced in time
    Film(film::Film),
    /// Compare the upscalers on a moving scene: sharpness, flicker and time per mode, with pictures
    Upscale(upscale::Opts),
    /// Measure how calm the picture is while the camera moves along the paths of calm.toml, and what disturbs it
    Calm(calm::Opts),
    /// Check all files, no graphics card needed
    Check {
        /// Name every missing model and texture set, not only the first five
        #[arg(long)]
        all: bool,
    },
    /// Let the bots in bots/ play the game, no graphics card needed
    Test {
        /// Only this bot
        bot: Option<String>,
        /// At most this many at the same time. Without it as many as there are cores and free memory for
        #[arg(long)]
        jobs: Option<usize>,
    },
    /// Let bots fight each other and count who wins with what, no graphics card needed
    Balance(tools::balance::Opts),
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
    /// Look at the landscapes in lands/, or start one from a sentence: describe, map, at, section, flat, sketch
    Land(tools::land::Opts),
    /// Simulations without graphics: run years, try values, measure. Also asks the running dev mode
    #[command(subcommand)]
    Sim(tools::sim::Cmd),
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
        /// Write a shader of the list into shaders/ of the game, for example 'skald recipe hologram --save'
        #[arg(long, requires = "topic", conflicts_with = "measure")]
        save: bool,
    },
    /// Whole games to look at, how large they are and where to get them
    Example,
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
    /// Compile all shaders of the engine, no graphics card needed. For scripts/pack_engine.py
    #[command(hide = true)]
    Shaders {
        /// Folder for the result
        out: std::path::PathBuf,
    },
    /// Tools for agents over the Model Context Protocol
    Mcp,
    #[command(external_subcommand)]
    Live(Vec<String>),
}

pub fn run() -> Result<()> {
    // Doppelt angeklickt: der Editor mit seinen Projekten, ohne die Konsole
    if editor::double_clicked() {
        return editor::start(None, &[]);
    }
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
    let (home, at) = (boot::home()?, std::env::current_dir()?);
    if let Cmd::New { name, kind } = &c.cmd {
        return new::create(&at, name, kind);
    }
    let named = c.game.as_deref();
    match &c.cmd {
        Cmd::Recipe { topic, measure: false, save: false } => {
            print!("{}", tools::recipe::recipe(&home, topic.as_deref())?);
            return Ok(());
        }
        Cmd::Shaders { out } => {
            let p = boot::shaders(&Workspace::shared(&home, &at));
            let n = skald_gpu::ShaderPaths { ready: out.clone(), spirv: out.clone(), ..p }.compile_all()?;
            println!("{n} shaders are in {}", out.display());
            return Ok(());
        }
        Cmd::Example => {
            print!("{}", tools::example(&home)?);
            return Ok(());
        }
        Cmd::Recipe { topic, measure: true, .. } => return tools::recipe::measure(&home, topic.as_deref()),
        Cmd::Doctor(o) if !o.report && o.shoot.is_none() => {
            return doctor::run(&place::Place::or_none(home, &at, named), "", c.validate, o);
        }
        _ => {}
    }
    if let Cmd::Edit(o) = &c.cmd {
        let found = place::Place::find(home.clone(), &at, named).and_then(|p| Ok((p.root.clone(), p.game()?.into())));
        return editor::open(&home, found, named.is_some(), c.validate, o.clone());
    }
    let here = place::Place::find(home, &at, named)?;
    let root = here.root.clone();
    // Der laufende Dev-Modus weiß selbst, welches Spiel er zeigt
    if let Cmd::Live(w) = &c.cmd {
        return client::call(&root, here.game().ok(), w);
    }
    // Nur `add` braucht ein bestimmtes Spiel
    if let Cmd::Package(p) = &c.cmd {
        return tools::package::run(&here, p);
    }
    let (game, validate) = (here.game()?, c.validate);
    match c.cmd {
        Cmd::Import(o) => import::run(&root, game, &o),
        Cmd::Motions(o) => tools::motions::run(&root, game, &o),
        Cmd::Car(o) => {
            println!("{}", client::pretty(&tools::car::run(&root, game, &o)?));
            Ok(())
        }
        Cmd::Track(o) => {
            println!("{}", client::pretty(&tools::track::run(&root, game, &o)?));
            Ok(())
        }
        Cmd::Play(w) => open(&root, game, validate, w, false),
        Cmd::Dev { win, headless: false } => open(&root, game, validate, win, true),
        Cmd::Dev { win, .. } => {
            let size = win.size.unwrap_or([1920, 1080]);
            dev::headless(&root, game, win.scene.as_deref(), size, validate, &win.link)
        }
        Cmd::Shot(mut s) => {
            s.out = place::output(&root, s.out);
            shot::run(&root, game, validate, &s)
        }
        Cmd::Film(mut s) => {
            s.out = place::output(&root, s.out);
            film::run(&root, game, validate, &s)
        }
        Cmd::Upscale(mut o) => {
            o.out = place::output(&root, o.out);
            upscale::run(&root, game, validate, &o)
        }
        Cmd::Calm(mut o) => {
            o.out = place::output(&root, o.out);
            calm::run(&root, game, validate, &o)
        }
        Cmd::Check { all } => trial::check(&root, game, all),
        Cmd::Test { bot, jobs } => trial::test(&root, game, tools::TestOpts { bot: bot.as_deref(), jobs }),
        Cmd::Balance(o) => tools::balance::run(&root, game, &o),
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
        Cmd::Listen(mut o) => {
            o.out = place::output(&root, o.out);
            tools::listen(&root, game, &o)
        }
        Cmd::Doctor(o) => doctor::run(&root, game, validate, &o),
        Cmd::Scene(o) => {
            println!("{}", client::pretty(&tools::scene::run(&root, game, o)?));
            Ok(())
        }
        Cmd::Land(o) => {
            println!("{}", client::pretty(&tools::land::run(&root, game, o)?));
            Ok(())
        }
        Cmd::Sim(c) => tools::sim::run(&root, game, c),
        Cmd::Material(o) => {
            println!("{}", client::pretty(&tools::material::run(&root, game, &o)?));
            Ok(())
        }
        Cmd::Build(o) => tools::build(&root, game, o),
        Cmd::Text(t) => tools::text::run(&root, game, &t),
        Cmd::Host(o) => net::host(&root, game, &o),
        Cmd::Net(c) => net::run(&root, game, c),
        // Kamen oben schon dran
        Cmd::New { .. } | Cmd::Edit(_) | Cmd::Live(_) | Cmd::Docs { .. } | Cmd::Pack(_) | Cmd::Directory(_) => Ok(()),
        Cmd::Recipe { topic, .. } => {
            print!("{}", tools::recipe::save(&root, game, &topic.unwrap_or_default())?);
            Ok(())
        }
        Cmd::Example | Cmd::Shaders { .. } | Cmd::Package(_) => Ok(()),
        Cmd::Voice(o) => tools::voice(&root, game, &o),
        Cmd::Lips { name } => tools::lips(&root, game, &name),
        Cmd::Mcp => mcp::serve(&root, game),
    }
}
