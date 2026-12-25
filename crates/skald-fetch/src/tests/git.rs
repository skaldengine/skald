use super::{
    Bench, TOKEN, failed,
    server::{Server, Trick},
    sum,
};
use crate::{Code, Git, Loader, Progress, Result};
use skald_packages::{Locked, Version, source::At};
use std::{
    fs,
    ops::ControlFlow,
    path::{Path, PathBuf},
    process::Command,
};

struct Repo {
    bench: Bench,
    dir: PathBuf,
    address: String,
}

impl Repo {
    fn new(name: &str) -> Self {
        let mut bench = Bench::new(name);
        let dir = bench.place.0.join("repo");
        fs::create_dir_all(&dir).unwrap();
        let shown = dir.display().to_string().replace('\\', "/");
        let address = format!("file://{}{shown}", if shown.starts_with('/') { "" } else { "/" });
        bench.git.extra = vec![
            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
            ("GIT_CONFIG_GLOBAL".into(), bench.place.0.join("config").into()),
        ];
        fs::write(bench.place.0.join("config"), "").unwrap();
        let repo = Self { bench, dir, address };
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        repo
    }
    fn git(&self, args: &[&str]) -> String {
        let mut ask = Command::new("git");
        ask.args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "core.autocrlf=false"]).args(args);
        ask.envs(self.bench.git.extra.iter().map(|(k, v)| (k, v))).env("GIT_CONFIG_GLOBAL", "none");
        let answer = ask.current_dir(&self.dir).output().unwrap();
        assert!(answer.status.success(), "{args:?} {}", String::from_utf8_lossy(&answer.stderr));
        String::from_utf8(answer.stdout).unwrap().trim().into()
    }
    fn write(&self, name: &str, text: &str) {
        let file = self.dir.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    fn commit(&self, version: &str) -> String {
        self.write("package.toml", &format!("format = 2\nname = \"lanterns\"\nversion = \"{version}\"\n"));
        self.write("scripts/init.luau", "return {}\r\n-- two kinds of line ends\n");
        self.write(".gitignore", "*.tmp\n");
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--message", version]);
        self.git(&["rev-parse", "HEAD"])
    }
    fn link(&self, mode: &str, object: &str, name: &str) {
        self.git(&["update-index", "--add", "--cacheinfo", &format!("{mode},{object},{name}")]);
        self.git(&["commit", "--quiet", "--message", "link"]);
    }
    fn config(&self, text: &str) {
        fs::write(self.bench.place.0.join("config"), text).unwrap();
    }
    fn tag(&self, name: &str) -> Result<(PathBuf, Locked)> {
        self.bench.loader().from_git("lanterns", &self.address, &At::Tag(name.into()))
    }
    fn rev(&self, name: &str) -> Result<(PathBuf, Locked)> {
        self.bench.loader().from_git("lanterns", &self.address, &At::Rev(name.into()))
    }
    fn nothing(&self) {
        assert_eq!((self.bench.installed(), self.bench.leftovers()), (vec![], vec![]));
    }
}

fn commit_of(locked: &Locked) -> String {
    locked.commit.as_ref().unwrap().to_string()
}

#[test]
fn a_tag_becomes_a_commit_and_a_folder() {
    let repo = Repo::new("tag");
    let commit = repo.commit("1.2.0");
    repo.git(&["tag", "v1.2.0"]);
    repo.git(&["tag", "--annotate", "--message", "x", "signed"]);
    repo.commit("1.3.0");
    let (dir, locked) = repo.tag("v1.2.0").unwrap();
    assert_eq!((commit_of(&locked), locked.version), (commit.clone(), Version([1, 2, 0])));
    assert_eq!((locked.from.to_string(), locked.sum.clone()), (format!("git {}", repo.address), sum(&dir).ok()));
    assert_eq!(dir, repo.bench.store.root().join(locked.folder().unwrap()));
    assert!(!dir.join(".gitignore").exists() && !dir.join(".git").exists());
    assert_eq!(repo.bench.leftovers(), [""; 0]);
    assert_eq!(commit_of(&repo.tag("signed").unwrap().1), commit);
}

#[test]
fn a_commit_is_found_whole_or_short() {
    let repo = Repo::new("commit");
    let commit = repo.commit("1.2.0");
    repo.commit("1.3.0");
    for rev in [&commit[..], &commit[..10]] {
        let (_, locked) = repo.rev(rev).unwrap();
        assert_eq!((commit_of(&locked), locked.version), (commit.clone(), Version([1, 2, 0])));
    }
    assert_eq!(failed(repo.rev("0123456789")).0, Code::Gone);
    assert_eq!(failed(repo.tag("v9")).0, Code::Gone);
}

