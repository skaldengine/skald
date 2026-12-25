#![allow(dead_code)]
use skald_upgrade::{Files, Plan};
use std::path::{Path, PathBuf};

pub const ENGINE: &str = "0.9.0";
pub const GAME: &str = "title = \"T\"\nstart = \"start\"\n";

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
pub fn after(files: &Files, plan: &Plan) -> Files {
    let mut all = files.clone();
    for c in &plan.changes {
        assert_eq!(all.remove(&c.old).as_ref(), Some(&c.before));
        all.insert(c.new.clone(), c.after.clone());
    }
    all
}
