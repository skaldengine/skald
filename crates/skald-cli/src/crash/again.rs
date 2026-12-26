use std::{fs, path::Path};

const FILE: &str = "watch-steps";
const STARTS: u32 = 3;

pub fn next(root: &Path) {
    fs::create_dir_all(root).and_then(|()| fs::write(root.join(FILE), STARTS.to_string())).ok();
}
pub fn asked(root: &Path) -> bool {
    let file = root.join(FILE);
    let left = fs::read_to_string(&file).ok().and_then(|t| t.trim().parse::<u32>().ok()).unwrap_or(0).min(STARTS);
    if left > 1 {
        fs::write(&file, (left - 1).to_string()).ok();
    } else {
        fs::remove_file(&file).ok();
    }
    left > 0
}

#[test]
fn the_next_three_starts_are_watched() {
    let root = std::env::temp_dir().join(format!("skald_again_{}", std::process::id()));
    assert!(!asked(&root));
    next(&root);
    assert_eq!([(); 5].map(|()| asked(&root)), [true, true, true, false, false]);
    fs::remove_dir_all(root).ok();
}
