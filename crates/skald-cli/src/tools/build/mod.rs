mod brand;
mod dist;
mod icon;
mod items;
pub mod kinds;
mod patch;
mod program;
mod shapes;
mod sound;
mod split;
mod system;
mod texts;
mod trim;
mod web;

pub use web::play;

use super::check;
use crate::{
    acts::permit::{self, Wish},
    boot,
};
use anyhow::{Context, Result, ensure};
use dist::{clear, report};
use items::Items;
use patch::Old;
use serde_json::Value;
use skald_core::files::Workspace;
use skald_core::{
    assets::{Assets, Edge, MaxSize, Split},
    files::{self, Item, MANIFEST, Manifest, Writer, seal},
    net::{PORT, Rules},
    scene::SceneDesc,
};
use skald_server::kit;
use std::{
    path::{Path, PathBuf},
    time::Instant,
};
use system::System;

const EXE_LIMIT: u64 = 4_000_000_000;

#[derive(clap::Args)]
pub struct Opts {
    #[arg(long, help = "Output folder, default dist/<title>")]
    out: Option<PathBuf>,
    #[arg(
        long,
        value_name = "WAY",
        help = "How to split the game into files: none, scenes, kinds, loose or single. Default: [build] in game.toml"
    )]
    split: Option<Split>,
    #[arg(
        long,
        value_name = "SIZE",
        help = "Cut pack files into parts of at most this size, for example 1900MB, or none"
    )]
    max_size: Option<MaxSize>,
    #[arg(
        long,
        value_name = "PIXELS",
        help = "Longest edge of the textures in the finished game, for example 2048, or 0 to leave them alone"
    )]
    textures: Option<Edge>,
    #[arg(
        long,
        value_name = "FOLDER",
        conflicts_with = "split",
        help = "Write only what changed since this finished game, as patch<n>.skp to copy into its folder"
    )]
    patch: Option<PathBuf>,
    #[arg(long, value_name = "SYSTEM", num_args = 0..=1, default_missing_value = "here", conflicts_with = "patch", help = "Build only a server without picture and sound, much smaller and without a graphics card. SYSTEM: linux, linux-arm, windows or here, which is the default. Goes to dist/<title> Server, for Linux with all that a rented server needs")]
    server: Option<System>,
    #[arg(
        long,
        value_name = "FILE",
        help = "With --server: this program instead of the one that comes with Skald, for example one you compiled yourself. With --web: the folder of a player for browsers"
    )]
    program: Option<PathBuf>,
    #[arg(
        long,
        conflicts_with_all = ["server", "patch", "split", "max_size", "textures"],
        help = "Build a page that plays the game in a browser, only for 2D games. Goes to dist/<title> web, and as one file to dist/<title> web.zip"
    )]
    web: bool,
}

