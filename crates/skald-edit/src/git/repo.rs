use super::{
    now::{Files, How, Now, add, named},
    run::{Git, fine},
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const HEAVY: u64 = 100 << 20;
const FORM: &str = "--format=%h%x1f%s%x1f%an%x1f%aI%x1f%ar%x1e";
const BUSY: [(&str, &str); 6] = [
    ("MERGE_HEAD", "joining two versions"),
    ("CHERRY_PICK_HEAD", "taking over a version"),
    ("REVERT_HEAD", "taking a version back"),
    ("rebase-merge", "moving versions"),
    ("rebase-apply", "moving versions"),
    ("BISECT_LOG", "looking for a version"),
];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Version {
    pub version: String,
    pub text: String,
    pub by: String,
    pub when: String,
    pub ago: String,
}
pub struct Repo {
    pub git: Git,
    pub prefix: String,
    inside: PathBuf,
}

pub fn only(file: Option<&str>) -> String {
    file.map_or(".".into(), |f| format!(":(literal){f}"))
}
impl Repo {
    pub fn find(game: &Path) -> Result<Option<Self>> {
        let git = Git::at(game);
        let out = git.ask(&["rev-parse", "--show-prefix", "--absolute-git-dir"], "")?;
        if !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("not a git repository") {
            return Ok(None);
        }
        let said = String::from_utf8(fine(out)?)?;
        let mut lines = said.lines();
        let (prefix, inside) = (lines.next().unwrap_or_default(), lines.next().context("Git names no folder")?);
        let repo = Self { prefix: prefix.into(), inside: inside.into(), git };
        let ignored = !repo.prefix.is_empty() && repo.git.yes(&["check-ignore", "-q", "."])?;
        Ok(Some(repo).filter(|_| !ignored))
    }
    pub fn open(game: &Path) -> Result<Self> {
        Self::find(game)?.context("this game has no versions yet. Begin with: skald git start")
    }
    pub fn who(git: &Git) -> Result<Option<String>> {
        let out = git.ask(&["var", "GIT_AUTHOR_IDENT"], "")?;
        let said = String::from_utf8_lossy(&out.stdout);
        Ok(said.split_once(" <").filter(|_| out.status.success()).map(|(name, _)| name.to_string()))
    }
    pub fn now(&self) -> Result<Now> {
        let ask = ["status", "--porcelain=v2", "-z", "--branch", "--untracked-files=all", "--no-renames", "--", "."];
        Ok(Now::read(&self.git.bytes(&ask, "")?, &self.prefix))
    }
    pub fn hindered(&self, now: &Now) -> Result<Option<String>> {
        let busy = BUSY.iter().find(|(file, _)| self.inside.join(file).exists());
        Ok(if let Some(file) = now.torn.first() {
            Some(format!("{file} was changed on two sides and is not decided yet. Do that in your Git program first"))
        } else if let Some((_, doing)) = busy {
            Some(format!("Git is in the middle of {doing}. Finish that in your Git program first"))
        } else if now.branch.is_none() {
            Some("Git shows an old version instead of a branch. Switch to a branch in your Git program first".into())
        } else if Self::who(&self.git)?.is_none() {
            Some("Git does not know your name yet. Say it once: skald git name \"Your name\"".into())
        } else {
            None
        })
    }
    pub fn ready(&self) -> Result<Now> {
        let now = self.now()?;
        self.hindered(&now)?.map_or(Ok(now), |why| bail!(why))
    }
    pub fn has_versions(&self) -> Result<bool> {
        self.git.yes(&["rev-parse", "--verify", "--quiet", "HEAD"])
    }
    pub fn versions(&self, file: Option<&str>, most: usize) -> Result<Vec<Version>> {
        if !self.has_versions()? {
            return Ok(vec![]);
        }
        self.log(&["-n", &most.to_string(), "--", &only(file)])
    }
    pub fn version(&self, name: &str) -> Result<Version> {
        let name = if name == "last" { "HEAD" } else { name };
        let fits = |c: char| c.is_alphanumeric() || "._/-~^".contains(c);
        let plain = !name.is_empty() && !name.starts_with('-') && !name.contains("..") && name.chars().all(fits);
        let all = if plain { self.log(&["-n", "1", &format!("{name}^{{commit}}"), "--"]).ok() } else { None };
        let found = all.and_then(|all| all.into_iter().next());
        found.with_context(|| format!("there is no version '{name}'. See: skald git history"))
    }
    fn log(&self, more: &[&str]) -> Result<Vec<Version>> {
        let said = self.git.text(&[&["log", "--no-show-signature", FORM][..], more].concat())?;
        let one = |line: &str| {
            let mut words = line.trim_start().split('\x1f').map(String::from);
            let mut next = || words.next();
            Some(Version { version: next()?, text: next()?, by: next()?, when: next()?, ago: next()? })
        };
        Ok(said.split('\x1e').filter_map(one).collect())
    }
    pub fn before(&self, version: &str) -> Result<String> {
        let parent = format!("{version}^");
        if self.git.yes(&["rev-parse", "--verify", "--quiet", &parent])? {
            return Ok(parent);
        }
        self.nothing()
    }
    pub fn nothing(&self) -> Result<String> {
        Ok(self.git.text(&["hash-object", "-t", "tree", "--stdin"])?.trim().into())
    }
    pub fn between(&self, old: &str, new: Option<&str>, file: Option<&str>) -> Result<Files> {
        let mut ask = vec!["diff", "--no-ext-diff", "--no-textconv", "--no-renames", "--name-status", "-z", old];
        ask.extend(new);
        let only = only(file);
        ask.extend(["--", &only]);
        let mut files = named(&self.git.bytes(&ask, "")?, &self.prefix);
        if new.is_none() {
            let now = self.now()?.files.into_iter();
            let fresh = now.filter(|(f, how)| *how == How::New && file.is_none_or(|only| only == f));
            let unseen: Vec<_> = fresh.filter(|(f, _)| !files.contains_key(f) || files[f] == How::Gone).collect();
            unseen.into_iter().for_each(|(f, how)| add(&mut files, f, how));
        }
        Ok(files)
    }
    pub fn blobs(&self, version: &str, files: &[&str]) -> Result<Vec<Option<Vec<u8>>>> {
        let ask: String = files.iter().map(|f| format!("{version}:{}{f}\n", self.prefix)).collect();
        let said = self.git.bytes(&["cat-file", "--batch"], &ask)?;
        let mut rest = &said[..];
        let mut out = vec![];
        for _ in files {
            let end = rest.iter().position(|b| *b == b'\n').context("Git left out a file")?;
            let head = String::from_utf8_lossy(&rest[..end]).into_owned();
            rest = &rest[end + 1..];
            let size = head.rsplit(' ').next().and_then(|n| n.parse::<usize>().ok());
            out.push(size.map(|n| rest[..n].to_vec()));
            rest = size.map_or(rest, |n| &rest[n + 1..]);
        }
        Ok(out)
    }
    pub fn keep(&self, now: &Now, text: &str) -> Result<(Version, Vec<String>)> {
        let apart: Vec<String> = now.apart.iter().map(|dir| format!(":(exclude,literal){dir}")).collect();
        let mut ask = vec!["add", "-A", "--", "."];
        ask.extend(apart.iter().map(String::as_str));
        self.git.text(&ask)?;
        self.commit(text)?;
        let far = |dir: &String| format!("{dir} has versions of its own and is not part of this one");
        let mut warnings: Vec<String> = now.apart.iter().map(far).collect();
        let size = |f: &String| std::fs::metadata(self.git.dir.join(f)).map_or(0, |m| m.len());
        for file in now.files.keys().filter(|f| size(f) > HEAVY) {
            warnings.push(format!("{file} is larger than 100 MB, GitHub does not take files of that size"));
        }
        Ok((self.version("last")?, warnings))
    }
    pub fn commit(&self, text: &str) -> Result<()> {
        ensure!(!text.trim().is_empty(), "say in a few words what changed");
        let staged = self.git.text(&["diff", "--cached", "--name-only", "-z"])?;
        let mut ask = vec!["commit", "-q", "--cleanup=whitespace", "-F", "-"];
        if staged.split('\0').any(|f| !f.starts_with(&self.prefix) && !f.is_empty()) {
            ask.extend(["--", "."]);
        }
        self.git.bytes(&ask, text.trim()).map(drop)
    }
    pub fn in_the_way(&self, version: &str, file: Option<&str>) -> Result<Vec<String>> {
        let only = only(file);
        let list = |ask: &[&str]| -> Result<BTreeSet<String>> {
            let said = self.git.text(&[ask, &["--", &only]].concat())?;
            Ok(said.split('\0').filter(|f| !f.is_empty()).map(String::from).collect())
        };
        let known = list(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"])?;
        let then = list(&["ls-tree", "-r", "--name-only", "-z", version])?;
        if then.is_empty() && file.is_none_or(|f| !known.contains(f)) {
            let what = file.unwrap_or("the game");
            bail!("{what} is not in that version");
        }
        let there = |f: &String| self.git.dir.join(f).symlink_metadata().is_ok();
        Ok(then.into_iter().filter(|f| !known.contains(f) && there(f)).collect())
    }
    pub fn put_back(&self, version: &str, file: Option<&str>) -> Result<()> {
        self.git
            .text(&["restore", &format!("--source={version}"), "--staged", "--worktree", "--", &only(file)])
            .map(drop)
    }
}
