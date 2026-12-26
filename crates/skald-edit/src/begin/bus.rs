use super::Made;
use crate::{Project, ThingId, Value, json, text::key};
use anyhow::{Result, ensure};

pub const BUSES: &[&str] = &["master", "space", "effects", "ambience", "voice", "music", "interface"];
const FILE: &str = "sound.toml";

pub fn find(p: &Project, files: &[String], kind: &str, name: &str) -> Option<ThingId> {
    let all = files.iter().flat_map(|f| p.list(f)).filter(|i| i.key == kind);
    all.map(|i| i.id).find(|i| p.values(*i).is_some_and(|v| v.get(name).is_some()))
}
pub fn set(p: &mut Project, files: &[String], kind: &str, name: &str, own: &str, v: Value) -> Result<()> {
    let have = find(p, files, kind, name).or_else(|| p.table(FILE, kind));
    match have {
        Some(i) => p.set(i, &format!("{}.{own}", key(name)), v),
        None => {
            p.open_or_create(FILE)?;
            p.add_table(FILE, kind, false, json!({ name: { own: v } })).map(drop)
        }
    }
}
pub(super) fn begin(p: &mut Project, name: &str) -> Result<Made> {
    let mut files = p.open_folder("sound")?;
    if p.has(FILE) {
        p.open(FILE)?;
        files.insert(0, FILE.into());
    }
    let is_taken = BUSES.contains(&name) || find(p, &files, "bus", name).is_some();
    ensure!(!is_taken, "There is a channel {name} already");
    p.transact(&format!("New channel {name}"), |p| set(p, &files, "bus", name, "parent", json!("effects")))?;
    let made = find(p, &files, "bus", name).and_then(|i| p.info(i));
    Ok(Made { file: made.map_or_else(|| FILE.into(), |i| i.file), name: name.into() })
}
