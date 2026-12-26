mod example;
mod line;
#[cfg(test)]
mod tests;

pub use line::{Opts, run};

use crate::{
    boot,
    tools::package::{self, Card},
};
use anyhow::{Context, Result, ensure};
use example::{Taken, Wanted};
use serde_json::{Value, json};
use skald_core::files::{self, Workspace};
use skald_editor::{packages::One, projects::examples::Online};
use skald_start::{KINDS, Kind, NewGame};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

type Fetch<'a> = &'a dyn Fn(&Workspace, &str, bool) -> Result<Vec<Card>>;

pub fn create(home: &Path, at: &Path, name: &str, kind: &str) -> Result<()> {
    let say = |text: &str| println!("{text}");
    make(home, at, [name, kind], &skald_start::assets, &|dir| fill(home, dir, &say, &package::fetch_for, &is_sure))
}
fn is_sure(what: &str) -> Result<bool> {
    if package::is_asked() {
        return package::says_yes(&format!("{what}Load?"));
    }
    println!("{what}");
    Ok(false)
}
fn make(
    home: &Path,
    at: &Path,
    [name, kind]: [&str; 2],
    assets: skald_start::Assets,
    needed: &dyn Fn(&Path) -> Result<()>,
) -> Result<()> {
    let kind = skald_start::kind(kind)?;
    let new = NewGame::at(at, name)?;
    println!("Creating {} ({}) …", new.dir.display(), kind.name);
    new.create_with(kind, assets)?;
    needed(&new.dir)?;
    done(home, &new, &kind.about, &kind.scene)
}
fn begin(home: &Path, at: &Path, name: Option<&str>, wanted: &Wanted) -> Result<()> {
    let say = |text: &str| println!("{text}");
    let Taken { new, about, scene } = example::take(&package::online(home)?, at, name, wanted, &say)?;
    fill(home, &new.dir, &say, &package::fetch_for, &is_sure)?;
    done(home, &new, &about, &scene)
}
fn done(home: &Path, new: &NewGame, about: &str, scene: &str) -> Result<()> {
    let exe = std::env::current_exe()?;
    let long = full(&exe, std::env::var_os("PATH").as_deref(), std::env::var_os("MSYSTEM").is_some());
    println!("Done: {}\n{}", about, new.next_steps(scene, long.as_deref().unwrap_or("skald")));
    if let Some(call) = long {
        println!("{}", path_note(&exe, &call));
    }
    if new.dir.starts_with(home) && !home.join(".git").exists() {
        println!(
            "The game is inside the folder of the engine. Move it to a folder of your own before you replace Skald."
        );
    }
    Ok(())
}
pub fn online() -> Online {
    Online {
        look: |pictures| example::look(&boot::home()?, pictures),
        fetch: |at, name, what, say| example::fetch(&boot::home()?, at, name, what, say),
    }
}
fn needs(game: &str) -> Result<Vec<String>> {
    let game: toml::Table = toml::from_str(game)?;
    let packages = game.get("packages").and_then(|p| p.as_table());
    Ok(packages.map_or(vec![], |all| all.keys().cloned().collect()))
}
fn alone(kind: &Kind) -> bool {
    let game = kind.files.iter().find(|f| f.0 == "game.toml").and_then(|f| std::str::from_utf8(f.1).ok());
    game.is_some_and(|text| needs(text).is_ok_and(|n| n.is_empty()))
}
pub fn complete(dir: &Path, yes: bool, say: &dyn Fn(&str)) -> Result<Vec<One>> {
    let asks = load(&boot::home()?, dir, yes, say, &package::fetch_for)?;
    Ok(serde_json::from_value(json!(asks))?)
}
fn fill(home: &Path, dir: &Path, say: &dyn Fn(&str), fetch: Fetch, sure: &dyn Fn(&str) -> Result<bool>) -> Result<()> {
    let mut asks = load(home, dir, false, say, fetch)?;
    if !asks.is_empty() && sure(&package::cards(&asks))? {
        asks = load(home, dir, true, say, fetch)?;
    }
    ensure!(
        asks.is_empty(),
        "The game is in {}, but it cannot start yet: it needs {}, and nothing was loaded because not all of it is \
         made by Skald. If you trust what is shown above, run 'skald package fetch --yes' in that folder",
        dir.display(),
        asks.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")
    );
    Ok(())
}
fn load(home: &Path, dir: &Path, yes: bool, say: &dyn Fn(&str), fetch: Fetch) -> Result<Vec<Card>> {
    let needs = needs(&files::read_to_string(dir.join("game.toml"))?)?.join(", ");
    if needs.is_empty() {
        return Ok(vec![]);
    }
    say(&format!("Loading what it needs: {needs} …"));
    let (root, name) = Workspace::of(home, dir);
    fetch(&root, &name, yes).with_context(|| {
        let kinds: Vec<_> = KINDS.iter().filter(|k| alone(k)).map(|k| k.name).collect();
        format!(
            "The game is in {}, but it cannot start yet: it needs {needs}, which could not be loaded. With a \
             connection to the internet, run 'skald package fetch' in that folder. These kinds need no connection: {}",
            dir.display(),
            kinds.join(", ")
        )
    })
}
fn kinds(home: &Path) -> Value {
    let (mut all, mut more) = (built_in(), example::listed(package::online(home)));
    ["examples", "warnings"].into_iter().for_each(|key| all[key] = more[key].take());
    all
}
fn built_in() -> Value {
    let one = |k: &Kind| json!({"name": k.name, "title": k.title, "about": k.about});
    json!({"default": skald_start::DEFAULT, "kinds": KINDS.iter().map(one).collect::<Vec<_>>()})
}
pub const EXAMPLES: &str = "\
Examples, whole games to look at and to change, are loaded from the internet:
  skald new mygame --example puzzle
  skald new --list                     which ones there are";
