use crate::{
    disk,
    download::{Load, Told},
    fail::{Code, Fail, Result, clean},
    git::{Git, Work, check_point},
    github::Repo,
    list::{List, Registry},
    net::Net,
    store::{Slot, Store, sum_of},
    unpack::{self, From, Order},
    watch::{Stage, Watch, tell},
};
use skald_packages::{
    Locked, Manifest, Version,
    index::Archive,
    manifest::Kind,
    source::{At, Origin},
    sum::Commit,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const MOST_LOOSE: u64 = 512 << 20;
const JPEG: [u8; 3] = [0xff, 0xd8, 0xff];

pub struct Loader<'a> {
    pub store: &'a Store,
    pub net: Option<&'a Net>,
    pub git: &'a Git,
    pub watch: Watch<'a>,
}

impl Loader<'_> {
    pub fn list(&self, registry: &Registry) -> Result<List> {
        registry.load(self.store, self.net)
    }
    pub fn from_list(&self, registry: &Registry, locked: &Locked, archive: &Archive) -> Result<PathBuf> {
        let slot = Slot::of(locked)?;
        if !registry.is(&locked.from) {
            let (name, from, list) = (&locked.name, clean(&locked.from), registry.name());
            let text = format!("the package '{name}' comes from '{from}', it is not taken from the list '{list}'");
            return Err(Fail::new(Code::Content, text));
        }
        if let Some(dir) = self.store.have(&slot)? {
            return Ok(dir);
        }
        let net = self.online(&locked.name)?;
        let _held = self.store.hold(&slot.folder, self.watch)?;
        if let Some(dir) = self.store.have(&slot)? {
            return Ok(dir);
        }
        let zip = self.store.work(&format!("{}.zip", slot.folder))?;
        let (url, login) = (archive.url.as_str(), registry.login.as_ref());
        let load = Load { net, open: self.store.open, url, login, to: &zip, watch: self.watch };
        load.exact(archive.size, Told::Sha256(&archive.sha256.to_string())).map_err(|e| registry.explain(e))?;
        let staged = self.store.work(&format!("{}.new", slot.folder))?;
        let ready =
            self.unpack(&zip, &staged, From::List).and_then(|()| self.check(&staged, locked, &registry.holds()));
        disk::remove(&zip)?;
        self.finish(ready, &staged, &slot)
    }
    pub fn picture(&self, registry: &Registry, url: &str) -> Result<PathBuf> {
        let file = self.store.picture(url)?;
        if file.is_file() {
            return Ok(file);
        }
        let net = self.net.ok_or_else(|| {
            let text = format!("the picture {} is not on this computer, and loading is switched off", clean(url));
            Fail::new(Code::Missing, text)
        })?;
        let page = net.page(url, registry.login.as_ref(), None).map_err(|e| registry.explain(e))?;
        if !page.bytes.starts_with(&JPEG) {
            return Err(Fail::new(Code::Answer, format!("{} is not a picture (.jpg)", clean(url))));
        }
        disk::write_whole(&file, &page.bytes)?;
        Ok(file)
    }
    pub fn from_git(&self, name: &str, address: &str, at: &At) -> Result<(PathBuf, Locked)> {
        self.git(name, address, at, None)
    }
    pub fn from_lock(&self, locked: &Locked) -> Result<PathBuf> {
        let slot = Slot::of(locked)?;
        if let Some(dir) = self.store.have(&slot)? {
            return Ok(dir);
        }
        let (Origin::Git(address), Some(commit)) = (&locked.from, &locked.commit) else {
            let name = &locked.name;
            let text = format!("the package '{name}' does not come from Git, its list says where the archive is");
            return Err(Fail::new(Code::Content, text));
        };
        self.git(&locked.name, address, &At::Rev(commit.to_string()), Some(locked)).map(|found| found.0)
    }
    fn git(&self, name: &str, address: &str, at: &At, known: Option<&Locked>) -> Result<(PathBuf, Locked)> {
        self.git.check(address)?;
        check_point(at)?;
        let net = self.online(name)?;
        let key = format!("git-{}", disk::short(address));
        let _held = self.store.hold(&key, self.watch)?;
        let work = self.store.work(&key)?;
        disk::remove(&work)?;
        let done = self.git_in(&work, net, name, address, at, known);
        let tidy = disk::remove(&work);
        let done = done?;
        tidy?;
        Ok(done)
    }
    fn git_in(
        &self,
        work: &Path,
        net: &Net,
        name: &str,
        address: &str,
        at: &At,
        known: Option<&Locked>,
    ) -> Result<(PathBuf, Locked)> {
        let (zip, staged) = (work.join("package.zip"), work.join("new"));
        let (commit, from) = self.get(work, net, address, at, &zip)?;
        self.unpack(&zip, &staged, from)?;
        let locked = match known {
            Some(locked) => {
                self.check(&staged, locked, &Kind::Package)?;
                locked.clone()
            }
            None => {
                let version = version_of(&staged, name, &Kind::Package)?;
                let sum = sum_of(&staged)?;
                let from = Origin::Git(address.into());
                let tag = at.tag().map(Into::into);
                Locked { name: name.into(), version, from, tag, commit: Some(commit), sum: Some(sum) }
            }
        };
        let slot = Slot::of(&locked)?;
        let _held = self.store.hold(&slot.folder, self.watch)?;
        let dir = self.store.settle(&staged, &slot, self.watch)?;
        Ok((dir, locked))
    }
    fn get(&self, work: &Path, net: &Net, address: &str, at: &At, zip: &Path) -> Result<(Commit, From)> {
        let watch = self.watch;
        if self.git.is_there() {
            let commit = Work { git: self.git, address, dir: work, watch }.archive(at, zip)?;
            return Ok((commit, From::Git));
        }
        let repo = Repo::of(&self.git.hub, address).ok_or_else(|| {
            let text = format!("{} can only be loaded with the program Git. Install it first", clean(address));
            Fail::new(Code::NoGit, text)
        })?;
        let commit = repo.commit(net, at)?;
        let url = repo.archive(&commit);
        Load { net, open: self.store.open, url: &url, login: None, to: zip, watch }.loose(MOST_LOOSE)?;
        Ok((commit, From::GitHub))
    }
    fn online(&self, name: &str) -> Result<&Net> {
        self.net.ok_or_else(|| {
            let text = format!("the package '{}' is not on this computer, and loading is switched off", clean(name));
            Fail::new(Code::Missing, text)
        })
    }
    fn unpack(&self, zip: &Path, to: &Path, from: From) -> Result<()> {
        disk::remove(to)?;
        let most = unpack::limit(fs::metadata(zip).map_or(0, |m| m.len()));
        Order { archive: zip, to, most, from, open: self.store.open, watch: self.watch }.run()
    }
    fn check(&self, dir: &Path, locked: &Locked, kind: &Kind) -> Result<()> {
        tell(self.watch, Stage::Checking, 0, 0)?;
        let (name, version) = (&locked.name, locked.version);
        if Some(sum_of(dir)?) != locked.sum {
            let text = format!("{name} {version} does not hold what it should, its checksum is a different one");
            return Err(Fail::new(Code::Content, text));
        }
        let have = version_of(dir, name, kind)?;
        if have != version {
            let text = format!("the archive of {name} {version} holds the version {have}. Nothing was installed");
            return Err(Fail::new(Code::Content, text));
        }
        Ok(())
    }
    fn finish(&self, ready: Result<()>, staged: &Path, slot: &Slot) -> Result<PathBuf> {
        let end = ready.and_then(|()| self.store.settle(staged, slot, self.watch));
        if end.is_err() {
            disk::remove(staged).ok();
        }
        end
    }
}

fn version_of(dir: &Path, name: &str, kind: &Kind) -> Result<Version> {
    let wrong = |text: String| Fail::new(Code::Content, text);
    let text = fs::read_to_string(dir.join("package.toml"))
        .map_err(|_| wrong(format!("there is no package.toml at the top of '{}'", clean(name))))?;
    let info = Manifest::of(&text, kind).map_err(|e| {
        let why = clean(format!("{e:#}"));
        wrong(format!("the package.toml of '{}' cannot be read: {why}", clean(name)))
    })?;
    if info.name != name {
        return Err(wrong(format!("this package is called '{}', not '{}'", info.name, clean(name))));
    }
    Ok(info.version)
}
