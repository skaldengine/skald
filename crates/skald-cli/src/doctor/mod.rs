mod html;
mod ill;
mod pulse;
mod scrub;
pub mod shoot;
mod trial;

use crate::{boot, crash, hitch};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_gpu::{CardInfo, EXTRAS, Usual, cards};
use std::path::{Path, PathBuf};

#[derive(Clone, Default)]
#[cfg_attr(feature = "dev", derive(clap::Args))]
pub struct Opts {
    #[cfg_attr(
        feature = "dev",
        arg(
            long,
            help = "Render the fixed views of the game and write everything into one HTML file that you can send to somebody"
        )
    )]
    pub report: bool,
    #[cfg_attr(
        feature = "dev",
        arg(
            long,
            value_name = "FILE",
            num_args = 0..=1,
            default_missing_value = "skald-card.toml",
            conflicts_with = "report",
            help = "Write everything the graphics card can do into this file, default skald-card.toml. Needs no game"
        )
    )]
    pub card: Option<PathBuf>,
    #[cfg_attr(
        feature = "dev",
        arg(
            long = "try",
            conflicts_with_all = ["report", "card"],
            help = "Skald ends when it starts? Try every step of the graphics driver, write skald-try.txt"
        )
    )]
    pub tries: bool,
    #[cfg_attr(
        feature = "dev",
        arg(long, hide = true, value_name = "STEP", help = "Used by --try itself: do one step")
    )]
    pub try_step: Option<String>,
    #[cfg_attr(
        feature = "dev",
        arg(short, long, requires = "report", help = "Where to write the report, default skald-report.html")
    )]
    pub out: Option<PathBuf>,
    #[cfg_attr(feature = "dev", arg(long, default_value_t = 10, help = "Pictures in the report"))]
    pub pictures: usize,
    #[cfg_attr(
        feature = "dev",
        arg(long, hide = true, help = "Used by --report itself: render the views into this folder")
    )]
    pub shoot: Option<PathBuf>,
}

pub fn run(root: &Workspace, game: &str, validate: bool, o: &Opts) -> Result<()> {
    if let Some(dir) = &o.shoot {
        return shoot::run(root, game, validate, dir, o.pictures);
    }
    if let Some(out) = &o.card {
        return describe(out);
    }
    if o.tries || o.try_step.is_some() {
        return attempt(root, validate, o.try_step.as_deref());
    }
    let mut v = facts(root)?;
    if !o.report {
        println!("{v:#}");
        return Ok(());
    }
    let notes = boot::notes_dir(root);
    let out = place(o.out.as_deref(), &notes)?;
    println!("Rendering {} views of '{game}' several times, this takes a few minutes …", o.pictures);
    let trials = trial::all(root, &notes.join("doctor"), game, o.pictures, v["validation_layer"] == json!(true))?;
    v["game"] = json!(game);
    v["trials"] = trials.iter().map(|t| t.facts.clone()).collect();
    v["last_crash"] = last_crash(&notes);
    v["hitches"] = last_hitches(&notes);
    let page = html::page(&v, &trials)?;
    std::fs::write(&out, page).with_context(|| format!("could not write {}", out.display()))?;
    println!("Written: {}", std::path::absolute(&out)?.display());
    println!("Nothing was sent. Open the file in a browser to see what is in it, then send it yourself.");
    Ok(())
}

fn describe(out: &Path) -> Result<()> {
    let text = scrub::scrub(&skald_gpu::card_file()?);
    std::fs::write(out, text).with_context(|| format!("could not write {}", out.display()))?;
    println!("Written: {}", std::path::absolute(out)?.display());
    println!("Nothing was sent. The file only describes the graphics card.");
    Ok(())
}

fn attempt(root: &Workspace, validate: bool, step: Option<&str>) -> Result<()> {
    if let Some(words) = step {
        if validate {
            boot::find_layer(root);
        }
        let p = boot::shaders(root);
        let shaders = if p.ready.is_dir() { p.ready } else { p.spirv };
        std::process::exit(skald_gpu::trial::step(words, &shaders, validate));
    }
    let exe = std::env::current_exe()?;
    let call = |words: &str| {
        let mut c = std::process::Command::new(&exe);
        c.args(validate.then_some("--validate")).args(["doctor", "--try-step", words]);
        c
    };
    let out = Path::new("skald-try.txt");
    skald_gpu::trial::all(&call, out, None)?;
    println!("Written: {}\nNothing was sent.", std::path::absolute(out)?.display());
    Ok(())
}

