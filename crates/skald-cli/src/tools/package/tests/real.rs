use super::super::{shop::Shop, source::Online};
use super::*;
use skald_core::files::Workspace;
use skald_edit::Project;
use skald_fetch::Git;
use skald_packages::{Lock, Packages, sum::Sum};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

const PART: &str = "parts/fog_part.luau";

fn git(dir: &Path, args: &[&str]) {
    let mut ask = Command::new("git");
    ask.args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "core.autocrlf=false"]).args(args);
    ask.env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "none").current_dir(dir);
    let answer = ask.output().unwrap();
    assert!(answer.status.success(), "{args:?} {}", String::from_utf8_lossy(&answer.stderr));
}
fn published(name: &str) -> Bench {
    let b = Bench::new(name);
    b.folder("repos/fog", "fog 0.4.0", &[]);
    let repos = b.dir.join("repos");
    let shown = repos.display().to_string().replace('\\', "/");
    let address = format!("file:///{}/", shown.trim_start_matches('/'));
    let hub = GIT.strip_suffix("fog").unwrap();
    b.put("config", &format!("[url \"{address}\"]\ninsteadOf = {hub}\n[safe]\ndirectory = *\n"));
    let repo = repos.join("fog");
    git(&repo, &["init", "--quiet", "--initial-branch=main"]);
    git(&repo, &["add", "--all"]);
    git(&repo, &["commit", "--quiet", "--message", "fog"]);
    git(&repo, &["tag", "v0.4.0"]);
    b
}
fn online(dir: &Path, game: &str) -> Shop {
    let work = dir.join("work");
    let (root, store) = (Workspace::shared(&work, &work), dir.join("store"));
    let mut source = Online::open(&store, &work).unwrap();
    source.git = Git::trial(&dir.join("config"));
    Shop {
        game: Ok(Project::new(root.game(game))),
        root,
        at: work.join("games").join(game),
        store,
        source: Box::new(source),
        recent: vec![],
        say: |_| {},
        shown: false,
    }
}
fn run(dir: &Path, game: &str, name: &str, args: Value) -> Result<Value, String> {
    on(&mut online(dir, game), name, &Args::from(args)).map_err(|e| format!("{e:#}"))
}
fn kept(b: &Bench) -> (PathBuf, bool) {
    let lock = Lock::parse(&b.both().1.unwrap()).unwrap();
    let fog = lock.get("fog").unwrap();
    let dir = b.dir.join("store").join(fog.folder().unwrap());
    let whole = Sum::of_folder(&dir).ok() == fog.sum;
    (dir, whole)
}

#[test]
fn a_package_is_loaded_for_real_and_found_again() {
    let b = published("real löad");
    let v = run(&b.dir, "g", "package.add", json!({"what": GIT, "tag": "v0.4.0", "yes": true})).unwrap();
    assert_eq!(v["installed"][0]["name"], json!("fog"), "{v}");
    let (dir, whole) = kept(&b);
    assert!(whole && dir.join(PART).exists());
    assert_eq!(run(&b.dir, "g", "package.fetch", json!({})).unwrap()["loaded"], json!([]));
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(run(&b.dir, "g", "package.fetch", json!({})).unwrap()["loaded"], json!(["fog 0.4.0"]));
    assert_eq!(kept(&b), (dir, true));
}
#[test]
fn two_games_can_load_the_same_package_at_once() {
    let b = published("at once");
    run(&b.dir, "g", "package.add", json!({"what": GIT, "tag": "v0.4.0", "yes": true})).unwrap();
    let (game, lock) = b.both();
    let others = ["h", "i", "j"];
    for other in others {
        b.put(&format!("work/games/{other}/game.toml"), game.as_ref().unwrap());
        b.put(&format!("work/games/{other}/packages.lock"), lock.as_ref().unwrap());
    }
    fs::remove_dir_all(b.dir.join("store")).unwrap();
    let dir = &b.dir;
    let all: Vec<_> = thread::scope(|s| {
        let running = others.map(|game| s.spawn(move || run(dir, game, "package.fetch", json!({}))));
        running.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert!(all.iter().all(Result::is_ok), "{all:?}");
    assert!(kept(&b).1);
    let names = fs::read_dir(dir.join("store")).unwrap().flatten().map(|e| e.file_name());
    assert_eq!(names.filter(|n| !n.to_string_lossy().starts_with('.')).count(), 1);
}
#[test]
fn a_package_that_was_changed_in_the_shared_folder_is_noticed() {
    let b = published("spoiled");
    run(&b.dir, "g", "package.add", json!({"what": GIT, "tag": "v0.4.0", "yes": true})).unwrap();
    let state = online(&b.dir, "g").state().unwrap();
    let taken = || Packages::take(&online(&b.dir, "g").places().unwrap(), &state.packages, &state.lock);
    assert!(taken().unwrap().changes().is_empty());
    fs::write(kept(&b).0.join(PART), "return 1").unwrap();
    let changes = taken().unwrap().changes();
    assert!(changes.len() == 1 && changes[0].contains("Delete this folder"), "{changes:?}");
}
