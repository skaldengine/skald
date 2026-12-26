mod alone;
mod pages;
mod run;
mod shot;
pub mod tree;
mod trial;
pub mod values;
mod win;

use crate::{acts, boot, calm, client, dap, doctor, editor, film, import, mcp, net, new, place, tools, upscale};
use anyhow::Result;
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use skald_core::files::Workspace;
use win::Win;

#[derive(Parser)]
#[command(
    name = "skald",
    version,
    about = "Skald: a game engine for 3D and 2D games of every kind, controlled entirely through text",
    after_help = format!("Objects of a scene, 'skald object' explains the first of them:\n{}\n\
                  Commands for the running dev mode (look, change, variants, set, query, eval, state, perf, press, \
                  step, strip, rewind, …): skald docs commands\n\
                  Sounds and music from stock: skald sound list, skald sound new", acts::help::overview())
)]
struct Cli {
    #[arg(
        long,
        global = true,
        help = "The game: its folder, or its name in a workspace. Default: the game you are in, else the only one here"
    )]
    game: Option<String>,
    #[arg(
        long = "as",
        global = true,
        value_name = "NAME",
        help = "Who changes something, for the history of the editor. Agents set SKALD_AGENT once instead"
    )]
    _author: Option<String>,
    #[arg(long, help = "Turn on the Vulkan validation layer (slow, finds mistakes in the renderer)")]
    validate: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    #[command(after_help = format!("Kinds of games:\n{}", new::list()), about = "Create a new game in the folder <name>: small, playable, with a bot that plays it. See skald docs kinds-of-games")]
    New {
        #[arg(required_unless_present = "list", help = "Name of the new game and its folder: a–z, digits, _ and -")]
        name: Option<String>,
        #[arg(long, default_value = skald_start::DEFAULT, help = "Which kind of game, see the list below")]
        kind: String,
        #[arg(long, help = "List the kinds of games as JSON")]
        list: bool,
    },
    #[command(
        about = "Bring a model (.glb, .gltf, .vrm, .fbx, .usdz, .obj) with materials, textures and skeleton into a game, or motions (also .bvh)"
    )]
    Import(import::Opts),
    #[command(about = "Write the add-on for Blender: every save there brings the model into the game")]
    Blender(tools::blender::Opts),
    #[command(about = "Teach VS Code to stop scripts at a line and show their values: installs the extension")]
    Vscode(tools::vscode::Opts),
    #[command(about = "List recorded motions, or draw them as a sheet")]
    Motions(tools::motions::Opts),
    #[command(subcommand, about = "List cars, measure them on a test field, compare them. No graphics card needed")]
    Car(tools::car::Cmd),
    #[command(subcommand, about = "Show a race track as a map, check it, lay the terrain against it")]
    Track(tools::track::Cmd),
    #[command(
        about = "Say how a model would break: parts, materials, weight, what hangs in the air, what falls when a support goes. Without a name: everything in breakables.toml"
    )]
    Break(tools::breaks::Opts),
    #[command(about = "Play the game as players see it")]
    Play(win::Play),
    #[command(about = "Develop: every saved file appears in the running game at once")]
    Dev {
        #[command(flatten)]
        win: Win,
        #[arg(long, help = "Without a window: works only when a command arrives")]
        headless: bool,
        #[arg(long, requires = "headless", help = "Without a graphics card: it answers in words, not in pictures")]
        no_gpu: bool,
    },
    #[command(
        after_help = "Steps of a running editor or dev mode: skald edit undo, skald edit redo",
        about = "Open the editor: the game in the middle, panels around it, writes the same text files. Outside of a game it begins with a window to create a project or to open one"
    )]
    Edit(editor::Opts),
    #[command(about = "Render a picture without a window and without a running dev mode")]
    Shot(shot::Shot),
    #[command(about = "Render a film without a window: every frame in full quality, evenly spaced in time")]
    Film(film::Film),
    #[command(about = "Compare the upscalers on a moving scene: sharpness, flicker and time per mode, with pictures")]
    Upscale(upscale::Opts),
    #[command(
        about = "Measure how calm the picture is while the camera moves along the paths of calm.toml, and what disturbs it"
    )]
    Calm(calm::Opts),
    #[command(about = "Check all files, no graphics card needed")]
    Check {
        #[arg(long, help = "Name every missing model and texture set, not only the first five")]
        all: bool,
    },
    #[command(about = "Let the bots in bots/ play the game, no graphics card needed")]
    Test(trial::Opts),
    #[command(about = "Let bots fight each other and count who wins with what, no graphics card needed")]
    Balance(tools::balance::Opts),
    #[command(
        about = "Let players of different styles wander through the game and report what goes wrong, with recordings and maps"
    )]
    Playtest(tools::playtest::Opts),
    #[command(about = "Compare the fixed views in pictures.toml with the stored pictures")]
    Compare {
        #[arg(help = "Only this picture, or several with commas")]
        name: Option<String>,
        #[arg(long, help = "Accept the current pictures as correct")]
        accept: bool,
        #[arg(long, value_name = "FRAMES", conflicts_with = "accept", value_parser = clap::value_parser!(u32).range(1..), help = "Compare with the average of so many frames instead, to see what the denoiser gets wrong. 1000 is a good start")]
        reference: Option<u32>,
    },
    #[command(about = "Say what this computer can do, and write a report for somebody who looks for a mistake on it")]
    Doctor(doctor::Opts),
    #[command(
        after_help = "Everything made of [[object]] is changed with 'skald object'. Files of one scene: \
                            skald scene list NAME, skald scene format NAME, skald scene split NAME",
        about = "Edit the text of a scene thing by thing: list, get, set, add, move, delete, split, … Answers with JSON"
    )]
    Scene(tools::scene::Opts),
    #[command(about = "Merge two versions of a scene object by object, for git: skald merge-file --install")]
    MergeFile(tools::merge::Opts),
    #[command(
        about = "Look at the landscapes in lands/, or start one from a sentence: describe, map, at, section, flat, sketch. Add one river or hill: skald land add"
    )]
    Land(tools::land::Opts),
    #[command(
        subcommand,
        about = "Simulations without graphics: run years, try values, measure. Also asks the running dev mode"
    )]
    Sim(tools::sim::Cmd),
    #[command(
        about = "Bring a game of an older Skald up to this one: scenes, prefabs and scripts. Keeps the old files in cache/upgrade/"
    )]
    Upgrade(tools::upgrade::Opts),
    #[command(about = "Write types/skald.d.luau: the names of the engine and of your components, for your editor")]
    Types,
    #[command(about = "Build the finished game into dist/")]
    Build(tools::BuildOpts),
    #[command(
        about = "Render the sound of a scene to a WAV file and a picture, or look at a sound file. No graphics card needed"
    )]
    Listen(tools::Listen),
    #[command(subcommand, about = "Translate the game: export, import and check the texts of all languages")]
    Text(tools::text::Cmd),
    #[command(subcommand, about = "Packages: folders with parts, scripts and models that several games use")]
    Package(tools::package::Cmd),
    #[command(
        subcommand,
        about = "Models, surfaces and skies from Poly Haven, free for every use: search them, take them into the game"
    )]
    Assets(tools::assets::Cmd),
    #[command(subcommand, about = "Look into the pack files (.skp) of a finished game")]
    Pack(tools::pack::Cmd),
    #[command(about = "Speak a text with a simple synthetic voice, as a placeholder for a recording")]
    Voice(tools::VoiceOpts),
    #[command(about = "Show which sounds were recognised in a recording from speech/, and when")]
    Lips {
        #[arg(help = "Name of the recording without its ending")]
        name: String,
    },
    #[command(
        about = "Read the reference. Without a topic: getting-started. 'skald docs topics' lists all, other words are searched for"
    )]
    Docs { topic: Vec<String> },
    #[command(
        about = "Running examples of every engine feature with files, keys, picture and cost. Without a name: list them"
    )]
    Recipe {
        #[arg(help = "Name of the example, or a key or function it uses")]
        topic: Option<String>,
        #[arg(long, help = "Take the pictures and measure the cost on this computer, into cache/recipes/")]
        measure: bool,
        #[arg(
            long,
            requires = "topic",
            conflicts_with = "measure",
            help = "Write a shader of the list into shaders/ of the game, for example 'skald recipe hologram --save'"
        )]
        save: bool,
    },
    #[command(about = "Whole games to look at, how large they are and where to get them")]
    Example,
    #[command(
        subcommand,
        about = "Surfaces in stock, made from rules: brick, asphalt, rust, leather, … Write one into the game as a material"
    )]
    Material(tools::material::Cmd),
    #[command(
        subcommand,
        about = "Effects in stock: explosions, fire, water, dust, … Write one into the game in another color or size"
    )]
    Effect(tools::effect::Cmd),
    #[command(
        subcommand,
        about = "Models in stock, made from rules: crate, fence, arch, tree, hut, … Write one into the game with a body to collide with, its lights and its materials"
    )]
    Model(tools::model::Cmd),
    #[command(about = "Run a server without graphics and sound. Others join with 'skald play --join ADDRESS'")]
    Host(net::Host),
    #[command(subcommand, about = "Playing together: try a bad line, look for games, make tickets")]
    Net(net::Cmd),
    #[command(about = "Keep a list of open games, for games whose net.toml names this computer as its directory")]
    Directory(net::Directory),
    #[command(
        hide = true,
        about = "Compile all shaders of the engine, no graphics card needed. For scripts/pack_engine.py"
    )]
    Shaders {
        #[arg(help = "Folder for the result")]
        out: std::path::PathBuf,
    },
    #[command(about = "Tools for agents over the Model Context Protocol")]
    Mcp,
    #[command(external_subcommand)]
    Live(Vec<String>),
}