#[test]
fn the_lock_gives_the_same_package_after_the_tag_moved() {
    let repo = Repo::new("moved-tag");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    let (dir, locked) = repo.tag("v1").unwrap();
    repo.commit("1.3.0");
    repo.git(&["tag", "--force", "v1"]);
    assert_eq!(repo.bench.offline().from_lock(&locked).unwrap(), dir);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(failed(repo.bench.offline().from_lock(&locked)).0, Code::Missing);
    assert_eq!(repo.bench.loader().from_lock(&locked).unwrap(), dir);
    assert_eq!(sum(&dir).ok(), locked.sum);
    fs::remove_dir_all(&dir).unwrap();
    let other = Locked { sum: repo.tag("v1").unwrap().1.sum, ..locked };
    fs::remove_dir_all(repo.bench.store.root()).unwrap();
    assert_eq!(failed(repo.bench.loader().from_lock(&other)).0, Code::Content);
    repo.nothing();
}

#[test]
fn the_settings_of_the_user_do_not_change_the_content() {
    let repo = Repo::new("line-ends");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    let first = repo.tag("v1").unwrap();
    fs::remove_dir_all(repo.bench.store.root()).unwrap();
    repo.write("../attributes", "*.luau text eol=crlf\n");
    let attributes = repo.bench.place.0.join("attributes").display().to_string().replace('\\', "/");
    repo.config(&format!("[core]\nautocrlf = true\neol = crlf\nattributesFile = {attributes}\n"));
    assert_eq!(repo.tag("v1").unwrap(), first);
    let text = fs::read_to_string(first.0.join("scripts/init.luau")).unwrap();
    assert_eq!(text, "return {}\r\n-- two kinds of line ends\n");
}

#[test]
fn a_link_in_a_repository_is_refused() {
    let repo = Repo::new("git-link");
    repo.commit("1.2.0");
    repo.write("target", "../../../secret");
    let target = repo.git(&["hash-object", "-w", "target"]);
    repo.link("120000", &target, "scripts/link.luau");
    repo.git(&["tag", "v1"]);
    assert_eq!(failed(repo.tag("v1")).0, Code::Unsafe);
    repo.nothing();
}

#[test]
fn a_submodule_is_not_loaded() {
    let repo = Repo::new("submodule");
    let commit = repo.commit("1.2.0");
    repo.write(".gitmodules", "[submodule \"more\"]\npath = more\nurl = ../repo\n");
    repo.git(&["add", ".gitmodules"]);
    repo.link("160000", &commit, "more");
    repo.git(&["tag", "v1"]);
    repo.config("[submodule]\nrecurse = true\n[fetch]\nrecurseSubmodules = true\n");
    assert!(!repo.tag("v1").unwrap().0.join("more").exists());
}

#[test]
fn a_repository_with_a_program_is_refused_until_it_is_left_out() {
    let repo = Repo::new("program");
    repo.write("tools/build.py", "print()");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    assert_eq!(failed(repo.tag("v1")).0, Code::Unsafe);
    repo.write(".gitattributes", "tools export-ignore\n");
    repo.commit("1.2.1");
    repo.git(&["tag", "v2"]);
    assert!(!repo.tag("v2").unwrap().0.join("tools").exists());
}

#[test]
fn an_address_is_never_an_option_or_a_command() {
    let bench = Bench::new("addresses");
    let git = Git::new();
    let marker = bench.place.0.join("marker");
    let bad = [
        "--upload-pack=touch marker".into(),
        "-oProxyCommand=x".into(),
        format!("ext::sh -c touch% {}", marker.display()),
        "ssh://-oProxyCommand=x/a".into(),
        "file:///etc".into(),
        "/etc".into(),
        "http://github.com/a/b".into(),
        "https://github.com/a/b\n--upload-pack=x".into(),
        "https://github.com/a b".into(),
        "https://github.com/a?key=1".into(),
        String::new(),
    ];
    for address in &bad {
        let loader = Loader { git: &git, ..bench.loader() };
        assert_eq!(failed(loader.from_git("x", address, &At::Tag("v1".into()))).0, Code::Address, "{address}");
    }
    for good in ["https://github.com/mira/lanterns", "ssh://git@host.example/x", "git@github.com:mira/lanterns.git"] {
        git.check(good).unwrap();
    }
    let tags = ["", "-x", "a..b", "a:b", "a b", "a*", "a^{}", "a~1", "a\nb", "/a"].map(|t| At::Tag(t.into()));
    let revs = ["", "main", "HEAD~1", "123", "--all-of-it", "ABCDEF01"].map(|t| At::Rev(t.into()));
    for at in tags.into_iter().chain(revs) {
        let got = bench.loader().from_git("x", "https://127.0.0.1:1/x", &at);
        assert_eq!(failed(got).0, Code::Content, "{at:?}");
    }
    assert!(!marker.exists() && bench.place.files().is_empty());
}

