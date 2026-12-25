use anyhow::{Context, Result, bail};
use std::{fs, path::Path};

#[derive(Debug, Default)]
pub struct Tree {
    pub files: Vec<String>,
    pub hidden: Vec<String>,
}

pub fn left_out(path: &str) -> bool {
    path.split('/').any(|part| part.starts_with('.'))
}
pub fn read(dir: &Path) -> Result<Tree> {
    let mut tree = Tree::default();
    let mut open = vec![(dir.to_path_buf(), String::new())];
    while let Some((at, front)) = open.pop() {
        let cannot = || format!("{} cannot be read", at.display());
        for entry in fs::read_dir(&at).with_context(cannot)? {
            let entry = entry.with_context(cannot)?;
            let name = entry.file_name();
            let path = format!("{front}{}", name.to_string_lossy());
            let hidden = left_out(&path);
            let kind = entry.file_type().with_context(cannot)?;
            if path == ".git" {
                continue;
            } else if hidden && !kind.is_dir() {
                tree.hidden.push(path);
            } else if name.to_str().is_none() {
                bail!("'{path}' in {} has a name that is not UTF-8, rename it", dir.display());
            } else if kind.is_symlink() {
                bail!("'{path}' in {} is a link, put the file itself there", dir.display());
            } else if kind.is_dir() {
                open.push((entry.path(), format!("{path}/")));
            } else if kind.is_file() {
                tree.files.push(path);
            } else {
                bail!("'{path}' in {} is not a plain file, take it out", dir.display());
            }
        }
    }
    tree.files.sort();
    tree.hidden.sort();
    Ok(tree)
}