pub fn list() -> String {
    KINDS.iter().map(|k| format!("  {:12} {}\n", k.name, k.about)).collect()
}

fn full(exe: &Path, path: Option<&OsStr>, bash: bool) -> Option<String> {
    let name = format!("skald{}", std::env::consts::EXE_SUFFIX);
    let mut all = path.into_iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()).map(|d| d.join(&name));
    let real = |p: &Path| p.canonicalize().ok();
    if all.find(|f| f.is_file()).is_some_and(|f| real(&f).is_some() && real(&f) == real(exe)) {
        return None;
    }
    let mut t = exe.display().to_string();
    if bash {
        t = t.replace('\\', "/");
    }
    let plain = t.chars().all(|c| c.is_alphanumeric() || r"\/:._-".contains(c));
    Some(if plain { t } else { format!("\"{t}\"") })
}
fn path_note(exe: &Path, call: &str) -> String {
    let dir = exe.parent().map_or(PathBuf::new(), Into::into);
    let how = if cfg!(windows) { " (Start menu: Edit environment variables for your account)" } else { "" };
    let quoted = if cfg!(windows) && call.starts_with('"') {
        format!("\nIn PowerShell, a path in quotes needs & in front of it: & {call} play")
    } else {
        String::new()
    };
    format!(
        "To write only skald instead of the whole path, add {} to your PATH{how} and open a new terminal.{quoted}",
        dir.display()
    )
}

#[cfg(test)]
mod kinds_tests {
    use super::*;
    use crate::tools::{TestOpts, check, hints, test};
    use skald_core::{anim::Rig, assets::Assets};
    use skald_start::Once;
    use std::collections::HashSet;