pub fn run() -> Result<()> {
    if editor::double_clicked() {
        return editor::start(None, &[]);
    }
    if let Some(done) = acts::from_line() {
        return done;
    }
    let found = Cli::command().get_matches_from(acts::voice::words());
    let c = Cli::from_arg_matches(&found).unwrap_or_else(|e| e.exit());
    if let Cmd::Docs { topic } = &c.cmd {
        let topic = Some(topic.join(" ")).filter(|t| !t.is_empty());
        print!("{}", tools::docs(topic.as_deref(), &pages::brought(c.game.as_deref()))?);
        return Ok(());
    }
    if let Some(done) = alone::run(&c.cmd) {
        return done;
    }
    let (home, at) = (boot::home()?, std::env::current_dir()?);
    if let Cmd::New { name, kind, list } = &c.cmd {
        if let Some(name) = name.as_deref().filter(|_| !list) {
            return new::create(&home, &at, name, kind);
        }
        println!("{}", client::pretty(&new::kinds()));
        return Ok(());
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
        Cmd::Mcp => return mcp::serve(&home, &at, named),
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
    if let Some(answer) = acts::gate::held(&here, &tree::said(&found))? {
        client::say(&answer);
        return Ok(());
    }
    if let Cmd::Live(w) = &c.cmd {
        if tools::sound::wants(w) {
            return tools::sound::run(&here, w);
        }
        if w.len() == 1 && w[0] == "debug" {
            return dap::run(&here.root, here.game()?);
        }
        return client::call(&here.root, here.game().ok(), w);
    }
    if let Cmd::Package(p) = &c.cmd {
        return tools::package::run(&here, p);
    }
    let (root, game, validate) = (here.root.clone(), here.game()?, c.validate);
    run::run(c.cmd, &root, game, validate)
}