pub fn may_build(root: &Workspace, game: &str, o: &Opts) -> Result<Option<Value>> {
    if !permit::is_needed(root, game) {
        return Ok(None);
    }
    let label = match (o.web, o.server.is_some(), o.patch.is_some()) {
        (true, ..) => "Build the page for browsers",
        (_, true, _) => "Build the server",
        (.., true) => "Build a patch",
        _ => "Build the finished game",
    };
    let to = o.out.as_ref().map_or("dist".into(), |out| out.display().to_string());
    let about = vec![format!("checks the whole game and writes it to {to}, which can take minutes")];
    permit::ask(root, Wish { label: label.into(), about, ..Wish::default() }, &[])
}
pub fn build(root: &Workspace, game: &str, o: Opts) -> Result<()> {
    ensure!(o.web || o.server.is_some() || o.program.is_none(), "--program belongs to --server or to --web");
    if o.web {
        return web::build(root, game, o.out, o.program.as_deref());
    }
    let t = Instant::now();
    ensure!(
        o.server.is_none() || files::exists(root.game(game).join("net.toml")),
        "'{game}' has no net.toml, so a server has nothing to do. See: skald docs networking"
    );
    let served = o.server.map(|on| program::server(&root.home, on, o.program.as_deref())).transpose()?;
    let old = o.patch.as_deref().map(Old::open).transpose()?;
    let err = check(root, game, true)?;
    ensure!(err.is_empty(), "Fix these errors first:\n{}", err.join("\n"));
    println!("Checked ({:.0} s).", t.elapsed().as_secs_f32());
    let mut a = Assets::open(root, game)?;
    let changes = a.packs.changes();
    ensure!(changes.is_empty(), "{}", changes.join("\n"));
    leave_out(&mut a)?;
    let own = &a.info.build.icon;
    let icon = if own.is_empty() { None } else { Some(icon::make(&a.game, own)?) };
    let on = o.server.unwrap_or(System::HERE);
    let exe = served.map_or_else(|| program::player(&root.home), Ok)?;
    let exe = match on.os {
        "windows" => brand::brand(&exe, &root.join("cache/player"), &a.info, icon.as_deref())?,
        _ => exe,
    };
    let bare = root.join("cache/server").join(game.trim_start_matches("../"));
    let served = o.server.is_some();
    let items = if served { Items::for_server(game, &mut a, &bare)? } else { seen(root, game, &mut a, o.textures)? };
    println!("{} files ready ({:.0} s). Writing …", items.len(), t.elapsed().as_secs_f32());

    let title = file_name(&a.info.title).unwrap_or(game.into()) + if o.server.is_some() { " Server" } else { "" };
    let name = old.as_ref().map_or(title.clone(), |p| format!("{title} patch{}", p.next));
    let other = if on == System::HERE { String::new() } else { format!(" {}", on.short()) };
    let dist = o.out.unwrap_or_else(|| root.join("dist").join(name + &other));
    let bare_name = o.server.is_some() && on.os == "linux";
    let program = if bare_name { kit::PROGRAM.into() } else { title + on.ending() };
    let limit = o.max_size.unwrap_or(a.info.build.max_size).0;
    if let (Some(old), Some(dir)) = (old, &o.patch) {
        ensure!(!same(dir, &dist), "The patch needs a folder of its own, choose another one with --out");
        clear(&dist, &program)?;
        folder(&dist)?;
        let [new, gone] = old.write(&dist, limit, &items)?;
        let prog = std::fs::read(&exe)? != std::fs::read(dir.join(&program)).unwrap_or_default();
        if prog {
            copy_program(&exe, &dist.join(&program))?;
        }
        println!("{new} files changed, {gone} removed, program {}", if prog { "changed" } else { "unchanged" });
    } else {
        clear(&dist, &program)?;
        let server = o.server.is_some();
        let mut m = Manifest { game: game.into(), server, files: vec![program.clone()], ..Default::default() };
        let way = o.split.unwrap_or(if server { Split::None } else { a.info.build.split });
        if bare_name && way != Split::Single {
            let port = Rules::load(&a)?.map_or(PORT, |r| r.desc.port);
            beside(&dist, &mut m, kit::files(&a.info.title, port))?;
        }
        write(&dist, &exe, &program, m, way, limit, split::split(&a, way, items)?)?;
    }
    if o.server.is_some() {
        std::fs::remove_dir_all(&bare).ok();
    }
    report(&dist, t);
    Ok(())
}
fn leave_out(a: &mut Assets) -> Result<()> {
    let (all, out) = (a.list("scenes", "toml"), a.info.build.leave_out.clone());
    for s in &out {
        ensure!(all.contains(s), "game.toml, [build] leave_out: there is no scene '{s}'. Scenes: {}", all.join(", "));
        ensure!(
            *s != a.info.start,
            "game.toml, [build] leave_out: the game starts with '{s}', so it has to come along"
        );
    }
    a.left_out = out;
    Ok(())
}
fn beside(dist: &Path, m: &mut Manifest, all: Vec<(String, String)>) -> Result<()> {
    m.files.extend(all.iter().map(|f| f.0.clone()));
    folder(dist)?;
    Manifest { building: true, ..m.clone() }.write(dist)?;
    for (name, text) in all {
        let to = dist.join(name);
        folder(to.parent().unwrap_or(dist))?;
        std::fs::write(&to, text).with_context(|| format!("could not write {}", to.display()))?;
    }
    Ok(())
}
fn seen(root: &Workspace, game: &str, a: &mut Assets, top: Option<Edge>) -> Result<Vec<Item>> {
    let mut r = boot::renderer(&boot::gpu(None, false, root)?, root)?;
    for s in a.list("scenes", "toml") {
        r.ready_for(a.shaders(), SceneDesc::head(a, &s)?.is_flat(), false)?;
    }
    let mut items = Items::collect(root, game, a, &mut r)?;
    let small = root.join("cache/player/textures").join(game.trim_start_matches("../"));
    trim::trim(&mut items, &small, top.unwrap_or(a.info.build.textures))?;
    Ok(items)
}
fn write(
    dist: &Path,
    exe: &Path,
    program: &str,
    mut m: Manifest,
    way: Split,
    limit: Option<u64>,
    groups: Vec<(String, Vec<Item>)>,
) -> Result<()> {
    folder(dist)?;
    let to = dist.join(program);
    Manifest { building: true, ..m.clone() }.write(dist)?;
    if way == Split::Single {
        copy_program(exe, &to)?;
        let base = std::fs::metadata(&to)?.len();
        let mut w = Writer::append(&to)?;
        fill(&mut w, &groups[0].1)?;
        w.finish()?;
        seal(&to, base, &m)?;
        let size = std::fs::metadata(&to)?.len();
        let most = limit.unwrap_or(EXE_LIMIT).min(EXE_LIMIT);
        std::fs::remove_file(dist.join(MANIFEST))?;
        if size > most {
            std::fs::remove_file(&to)?;
            anyhow::bail!("The game has {size} bytes, one program file may have {most}. Use --split scenes instead.");
        }
        return Ok(());
    }
    copy_program(exe, &to)?;
    for (name, items) in &groups {
        if way == Split::Loose {
            items.iter().try_for_each(|i| copy(&i.from, &dist.join(&i.path)))?;
            m.files.extend(items.iter().map(|i| i.path.clone()));
        } else {
            let mut w = Writer::new(dist, name, limit);
            fill(&mut w, items)?;
            m.packs.extend(w.finish()?);
        }
    }
    m.write(dist)
}
fn fill(w: &mut Writer, items: &[Item]) -> Result<()> {
    for i in items {
        w.add(&i.path, &std::fs::read(&i.from).with_context(|| format!("could not read {}", i.from.display()))?)?;
    }
    Ok(())
}
fn folder(dist: &Path) -> Result<()> {
    std::fs::create_dir_all(dist).with_context(|| {
        format!("The folder {} cannot be created. Choose one you may write into with --out", dist.display())
    })
}
fn copy(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to.parent().unwrap())?;
    std::fs::copy(from, to).with_context(|| format!("could not copy {} to {}", from.display(), to.display()))?;
    Ok(())
}
fn copy_program(from: &Path, to: &Path) -> Result<()> {
    copy(from, to)?;
    #[cfg(unix)]
    std::fs::set_permissions(to, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    Ok(())
}
fn same(a: &Path, b: &Path) -> bool {
    std::fs::canonicalize(a).is_ok_and(|a| std::fs::canonicalize(b).is_ok_and(|b| a == b))
}
fn file_name(title: &str) -> Option<String> {
    let t = title.replace(|c: char| c.is_control() || "<>:\"/\\|?*".contains(c), " ");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(t.trim_matches('.').to_string()).filter(|t| !t.is_empty())
}
