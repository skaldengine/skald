use super::{
    Project,
    file::{Disk, Form},
    fresh,
};
use crate::{ThingId, text::is_toml};
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use skald_core::files::within;
use std::{
    fs,
    io::{ErrorKind, Write},
    mem::take,
    path::Path,
};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Conflict {
    pub file: String,
    pub thing: ThingId,
    pub keys: Vec<String>,
    pub theirs: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Refresh {
    pub files: Vec<String>,
    pub conflicts: Vec<Conflict>,
    pub errors: Vec<(String, String)>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Saved {
    pub files: Vec<String>,
    pub blocked: Vec<Conflict>,
}

impl Project {
    pub fn is_dirty(&self) -> bool {
        !self.unsaved_files().is_empty()
    }
    pub fn unsaved_files(&self) -> Vec<String> {
        self.files.iter().filter(|(_, f)| f.is_unsaved()).map(|(n, _)| n.clone()).collect()
    }
    pub fn save(&mut self) -> Result<Saved> {
        self.save_as(false)
    }
    pub fn save_whole(&mut self) -> Result<Saved> {
        self.save_as(true)
    }
    fn save_as(&mut self, whole: bool) -> Result<Saved> {
        while self.is_open() {
            self.commit();
        }
        let r = self.refresh()?;
        self.conflicts.retain(|c| self.files.get(&c.file).is_none_or(|f| f.dirty()));
        let (mut s, mut bad) = (Saved::default(), vec![]);
        let mut before = vec![];
        let mut all = self.unsaved_files();
        all.sort_by_key(|f| self.files[f].is_gone());
        if self.is_trial() {
            all.retain(|f| !is_toml(f));
        }
        for file in all {
            if self.conflicts.iter().any(|c| c.file == file) {
                continue;
            }
            if let Some((_, e)) = r.errors.iter().find(|e| e.0 == file) {
                bad.push(format!("{file} was changed by someone else and cannot be read at the moment: {e}"));
                continue;
            }
            let was = if whole { self.lies_there(&file) } else { Ok((None, None)) };
            match was.and_then(|was| self.put_down(&file).map(|_| was)) {
                Ok(was) => {
                    before.push(was);
                    s.files.push(file);
                }
                Err(e) => bad.push(format!("{e:#}")),
            }
        }
        s.blocked = self.conflicts.clone();
        if whole && !(bad.is_empty() && s.blocked.is_empty()) {
            for (file, (text, disk)) in take(&mut s.files).into_iter().zip(before) {
                if let Err(e) = self.put_back(&file, text, disk) {
                    bad.push(format!("{e:#}"));
                    s.files.push(file);
                }
            }
        }
        if !bad.is_empty() {
            let rest = if s.files.is_empty() { "nothing".into() } else { s.files.join(", ") };
            bail!("{}. Saved: {rest}", bad.join(". "));
        }
        Ok(s)
    }
    fn lies_there(&self, file: &str) -> Result<(Option<String>, Option<Disk>)> {
        let path = self.place(file);
        let text = match fs::read_to_string(&path) {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            text => Some(text.with_context(|| format!("{} cannot be read", path.display()))?),
        };
        Ok((text, self.files.get(file).and_then(|f| f.disk.clone())))
    }
    fn put_back(&mut self, file: &str, text: Option<String>, disk: Option<Disk>) -> Result<()> {
        let path = within(&self.game, file)?;
        text.map_or_else(|| remove(&path), |t| write(&path, &t))?;
        if let Some(f) = self.files.get_mut(file) {
            f.disk = disk;
        }
        Ok(())
    }
    pub(super) fn put_down(&mut self, file: &str) -> Result<()> {
        let path = within(&self.game, file)?;
        let f = self.files.get_mut(file).context("not open")?;
        if f.is_gone() || f.is_blank() && file.matches('/').count() > 1 {
            remove(&path)?;
            f.disk = None;
            if file.matches('/').count() > 1 {
                tidy(&path);
            }
        } else {
            let text = f.text();
            write(&path, &f.disk.as_ref().map_or_else(|| text.clone(), |d| d.written(&text)))?;
            let (crlf, bom) = f.disk.as_ref().map_or((false, false), |d| (d.crlf, d.bom));
            f.disk = Some(Disk { blocks: f.blocks.clone(), text: text.into(), crlf, bom });
        }
        Ok(())
    }
    pub fn refresh(&mut self) -> Result<Refresh> {
        self.read_again("Changed outside")
    }
    pub fn refresh_own(&mut self, label: &str) -> Result<Refresh> {
        let before = self.newest_step();
        let read = self.read_again(label);
        self.history.mine.extend(before + 1..=self.history.count);
        read
    }
    fn read_again(&mut self, label: &str) -> Result<Refresh> {
        ensure!(!self.is_open(), "finish the open transaction before reading the files again");
        let mut r = Refresh::default();
        self.begin(label);
        for s in self.scenes.clone() {
            let main = Some(format!("scenes/{s}.toml")).filter(|f| self.place(f).is_file());
            for f in main.into_iter().chain(self.below(&format!("scenes/{s}"))) {
                if !self.files.contains_key(&f) {
                    self.appeared(&f, &mut r);
                }
            }
        }
        for file in self.files.keys().cloned().collect::<Vec<_>>() {
            let text = match fs::read_to_string(self.place(&file)) {
                Ok(t) => Some(t),
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                Err(e) => {
                    r.errors.push((file, e.to_string()));
                    continue;
                }
            };
            self.compare(&file, text, &mut r);
        }
        self.close_outside();
        if let Err(e) = self.open_prefabs() {
            r.errors.push(("prefabs".into(), format!("{e:#}")));
        }
        r.conflicts = self.conflicts.clone();
        Ok(r)
    }
    pub(super) fn appeared(&mut self, file: &str, r: &mut Refresh) {
        let text = fs::read_to_string(self.place(file)).unwrap_or_default();
        self.touch(file);
        match super::file::File::read(file, &text, || fresh(&mut self.next)) {
            Ok(f) => {
                self.files.insert(file.into(), f);
                r.files.push(file.into());
            }
            Err(e) => r.errors.push((file.into(), format!("{e:#}"))),
        }
    }
    pub(super) fn compare(&mut self, file: &str, text: Option<String>, r: &mut Refresh) {
        let f = &self.files[file];
        match (&f.disk, text) {
            (None, None) => {}
            (Some(_), None) => {
                let mine = f.dirty();
                self.touch(file);
                r.files.push(file.into());
                if mine {
                    self.files.get_mut(file).unwrap().disk = None;
                } else {
                    self.files.remove(file);
                }
            }
            (d, Some(t)) => {
                let new = Form::of(&t);
                if d.as_ref().is_some_and(|d| d.text == new.text) {
                    if let Some(d) = self.files.get_mut(file).and_then(|f| f.disk.as_mut()) {
                        (d.crlf, d.bom) = (new.crlf, new.bom);
                    }
                    return;
                }
                if d.as_ref().is_some_and(|d| d.written(&d.text) == t) {
                    return;
                }
                match Disk::read(file, &t, || ThingId(u32::MAX)) {
                    Ok(theirs) => {
                        self.merge(file, theirs);
                        r.files.push(file.into());
                    }
                    Err(e) => r.errors.push((file.into(), format!("{e:#}"))),
                }
            }
        }
    }
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }
    pub fn settle(&mut self, thing: ThingId, theirs: bool) -> Result<()> {
        let i = self.conflicts.iter().position(|c| c.thing == thing).context("there is no such conflict")?;
        let c = self.conflicts.remove(i);
        if !theirs {
            return Ok(());
        }
        self.edit("Take the version on disk", |p| match (&c.theirs, p.exists(thing)) {
            (None, true) => p.delete(&[thing.into()]),
            (None, false) => Ok(()),
            (Some(t), true) => p.change(thing, |b| {
                b.renew(t);
                Ok(())
            }),
            (Some(t), false) => p.insert(&c.file, None, t).map(drop),
        })
    }
}
pub fn write(path: &Path, text: &str) -> Result<()> {
    let here = || {
        let locked = fs::metadata(path).is_ok_and(|m| m.permissions().readonly());
        format!("{} cannot be written{}", path.display(), if locked { ", it is write-protected" } else { "" })
    };
    let dir = path.parent().context("no folder")?;
    fs::create_dir_all(dir).with_context(here)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let side = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let put = || {
        let mut f = fs::File::create(&side)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()
    };
    put().inspect_err(|_| drop(fs::remove_file(&side))).with_context(here)?;
    for wait in [5, 20, 60, 200] {
        if fs::rename(&side, path).is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(wait));
    }
    fs::rename(&side, path).inspect_err(|_| drop(fs::remove_file(&side))).with_context(here)
}
fn tidy(path: &Path) {
    let dir = path.parent().filter(|d| fs::symlink_metadata(d).is_ok_and(|m| m.is_dir() && !m.is_symlink()));
    dir.into_iter().for_each(|d| drop(fs::remove_dir(d)));
}
fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e).with_context(|| format!("{}", path.display())),
        _ => Ok(()),
    }
}
