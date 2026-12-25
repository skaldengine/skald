//! Dasselbe Ding in zwei Paketen: Niemand könnte sagen, welches gilt.
use super::{Packages, files};
use std::collections::BTreeMap;

/// Ordner und wie das heißt, was darin liegt
const KINDS: [(&str, &str); 10] = [
    ("models", "model"),
    ("textures", "texture"),
    ("sounds", "sound"),
    ("parts", "part"),
    ("characters", "character"),
    ("anims", "animation file"),
    ("materials", "materials file"),
    ("moods", "mood"),
    ("lights", "light"),
    ("net", "rule file"),
];
impl Packages {
    /// Was doppelt ist, als Meldungen. Was das Spiel selbst hat, zählt nicht: Das gilt dann
    pub fn clashes(&self) -> Vec<String> {
        let mut out = vec![];
        for (dir, what) in KINDS {
            let mut seen: BTreeMap<String, &str> = BTreeMap::new();
            for p in self.list.iter() {
                for f in files::list(p.dir.join(dir)) {
                    let n = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    let own = files::exists(self.game.join(dir).join(&n));
                    let Some(o) = seen.insert(n.clone(), &p.info.name).filter(|_| !own) else { continue };
                    let short = n.split('.').next().unwrap_or(&n);
                    out.push(format!(
                        "the packages '{o}' and '{}' both bring the {what} '{short}'. Rename one, or put the one that \
                         counts into {dir}/ of the game",
                        p.info.name
                    ));
                }
            }
        }
        out
    }
}
