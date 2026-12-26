use super::{Told, list::*};
use crate::plan::{Files, Look};

pub fn is_sound(file: &str) -> bool {
    file.strip_prefix("sounds/").and_then(|f| f.rsplit_once('.')).is_some_and(|(name, _)| blow(name).is_some())
}
pub fn moved(file: &str, told: &Told) -> Option<String> {
    let (folder, name) = file.split_once('/')?;
    let (name, end) = name.rsplit_once('.')?;
    let new = match folder {
        "effects" if end == "toml" => new(EFFECTS, name)?.into(),
        "sounds" if told.fights => blow(name)?,
        _ => return None,
    };
    Some(format!("{folder}/{new}.{end}"))
}
pub fn programs(files: &Files) -> Vec<Look> {
    let side = format!("--side {}", SIDE.0);
    let mut all = vec![];
    for (file, bytes) in files.iter().filter(|(f, _)| !f.ends_with(".toml") && !is_sound(f)) {
        for (nr, line) in String::from_utf8_lossy(bytes).lines().enumerate() {
            let mut look = |why: String| all.push(Look { file: file.clone(), line: nr as u32 + 1, why });
            if line.contains(&side) {
                look(format!("the view '{}' is called '{}' since Skald 0.3.0", SIDE.0, SIDE.1));
            }
            if line.contains(SAVE.0) {
                look(format!("the saved game of a player is called {} since Skald 0.3.0", SAVE.1));
            }
        }
    }
    all
}
