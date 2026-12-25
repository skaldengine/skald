use std::collections::{HashMap, hash_map::Entry};

const TAKEN: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
const PORTS: [char; 13] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '¹', '²', '³'];
const LONGEST: usize = 512;
const DEEPEST: usize = 32;

const KINDS: [&str; 45] = [
    "bin", "blend", "cfg", "csv", "cube", "dds", "fbx", "flac", "glb", "gltf", "hdr", "ies", "jpeg", "jpg", "json",
    "ktx2", "lua", "luau", "lut", "md", "mp3", "mtl", "obj", "ogg", "opus", "otf", "png", "skm", "skmo", "skraw",
    "slang", "svg", "talk", "toml", "ttf", "txt", "usd", "usda", "usdc", "usdz", "vol", "wav", "webp", "woff", "woff2",
];
const PLAIN: [&str; 9] =
    ["authors", "changelog", "contributors", "copying", "credits", "licence", "license", "notice", "readme"];

pub(super) fn safe(name: &str) -> bool {
    let name = name.strip_suffix('/').unwrap_or(name);
    let odd = |c: char| c.is_control() || r#"\:<>"|?*"#.contains(c);
    if name.is_empty() || name.len() > LONGEST || name.chars().any(odd) {
        return false;
    }
    name.split('/').count() <= DEEPEST && name.split('/').all(plain)
}

fn plain(part: &str) -> bool {
    if part.is_empty() || part.ends_with(['.', ' ']) {
        return false;
    }
    let stem = part.split('.').next().unwrap_or(part).trim_end().to_lowercase();
    let port = |kind: &str| {
        let mut rest = stem.strip_prefix(kind).unwrap_or_default().chars();
        rest.next().is_some_and(|c| PORTS.contains(&c)) && rest.next().is_none()
    };
    !TAKEN.contains(&stem.as_str()) && !port("com") && !port("lpt")
}

pub(super) fn is_hidden(name: &str) -> bool {
    name.split('/').any(|part| part.starts_with('.'))
}

pub fn allowed(name: &str) -> bool {
    let file = name.rsplit('/').next().unwrap_or(name).to_ascii_lowercase();
    match file.rsplit_once('.') {
        Some((_, kind)) => KINDS.contains(&kind),
        None => PLAIN.contains(&file.as_str()),
    }
}

#[derive(Default)]
pub(super) struct Names(HashMap<String, (String, bool)>);

impl Names {
    pub(super) fn add(&mut self, name: &str) -> bool {
        let ends = name.match_indices('/').map(|(i, _)| i).chain([name.len()]);
        for end in ends {
            let (part, is_file) = (&name[..end], end == name.len());
            match self.0.entry(part.to_lowercase()) {
                Entry::Vacant(new) => {
                    new.insert((part.into(), is_file));
                }
                Entry::Occupied(old) => {
                    let (text, was_file) = old.get();
                    if text != part || is_file || *was_file {
                        return false;
                    }
                }
            }
        }
        true
    }
}
