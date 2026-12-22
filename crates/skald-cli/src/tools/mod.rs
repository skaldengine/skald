//! Werkzeuge ohne laufenden Dev-Modus: prüfen, testen, Bilder vergleichen, ausliefern, nachschlagen.
mod build;
mod check;
mod compare;
mod docs;
pub mod pack;
pub mod test;

pub use build::{Opts as BuildOpts, build};
pub use check::check;
pub use compare::compare;
pub use docs::{DOCS, docs};
pub use test::test;

use std::path::{Path, PathBuf};

/// Alle Dateien mit dieser Endung, samt Unterordnern
fn files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}