#[test]
fn a_repository_that_wants_a_login_does_not_wait_for_somebody() {
    let (mut repo, server) = (Repo::new("login"), Server::start());
    server.close("/x/info/refs", TOKEN);
    repo.address = format!("{}/x", server.url);
    let started = std::time::Instant::now();
    let (code, text) = failed(repo.tag("v1"));
    assert_eq!((code, text.contains("git ls-remote")), (Code::Login, true), "{text}");
    assert!(started.elapsed().as_secs() < 20 && server.asked("/x/info/refs") > 0);
    repo.nothing();
}

#[test]
fn git_can_be_stopped() {
    let (mut repo, server) = (Repo::new("git-stop"), Server::start());
    server.put("/x/info/refs", vec![b'x'; 1000]);
    server.trick("/x/info/refs", Trick::Slow(std::time::Duration::from_secs(5)), 99);
    repo.address = format!("{}/x", server.url);
    let watch =
        |_: Progress| if server.asked("/x/info/refs") > 0 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) };
    let loader = Loader { watch: &watch, ..repo.bench.loader() };
    let started = std::time::Instant::now();
    assert_eq!(failed(loader.from_git("lanterns", &repo.address, &At::Tag("v1".into()))).0, Code::Stopped);
    assert!(started.elapsed().as_secs() < 20);
    repo.nothing();
}

#[cfg(unix)]
fn script(at: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, format!("#!/bin/sh\n{text}\n")).unwrap();
    fs::set_permissions(at, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn hooks_of_the_user_do_not_run() {
    let repo = Repo::new("hooks");
    repo.commit("1.2.0");
    repo.git(&["tag", "v1"]);
    let (hooks, marker) = (repo.bench.place.0.join("hooks"), repo.bench.place.0.join("marker"));
    script(&hooks.join("reference-transaction"), &format!("touch {}", marker.display()));
    repo.config(&format!("[core]\nhooksPath = {}\n", hooks.display()));
    repo.tag("v1").unwrap();
    assert!(!marker.exists());
}

#[cfg(unix)]
#[test]
fn no_window_asks_for_a_password() {
    for (i, variable) in ["GIT_ASKPASS", "SSH_ASKPASS", ""].into_iter().enumerate() {
        let (mut repo, server) = (Repo::new(&format!("askpass-{i}")), Server::start());
        server.close("/x/info/refs", TOKEN);
        let (ask, marker) = (repo.bench.place.0.join("ask.sh"), repo.bench.place.0.join("marker"));
        script(&ask, &format!("touch {}\necho x", marker.display()));
        if variable.is_empty() {
            repo.config(&format!("[core]\naskPass = {}\n", ask.display()));
        } else {
            repo.bench.git.extra.push((variable.into(), ask.into()));
        }
        repo.address = format!("{}/x", server.url);
        assert_eq!(failed(repo.tag("v1")).0, Code::Login);
        assert!(!marker.exists(), "{variable}");
    }
}

#[cfg(unix)]
#[test]
fn an_address_cannot_be_turned_into_a_command() {
    let mut repo = Repo::new("instead");
    let marker = repo.bench.place.0.join("marker");
    let command = format!("ext::sh -c touch% {}% ", marker.display());
    repo.config(&format!("[protocol]\nallow = always\n[url \"{command}\"]\ninsteadOf = https://evil.invalid/\n"));
    let extra = std::mem::take(&mut repo.bench.git.extra);
    repo.bench.git = Git::new();
    repo.bench.git.extra = extra;
    repo.address = "https://evil.invalid/x".into();
    assert_eq!(failed(repo.tag("v1")).0, Code::Git);
    assert!(!marker.exists());
}
