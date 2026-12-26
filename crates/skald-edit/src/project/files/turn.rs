use super::{
    super::{Named, Project, file::File, history::Step},
    Plan, moved,
};
use anyhow::{Context, Result, ensure};
use skald_core::files::{Workspace, within};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const PATIENCE: [u64; 5] = [0, 20, 60, 200, 500];

#[derive(Clone)]
pub(in crate::project) enum Shift {
    Carry { from: PathBuf, to: PathBuf, made: Vec<PathBuf>, kept: Vec<(String, File)> },
    Folder(Vec<PathBuf>),
}

impl Project {
    pub fn carry_out(&mut self, plan: &Plan) -> Result<Option<PathBuf>> {
        ensure!(plan.refusals.is_empty(), "{}", plan.refusals.join(". "));
        ensure!(!plan.moves.is_empty(), "There is nothing to move");
        self.save_first()?;
        for (from, to) in &plan.moves {
            match to {
                Some(to) => self.may_be(to).and_then(|_| self.has_room(from, to))?,
                None => ensure!(self.is_there(from), "There is no {from} any more"),
            }
        }
        if plan.copy {
            return self.copy_out(plan).map(|_| None);
        }
        let on = plan.places.iter().filter(|p| p.on && !p.new.is_empty());
        let at = on.map(|p| (&p.found, p.new.clone())).collect();
        self.begin(&plan.label);
        if let Err(e) = self.put_words(at).and_then(|_| self.unlist(plan)) {
            self.cancel();
            return Err(e);
        }
        let bin = self.trash.join(stamp());
        let shift = |(from, to): &(String, Option<String>)| Shift::Carry {
            from: self.game.join(from),
            to: to.as_ref().map_or_else(|| bin.join(from), |to| self.game.join(to)),
            made: vec![],
            kept: vec![],
        };
        let shifts = plan.moves.iter().map(shift).collect();
        let mut step = self.step_of(&plan.label, shifts);
        self.play(&step, false);
        self.turn(&mut step, true)?;
        self.declared_again(&step);
        self.keep(step);
        Ok(Some(bin).filter(|_| plan.moves.iter().any(|m| m.1.is_none())))
    }
    pub fn keep_text(&self, file: &str, text: &str) -> Result<PathBuf> {
        let bin = self.trash.join(stamp());
        let path = within(&bin, file)?;
        let what = || format!("{} cannot be written, so nothing was deleted", path.display());
        fs::create_dir_all(path.parent().unwrap_or(&bin)).with_context(what)?;
        fs::write(&path, text).with_context(what)?;
        Ok(bin)
    }
    pub fn may_make(&self, path: &str) -> Result<()> {
        self.may_be(path)?;
        self.has_room("", path)
    }
    pub fn make_folder(&mut self, path: &str) -> Result<()> {
        self.may_make(path)?;
        while self.is_open() {
            self.commit();
        }
        let made = missing(&within(&self.game, path)?);
        let mut step = self.step_of(&format!("New folder {path}"), vec![Shift::Folder(made)]);
        self.turn(&mut step, true)?;
        self.keep(step);
        Ok(())
    }
    pub(in crate::project) fn turn(&mut self, s: &mut Step, forward: bool) -> Result<()> {
        if s.shifts.is_empty() {
            self.play(s, forward);
            return Ok(());
        }
        let names = [self.names(s, false), self.names(s, true)];
        self.agree(&names[!forward as usize])?;
        if forward {
            self.play(s, true);
        }
        if let Err(e) = self.carry_all(&mut s.shifts, forward) {
            if forward {
                self.play(s, false);
            }
            return Err(e);
        }
        if !forward {
            self.play(s, false);
        }
        let Err(e) = names[forward as usize].iter().try_for_each(|f| self.put_down(f)) else { return Ok(()) };
        if !forward {
            self.play(s, true);
        }
        let back = self.carry_all(&mut s.shifts, !forward);
        if forward {
            self.play(s, false);
        }
        let back = back.and_then(|_| names[!forward as usize].iter().try_for_each(|f| self.put_down(f)));
        match back {
            Ok(()) => Err(e.context("Nothing was changed")),
            Err(b) => Err(e.context(format!("Not everything could be put back ({b:#})"))),
        }
    }
    pub(in crate::project) fn save_first(&mut self) -> Result<()> {
        let saved = self.save()?;
        ensure!(saved.blocked.is_empty(), "Both sides changed {}, decide that first", saved.blocked[0].file);
        Ok(())
    }
    fn names(&self, s: &Step, after: bool) -> Vec<String> {
        let shifted = |f: &String| {
            s.shifts.iter().filter(|_| after).find_map(|s| match s {
                Shift::Carry { from, to, .. } => moved(f, &self.rel(from)?, &self.rel(to)?),
                Shift::Folder(_) => None,
            })
        };
        s.diffs.iter().map(|d| shifted(&d.file).unwrap_or_else(|| d.file.clone())).collect()
    }
    pub(super) fn listed<'a>(&self, file: &'a str) -> Option<&'a str> {
        let (_, scene) = Named::of_file(file).filter(|n| n.0 == Named::Scene)?;
        let game = self.now("game.toml")?.parse::<toml::Table>().ok()?;
        let all = game.get("build")?.get("leave_out")?.as_array()?;
        all.iter().any(|s| s.as_str() == Some(scene)).then_some(scene)
    }
    fn unlist(&mut self, plan: &Plan) -> Result<()> {
        for (from, _) in plan.moves.iter().filter(|m| m.1.is_none()) {
            if let Some(scene) = self.listed(from) {
                self.open("game.toml")?;
                self.ship(scene, true)?;
            }
        }
        Ok(())
    }
    pub(in crate::project) fn ends(&self, s: &Step) -> Vec<String> {
        let both = |s: &Shift| match s {
            Shift::Carry { from, to, .. } => [self.rel(from), self.rel(to)],
            Shift::Folder(_) => [None, None],
        };
        s.shifts.iter().flat_map(both).flatten().collect()
    }
    fn agree(&self, files: &[String]) -> Result<()> {
        for f in files {
            let Some(d) = self.files.get(f).and_then(|f| f.disk.as_ref()) else { continue };
            let now = fs::read_to_string(within(&self.game, f)?).unwrap_or_default().replace("\r\n", "\n");
            let same = now.trim_start_matches('\u{feff}') == d.text.trim_start_matches('\u{feff}');
            ensure!(same, "Another program has just changed {f}. Nothing was changed, try it again");
        }
        Ok(())
    }
    fn rel(&self, path: &Path) -> Option<String> {
        let rel = path.strip_prefix(&self.game).ok().filter(|_| Workspace::is_source(&self.game, path))?;
        Some(rel.to_str()?.replace('\\', "/"))
    }
    fn carry_all(&mut self, all: &mut [Shift], forward: bool) -> Result<()> {
        let count = all.len();
        let at = |n: usize| if forward { n } else { count - 1 - n };
        for n in 0..count {
            if let Err(e) = self.carry_one(&mut all[at(n)], forward) {
                for n in (0..n).rev() {
                    self.carry_one(&mut all[at(n)], !forward).with_context(|| format!("{e:#}, and then"))?;
                }
                return Err(e);
            }
        }
        Ok(())
    }
    fn carry_one(&mut self, s: &mut Shift, forward: bool) -> Result<()> {
        match s {
            Shift::Folder(made) if forward => {
                made.iter().try_for_each(fs::create_dir).context("The folder cannot be made")
            }
            Shift::Folder(made) => {
                let empty = made.iter().rev().try_for_each(fs::remove_dir);
                empty.context("The new folder is not empty any more")
            }
            Shift::Carry { from, to, made, kept } => {
                if forward {
                    *made = to.parent().map(missing).unwrap_or_default();
                    carry(from, to).inspect_err(|_| tidy(made))?;
                } else {
                    carry(to, from)?;
                    tidy(made);
                }
                let ends = [self.rel(from), self.rel(to)];
                self.rename_open(&ends, forward, kept);
                Ok(())
            }
        }
    }
    fn rename_open(&mut self, ends: &[Option<String>; 2], forward: bool, kept: &mut Vec<(String, File)>) {
        let [a, b] = if forward { [&ends[0], &ends[1]] } else { [&ends[1], &ends[0]] };
        let mut back = std::mem::take(kept);
        if let Some(a) = a {
            let all: Vec<String> = self.files.keys().filter(|f| moved(f, a, a).is_some()).cloned().collect();
            for name in all {
                let Some(file) = self.files.remove(&name) else { continue };
                self.history.news.add(&name, &file.blocks, &[]);
                match b.as_ref().and_then(|b| moved(&name, a, b)) {
                    Some(new) => back.push((new, file)),
                    None => kept.push((name, file)),
                }
            }
            for s in &mut self.scenes {
                let new = b.as_ref().and_then(|b| moved(&format!("scenes/{s}.toml"), a, b));
                if let Some(new) = new.as_deref().and_then(|n| n.strip_prefix("scenes/")?.strip_suffix(".toml")) {
                    *s = new.into();
                }
            }
        }
        for (name, file) in back {
            self.history.news.add(&name, &[], &file.blocks);
            self.files.insert(name, file);
        }
        self.history.news.files.extend([a, b].into_iter().flatten().cloned());
        self.revision += 1;
    }
}
pub(super) fn stamp() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    now.as_micros().to_string()
}
fn missing(folder: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = folder.ancestors().take_while(|d| !d.exists()).map(Path::to_path_buf).collect();
    all.reverse();
    all
}
fn tidy(made: &[PathBuf]) {
    made.iter().rev().for_each(|d| drop(fs::remove_dir(d)));
}
fn carry(from: &Path, to: &Path) -> Result<()> {
    let what = || format!("{} cannot be moved, another program may be using it", from.display());
    let there = fs::symlink_metadata(to).is_ok();
    let spelling = cfg!(any(windows, target_os = "macos"))
        && from.to_string_lossy().to_lowercase() == to.to_string_lossy().to_lowercase();
    ensure!(!there || spelling, "{} is there already", to.display());
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).with_context(what)?;
    }
    let mut last = Ok(());
    for wait in PATIENCE {
        std::thread::sleep(Duration::from_millis(wait));
        last = fs::rename(from, to);
        match &last {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == ErrorKind::CrossesDevices => return across(from, to).with_context(what),
            Err(e) if e.kind() == ErrorKind::NotFound => break,
            Err(_) => {}
        }
    }
    last.with_context(what)
}
pub(super) fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.is_dir() {
        return fs::copy(from, to).map(drop);
    }
    fs::create_dir_all(to)?;
    fs::read_dir(from)?.try_for_each(|e| {
        let e = e?;
        copy(&e.path(), &to.join(e.file_name()))
    })
}
fn across(from: &Path, to: &Path) -> std::io::Result<()> {
    let remove = |p: &Path| if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) };
    copy(from, to).inspect_err(|_| drop(remove(to)))?;
    remove(from)
}
