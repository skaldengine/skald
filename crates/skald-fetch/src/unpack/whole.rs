use super::name::is_hidden;
use crate::fail::{Code, Fail, Result, clean};
use std::{collections::BTreeSet, io::Read};

const POINTER: &[u8] = b"version https://git-lfs.github.com/spec/";
const LARGEST_POINTER: u64 = 1024;

#[derive(Default)]
pub(super) struct Whole {
    folders: Vec<String>,
    filled: BTreeSet<String>,
}

impl Whole {
    pub(super) fn see(&mut self, name: &str) {
        let folder = name.strip_suffix('/');
        if let Some((parent, _)) = folder.unwrap_or(name).rsplit_once('/') {
            self.filled.insert(parent.into());
        }
        if let Some(folder) = folder.filter(|f| !is_hidden(f)) {
            self.folders.push(folder.into());
        }
    }
    pub(super) fn check(&self) -> Result<()> {
        match self.folders.iter().find(|f| !self.filled.contains(*f)) {
            Some(empty) => Err(refused(
                empty,
                "is a submodule, that is another repository, and is not loaded with it. Put its files into this \
                 repository, or name it under [needs] if it is a package",
            )),
            None => Ok(()),
        }
    }
}

pub(super) fn check_file(name: &str, size: u64, file: &mut impl Read) -> Result<()> {
    if size > LARGEST_POINTER {
        return Ok(());
    }
    let mut start = vec![];
    file.take(POINTER.len() as u64).read_to_end(&mut start).map_err(super::broken)?;
    if start != POINTER {
        return Ok(());
    }
    let why = "lies in Git LFS, only a note about it is in the repository. Take the package from a list, or have the \
               file put into the repository itself";
    Err(refused(name, why))
}

fn refused(name: &str, why: &str) -> Fail {
    let text = format!("the package was refused: '{}' {why}. Nothing was installed", clean(name));
    Fail::new(Code::Content, text)
}
