use super::{Packages, files};
use std::{io::Result, path::PathBuf};

impl Packages {
    pub fn layers(&self, rel: &str) -> Result<Vec<(PathBuf, String)>> {
        let mut out = vec![];
        for dir in self.list.iter().rev().map(|p| &p.dir) {
            let at = files::within(dir, rel)?;
            if files::exists(&at) {
                let text = files::read_to_string(&at)?;
                out.push((at, text));
            }
        }
        Ok(out)
    }
}
