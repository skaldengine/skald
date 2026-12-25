//! `skald build`: fertiges Spiel zusammenstellen, Programm ohne Dev-Teile, dazu nur benutzte Dateien,
//! verpackt in eine oder mehrere Paketdateien.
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

use super::check;
use crate::boot;
use anyhow::{Context, Result, ensure};
use dist::{clear, report};
use items::Items;
use patch::Old;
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

/// Größer darf ein Programm unter Windows nicht sein
const EXE_LIMIT: u64 = 4_000_000_000;

#[derive(clap::Args)]
pub struct Opts {
    /// Output folder, default dist/<title>
    #[arg(long)]
    out: Option<PathBuf>,
    /// How to split the game into files: none, scenes, kinds, loose or single. Default: [build] in game.toml
    #[arg(long, value_name = "WAY")]
    split: Option<Split>,
    /// Cut pack files into parts of at most this size, for example 1900MB, or none
    #[arg(long, value_name = "SIZE")]
    max_size: Option<MaxSize>,
    /// Longest edge of the textures in the finished game, for example 2048, or 0 to leave them alone
    #[arg(long, value_name = "PIXELS")]
    textures: Option<Edge>,
    /// Write only what changed since this finished game, as patch<n>.skp to copy into its folder
    #[arg(long, value_name = "FOLDER", conflicts_with = "split")]
    patch: Option<PathBuf>,
    /// Build only a server without picture and sound, much smaller and without a graphics card. SYSTEM: linux, linux-arm,
    /// windows or here, which is the default. Goes to dist/<title> Server, for Linux with all that a rented server needs
    #[arg(long, value_name = "SYSTEM", num_args = 0..=1, default_missing_value = "here", conflicts_with = "patch")]
    server: Option<System>,
    /// With --server: this program instead of the one that comes with Skald, for example one you compiled yourself
    #[arg(long, value_name = "FILE", requires = "server")]
    program: Option<PathBuf>,
}

pub fn build(root: &Workspace, game: &str, o: Opts) -> Result<()> {
    let t = Instant::now();
    ensure!(
        o.server.is_none() || files::exists(root.game(game).join("net.toml")),
        "'{game}' has no net.toml, so a server has nothing to do. See: skald docs networking"
    );
    // Fehlt das Programm, soll das niemand erst nach der Prüfung erfahren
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
    // Name und Symbol schreibt nur Windows, und nur in ein Programm für Windows
    let on = o.server.unwrap_or(System::HERE);
    let exe = served.map_or_else(|| program::player(&root.home), Ok)?;
    let exe = match on.os {
        "windows" => brand::brand(&exe, &root.join("cache/player"), &a.info, icon.as_deref())?,
        _ => exe,
    };
    // Gekürzte Dateien eines Servers, bis sie im Paket sind
    let bare = root.join("cache/server").join(game.trim_start_matches("../"));
    let served = o.server.is_some();
    let items = if served { Items::for_server(game, &mut a, &bare)? } else { seen(root, game, &mut a, o.textures)? };
    println!("{} files ready ({:.0} s). Writing …", items.len(), t.elapsed().as_secs_f32());

    let title = file_name(&a.info.title).unwrap_or(game.into()) + if o.server.is_some() { " Server" } else { "" };
    let name = old.as_ref().map_or(title.clone(), |p| format!("{title} patch{}", p.next));
    // Server für zwei Systeme liegen nebeneinander
    let other = if on == System::HERE { String::new() } else { format!(" {}", on.short()) };
    let dist = o.out.unwrap_or_else(|| root.join("dist").join(name + &other));
    // Auf einem gemieteten Server tippt man den Namen in ein Terminal
    let bare_name = o.server.is_some() && on.os == "linux";
    let program = if bare_name { kit::PROGRAM.into() } else { title + on.ending() };
    let limit = o.max_size.unwrap_or(a.info.build.max_size).0;
    if let (Some(old), Some(dir)) = (old, &o.patch) {
        ensure!(!same(dir, &dist), "The patch needs a folder of its own, choose another one with --out");
        clear(&dist, &program)?;
        folder(&dist)?;
        let [new, gone] = old.write(&dist, limit, &items)?;
        // Mit gleichem Inhalt braucht es das Programm nicht noch einmal
        let prog = std::fs::read(&exe)? != std::fs::read(dir.join(&program)).unwrap_or_default();
        if prog {
            copy_program(&exe, &dist.join(&program))?;
        }
        println!("{new} files changed, {gone} removed, program {}", if prog { "changed" } else { "unchanged" });
    } else {
        clear(&dist, &program)?;
        let server = o.server.is_some();
        let mut m = Manifest { game: game.into(), server, files: vec![program.clone()], ..Default::default() };
        // Einen Server lädt niemand stückweise herunter
        let way = o.split.unwrap_or(if server { Split::None } else { a.info.build.split });
        // Wer alles in einer Datei will, will auch nichts daneben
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
/// Szenen vergessen, die laut `game.toml` nicht mitkommen sollen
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
/// Was ein Server für Linux neben seinem Programm braucht: Name und Inhalt
fn beside(dist: &Path, m: &mut Manifest, all: Vec<(String, String)>) -> Result<()> {
    m.files.extend(all.iter().map(|f| f.0.clone()));
    folder(dist)?;
    // Bricht der Bau jetzt ab, weiß der nächste, was er löschen darf
    Manifest { building: true, ..m.clone() }.write(dist)?;
    for (name, text) in all {
        let to = dist.join(name);
        folder(to.parent().unwrap_or(dist))?;
        std::fs::write(&to, text).with_context(|| format!("could not write {}", to.display()))?;
    }
    Ok(())
}
/// Alles für ein Spiel mit Bild. Seine Shader und Texturen entstehen auf der Grafikkarte dieses Rechners
fn seen(root: &Workspace, game: &str, a: &mut Assets, top: Option<Edge>) -> Result<Vec<Item>> {
    let mut r = boot::renderer(&boot::gpu(None, false, root)?, root)?;
    for s in a.list("scenes", "toml") {
        r.ready_for(a.shaders(), SceneDesc::head(a, &s)?.is_flat(), false)?;
    }
    let mut items = Items::collect(root, game, a, &mut r)?;
    // Auch ein Spiel neben `games/` bekommt seinen Platz darin
    let small = root.join("cache/player/textures").join(game.trim_start_matches("../"));
    trim::trim(&mut items, &small, top.unwrap_or(a.info.build.textures))?;
    Ok(items)
}
/// `m` nennt das Spiel und sein Programm, die Pakete kommen hier dazu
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
    // Erst am Ende gilt der Ordner als fertig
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
        // Was daneben lag, war nur die Notiz, dass noch gebaut wird: Alles steckt im Programm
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
/// Der Ordner, in den das fertige Spiel kommt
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
/// Was von einer Webseite kommt, darf unter Linux nicht starten, bis man es erlaubt
fn copy_program(from: &Path, to: &Path) -> Result<()> {
    copy(from, to)?;
    #[cfg(unix)]
    std::fs::set_permissions(to, std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    Ok(())
}
fn same(a: &Path, b: &Path) -> bool {
    std::fs::canonicalize(a).is_ok_and(|a| std::fs::canonicalize(b).is_ok_and(|b| a == b))
}
/// Der Titel wird zum Dateinamen, manche Zeichen darf Windows dort nicht haben
fn file_name(title: &str) -> Option<String> {
    let t = title.replace(|c: char| c.is_control() || "<>:\"/\\|?*".contains(c), " ");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(t.trim_matches('.').to_string()).filter(|t| !t.is_empty())
}
