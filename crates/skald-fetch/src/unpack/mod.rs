mod name;
mod whole;

use crate::{
    disk::{Mode, Open, folder_of},
    fail::{At, Code, Fail, Result, clean},
    watch::{Stage, Watch, tell},
};
pub(crate) use name::safe;
use name::{bends, is_hidden};
use skald_files as files;
use skald_packages::contents::{self, LARGEST};
use std::{
    fmt::Display,
    fs::{self, File},
    io::{BufReader, Read},
    path::Path,
};
use whole::Whole;
use zip::ZipArchive;

const MOST_FILES: usize = 20_000;
const MOST_RULES: u64 = 256 << 10;
const SHOWN: usize = 3;
const KIND: u32 = 0o170_000;
const USUAL: [u32; 3] = [0, 0o100_000, 0o040_000];

pub(crate) struct Order<'a> {
    pub archive: &'a Path,
    pub to: &'a Path,
    pub most: u64,
    pub from: From,
    pub open: Open,
    pub watch: Watch<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum From {
    List,
    Git,
    GitHub,
}

pub(crate) struct Planned {
    pub index: usize,
    pub name: String,
    pub size: u64,
}

pub(crate) fn limit(archive: u64) -> u64 {
    archive.saturating_mul(30).saturating_add(64 << 20).min(LARGEST)
}

fn broken(detail: impl Display) -> Fail {
    let text = format!("the archive cannot be unpacked: {}. Nothing was installed", clean(detail));
    Fail::new(Code::Archive, text)
}

fn refused(name: &str, why: &str) -> Fail {
    let text = format!("the archive was refused because of '{}': {why}. Nothing was installed", clean(name));
    Fail::new(Code::Unsafe, text)
}

impl Order<'_> {
    pub(crate) fn run(&self) -> Result<()> {
        let file = File::open(self.archive).at(self.archive)?;
        let mut zip = ZipArchive::new(BufReader::new(file)).map_err(broken)?;
        let plan = self.plan(&mut zip)?;
        let total = plan.iter().map(|p| p.size).fold(0, u64::saturating_add);
        if total > self.most {
            let (total, most) = (total >> 20, self.most >> 20);
            return Err(broken(format!("it would grow to {total} MB, {most} MB are allowed for its size")));
        }
        fs::create_dir_all(self.to).at(self.to)?;
        let mut done = 0;
        for file in plan {
            let mut from = zip.by_index(file.index).map_err(broken)?;
            self.write(&mut from, &file, &mut done, total)?;
        }
        Ok(())
    }
    fn plan(&self, zip: &mut ZipArchive<BufReader<File>>) -> Result<Vec<Planned>> {
        if zip.len() > MOST_FILES {
            return Err(broken(format!("it has {} files, {MOST_FILES} are allowed", zip.len())));
        }
        let (mut plan, mut top) = (vec![], None);
        let (mut whole, mut bent) = (Whole::default(), false);
        for index in 0..zip.len() {
            tell(self.watch, Stage::Checking, index as u64, zip.len() as u64)?;
            let mut entry = zip.by_index(index).map_err(broken)?;
            let full = entry.name().map_err(broken)?.into_owned();
            if !safe(&full) {
                return Err(refused(&full, "this name could leave the folder or does not work on every system"));
            }
            let name = if self.from == From::GitHub { inside(&full, &mut top)? } else { full.as_str() };
            if is_hidden(name) && self.from == From::List {
                return Err(refused(name, "a name that begins with a dot is not covered by the checksum"));
            }
            if self.from == From::GitHub && name.rsplit('/').next() == Some(".gitattributes") {
                let mut rules = String::new();
                let read = entry.by_ref().take(MOST_RULES + 1).read_to_string(&mut rules);
                bent |= read.is_err() || rules.len() as u64 > MOST_RULES || bends(&rules);
            }
            whole.see(name);
            if name.is_empty() || is_hidden(name) {
                continue;
            }
            if entry.is_symlink() || !USUAL.contains(&(entry.unix_mode().unwrap_or(0) & KIND)) {
                return Err(refused(name, "a package has only files and folders, no links"));
            }
            if entry.is_dir() || name.ends_with('/') {
                continue;
            }
            let size = entry.size();
            if self.from != From::List {
                whole::check_file(name, size, &mut entry)?;
            }
            plan.push(Planned { index, name: name.into(), size });
        }
        if self.from != From::List {
            whole.check()?;
        }
        if bent {
            let text = "its .gitattributes changes files, so it can only be loaded with the program Git. \
                        Install it first";
            return Err(Fail::new(Code::NoGit, text));
        }
        let problems = contents::problems(plan.iter().map(|p| (p.name.as_str(), p.size)));
        if !problems.is_empty() {
            return Err(Fail::new(Code::Unsafe, self.unfit(&problems)));
        }
        Ok(plan)
    }
    fn unfit(&self, problems: &[String]) -> String {
        let more = problems.len().saturating_sub(SHOWN);
        let shown: Vec<_> = problems.iter().take(SHOWN).map(clean).collect();
        let more = if more > 0 { format!("; and {more} more") } else { String::new() };
        let dot = "In a repository, what games do not need can lie in a folder whose name begins with a dot. ";
        let advice = if self.from == From::List { "" } else { dot };
        format!("the package was refused: {}{more}. {advice}Nothing was installed", shown.join("; "))
    }
    pub(crate) fn write(&self, from: &mut dyn Read, file: &Planned, done: &mut u64, total: u64) -> Result<()> {
        let path = files::within(self.to, &file.name).map_err(|e| refused(&file.name, &clean(e)))?;
        folder_of(&path)?;
        let mut to = (self.open)(&path, Mode::New).at(&path)?;
        let mut buffer = vec![0; 128 << 10];
        let mut written = 0;
        loop {
            tell(self.watch, Stage::Unpacking, *done, total)?;
            let n = from.read(&mut buffer).map_err(broken)?;
            if n == 0 {
                break;
            }
            written += n as u64;
            if written > file.size {
                return Err(broken(format!("'{}' is larger than the archive says", file.name)));
            }
            to.write_all(&buffer[..n]).at(&path)?;
            *done += n as u64;
        }
        if written < file.size {
            return Err(broken(format!("'{}' is smaller than the archive says", file.name)));
        }
        to.settle().at(&path)
    }
}

fn inside<'a>(full: &'a str, top: &mut Option<String>) -> Result<&'a str> {
    let (first, rest) = full.split_once('/').unwrap_or((full, ""));
    if top.get_or_insert_with(|| first.into()) != first {
        return Err(broken("it does not have a single folder at the top"));
    }
    Ok(rest)
}