    #[test]
    fn every_kind_can_be_created() {
        let at = std::env::temp_dir().join(format!("skald Größe {}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        let home = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let (once, mut puppets) = (Once::default(), HashSet::new());
        for k in KINDS.iter() {
            make(home, &at, [k.name; 2], &|dir, k| once.assets(dir, k), &|_| Ok(())).unwrap();
            let dir = at.join(k.name);
            let name = format!("../{}", dir.display());
            Assets::open(&Workspace::flat(home), &name).unwrap_or_else(|e| panic!("{}: {e:#}", k.name));
            assert!(dir.join("AGENTS.md").is_file());
            let puppet = dir.join("models/wanderer.skraw");
            if puppet.exists() && puppets.insert(std::fs::read(&puppet).unwrap()) {
                let m = skald_asset::RawMesh::load(&puppet).unwrap().cook(&[], &[]).unwrap();
                Rig::new(&m.info.bones).unwrap();
            }
        }
        assert!(create(home, &at, "empty", "empty").is_err());
        std::fs::remove_dir_all(at).ok();
    }
    #[test]
    fn a_new_game_of_objects_is_right_and_played_to_the_end_by_its_bot() {
        let at = std::env::temp_dir().join(format!("skald-new-objects-{}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        let home = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let text = |k: &Kind, end: &str| {
            let files = k.files.iter().filter(|f| f.0.ends_with(end));
            files.map(|f| String::from_utf8_lossy(f.1).into_owned()).collect::<String>()
        };
        let new: Vec<&Kind> = KINDS.iter().filter(|k| text(k, "game.toml").contains("format = 2")).collect();
        assert!(!new.is_empty());
        for k in new {
            for old in ["entity", "light", "prefab", "vehicle"] {
                assert!(!text(k, ".toml").contains(&format!("[[{old}]]")), "{} still has a [[{old}]]", k.name);
            }
            create(home, &at, k.name, k.name).unwrap();
            let (root, game) = Workspace::of(home, &at.join(k.name));
            assert_eq!(check(&root, &game, true).unwrap(), Vec::<String>::new(), "{}", k.name);
            assert!(!hints(&root, &game).unwrap().iter().any(|h| h.contains("skald upgrade")), "{}", k.name);
            let bots = test(&root, &game, TestOpts { jobs: Some(1), ..Default::default() }, |_| {}).unwrap();
            assert!(!bots.is_empty(), "{} has no bot", k.name);
            bots.iter().for_each(|b| assert!(b.ok, "{}: {}", k.name, b.line()));
        }
        std::fs::remove_dir_all(at).ok();
    }
    #[test]
    fn a_game_that_needs_packages_loads_them_or_says_how() {
        let d = std::env::temp_dir().join(format!("skald-needs-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let game = |text: &str| std::fs::write(d.join("game.toml"), text).unwrap();
        game("title = \"T\"");
        let on = |fetch: Fetch, sure: &dyn Fn(&str) -> Result<bool>| fill(&d, &d, &|_| {}, fetch, sure);
        on(&|_, _, _| panic!("it needs nothing"), &|_| panic!("nothing to ask")).unwrap();
        game("title = \"T\"\n[packages]\nplatformer = \"0.1\"\n");
        let there = |root: &Workspace, name: &str, _: bool| -> Result<Vec<Card>> {
            assert!(root.game(name).join("game.toml").is_file());
            Ok(vec![])
        };
        on(&there, &|_| panic!("nothing to ask")).unwrap();
        let e = format!("{:#}", on(&|_, _, _| anyhow::bail!("no network"), &|_| Ok(true)).unwrap_err());
        assert!(e.contains("it needs platformer") && e.contains("skald package fetch"), "{e}");
        assert!(e.contains("empty") && e.ends_with("no network"), "{e}");
        let card = json!({
            "name": "lamps", "version": "1.0.0", "by": "mira", "official": false, "from": "skald", "brings": {},
            "bytes": 900, "licence": "MIT",
        });
        let asks = |_: &Workspace, _: &str, yes: bool| -> Result<Vec<Card>> {
            Ok(if yes { vec![] } else { vec![serde_json::from_value(card.clone())?] })
        };
        on(&asks, &|shown| Ok(shown.contains("lamps 1.0.0 by mira"))).unwrap();
        let e = format!("{:#}", on(&asks, &|_| Ok(false)).unwrap_err());
        assert!(e.contains("it needs lamps, and nothing was loaded") && e.contains("skald package fetch --yes"), "{e}");
        std::fs::remove_dir_all(d).ok();
    }
    #[test]
    fn the_list_of_kinds_is_json() {
        let list = built_in();
        let all = list["kinds"].as_array().unwrap();
        assert!(all.len() == KINDS.len() && all.iter().any(|k| k["name"] == list["default"]));
        assert!(all.iter().flat_map(|k| ["name", "title", "about"].map(|key| &k[key])).all(|v| v.is_string()));
    }
    #[test]
    fn the_next_step_works_without_a_search_path() {
        let d = std::env::temp_dir().join(format!("skald-call-{}", std::process::id()));
        std::fs::create_dir_all(d.join("my tools")).unwrap();
        let name = format!("skald{}", std::env::consts::EXE_SUFFIX);
        let (exe, other) = (d.join("my tools").join(&name), d.join(&name));
        std::fs::write(&exe, "").unwrap();
        let on = |dirs: &[&Path]| std::env::join_paths(dirs).unwrap();
        let long = Some(format!("\"{}\"", exe.display()));
        assert_eq!(full(&exe, None, false), long);
        assert_eq!(full(&exe, Some(&on(&[&d])), false), long);
        assert_eq!(full(&exe, Some(&on(&[&d, exe.parent().unwrap()])), false), None);
        std::fs::write(&other, "").unwrap();
        assert_eq!(full(&exe, Some(&on(&[&d, exe.parent().unwrap()])), false), long);
        assert_eq!(full(Path::new(r"C:\skald\skald.exe"), None, true).as_deref(), Some("C:/skald/skald.exe"));
        std::fs::remove_dir_all(d).ok();
    }
}