fn place(wish: Option<&Path>, notes: &Path) -> Result<PathBuf> {
    let works = |p: &Path| std::fs::OpenOptions::new().create(true).append(true).open(p).map(drop);
    if let Some(p) = wish {
        works(p).with_context(|| format!("could not write {}", p.display()))?;
        return Ok(p.into());
    }
    let here = PathBuf::from("skald-report.html");
    if works(&here).is_ok() {
        return Ok(here);
    }
    std::fs::create_dir_all(notes)?;
    Ok(notes.join(here))
}

pub fn facts(root: &Workspace) -> Result<Value> {
    let all = cards()?;
    let best = all.iter().find(|c| c.used);
    let layer = skald_gpu::has_validation(&root.engine("tools/vksdk/Bin"));
    let warnings = ill::warnings(&all, best);
    Ok(json!({
        "skald": env!("CARGO_PKG_VERSION"),
        "system": format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        "threads": std::thread::available_parallelism().map_or(0, |n| n.get()),
        "card": best.map(|c| c.name.clone()),
        "cards": all.iter().map(card).collect::<Vec<_>>(),
        "features": best.map(|_| features()).transpose()?,
        "validation_layer": layer,
        "shader_compiler": compiler(root),
        "warnings": warnings,
    }))
}
fn card(c: &CardInfo) -> Value {
    let limits: serde_json::Map<String, Value> = c.limits.iter().map(|(n, v)| (n.to_string(), json!(v))).collect();
    let formats: serde_json::Map<String, Value> = c.formats.iter().map(|(n, v)| (n.clone(), json!(v))).collect();
    json!({
        "name": c.name, "used": c.used, "kind": c.kind,
        "vendor": format!("{:#06x}", c.vendor), "device": format!("{:#06x}", c.device),
        "driver": c.driver, "vulkan": c.vulkan, "memory_mb": c.vram >> 20, "missing": c.lacks.all(),
        "missing_for_2d": c.lacks.base,
        "missing_by_part": { "solid": c.lacks.solid, "mesh": c.lacks.mesh, "rays": c.lacks.rays },
        "played_from": c.plays,
        "heaps": c.heaps.iter().map(heap).collect::<Vec<_>>(),
        "queues": c.queues.iter().map(|(n, t)| format!("{n} × {t}")).collect::<Vec<_>>(),
        "limits": limits, "extensions": c.extensions.len(), "formats": formats,
    })
}
fn heap((size, own): &(u64, bool)) -> String {
    format!("{} MB of the {}", size >> 20, if *own { "card" } else { "computer" })
}
fn features() -> Result<Value> {
    let has = skald_gpu::survey_extras()?;
    let row = |e: &skald_gpu::ExtraInfo| {
        let state = match (has.can(e.id), e.state) {
            (false, _) => "missing",
            (_, Usual::Planned) => "available, not used yet",
            (_, Usual::Off) if !has.on(e.id) => "available, off unless SKALD_WITH names it",
            _ if has.has(e.id) => "used",
            _ => "switched off by SKALD_WITHOUT",
        };
        json!({
            "name": e.name, "state": state, "for": e.used, "without_it": e.otherwise, "needs": e.needs,
        })
    };
    Ok(EXTRAS.iter().map(row).collect())
}
#[cfg(feature = "dev")]
fn compiler(root: &Workspace) -> Value {
    let v = std::process::Command::new(boot::slangc(root)).arg("-v").output();
    match v {
        Ok(o) => json!(format!("slangc {}", String::from_utf8_lossy(&[o.stdout, o.stderr].concat()).trim())),
        Err(_) => json!("missing: it belongs into tools/slang of the engine, or set SKALD_SLANGC to your own"),
    }
}
#[cfg(not(feature = "dev"))]
fn compiler(_: &Workspace) -> Value {
    json!("not needed, the shaders are compiled")
}
fn last_crash(notes: &Path) -> Value {
    let last = crash::folders(&notes.join("crash")).pop();
    last.and_then(|p| std::fs::read_to_string(p.join("crash.txt")).ok()).map_or(Value::Null, |t| json!(t))
}
fn last_hitches(notes: &Path) -> Value {
    hitch::list::list(notes, None).map_or(Value::Null, |mut v| {
        let mut all = v["hitches"].take();
        if let Some(l) = all.as_array_mut() {
            l.truncate(5);
            l.iter_mut().filter_map(|h| h.as_object_mut()).for_each(|h| drop(h.remove("folder")));
        }
        all
    })
}
