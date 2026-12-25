//! `settings.toml` im Ordner des Benutzers. Eine kaputte, alte oder von Hand verschriebene Datei verhindert nie den
//! Start: was nicht passt, bekommt seine Vorgabe und eine Warnung, alles Übrige gilt.
use super::{Saved, Settings, Val};
use crate::input::{Device, button};
use anyhow::Result;
use std::{path::Path, sync::OnceLock};
use toml::{Table, Value};

const WELCOMED: &str = "game.welcomed";
const HEAD: &str = "# Settings of this game. Delete a line to get its default back, delete the file to start over.\n";

impl Settings {
    /// Datei einlesen. Rückgabe: Sätze über alles, was nicht zu gebrauchen war
    pub fn read(&mut self, p: &Path) -> Vec<String> {
        let t = match skald_files::user::read(p) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return vec![],
            Err(e) => return vec![format!("The settings could not be read: {e}")],
        };
        let mut bad = self.take(&t);
        if !bad.is_empty() {
            bad.push(match skald_files::keep_copy(p, t.as_bytes()) {
                Ok(kept) => format!("The file as it was is kept as {}", kept.display()),
                Err(e) => format!("No copy of the file could be kept: {e}"),
            });
        }
        bad
    }
    pub(super) fn take(&mut self, text: &str) -> Vec<String> {
        self.saved = Saved::default();
        let mut bad = vec![];
        let t: Table = match toml::from_str(text) {
            Ok(t) => t,
            // Eine einzige verdorbene Zeile soll nicht alles kosten
            Err(_) => {
                bad.push("The settings file is damaged, only its readable lines were used".into());
                salvage(text)
            }
        };
        // Zuerst die Stufe, sie bestimmt die Vorgaben der anderen
        if let Some(v) = t.get("graphics").and_then(|g| g.get("preset")).and_then(Val::of) {
            bad.extend(self.set(super::PRESET, v).err());
        }
        for (group, part) in &t {
            let Some(part) = part.as_table() else { continue };
            let device = Device::of(group);
            for (name, v) in part {
                let key = format!("{group}.{name}");
                match (device, Val::of(v)) {
                    _ if key == super::PRESET => {}
                    (None, Some(Val::Bool(on))) if key == WELCOMED => self.saved.welcomed = on,
                    (Some(d), _) => bad.extend(self.take_bind(d, name, v)),
                    _ if self.catalog.get(&key).is_none() => bad.push(format!("Unknown option '{key}'")),
                    (_, Some(v)) => bad.extend(self.set(&key, v).err()),
                    _ => bad.push(format!("'{key}' has no usable value")),
                }
            }
        }
        bad
    }
    fn take_bind(&mut self, d: Device, name: &str, v: &Value) -> Option<String> {
        let what = format!("{}.{name}", d.name());
        if self.actions.get(name).is_none_or(|a| a.fixed) {
            return Some(format!("'{what}': there is no such action"));
        }
        let list = v.as_array().map(|a| a.iter().filter_map(|x| Some(x.as_str()?.to_string())).collect::<Vec<_>>());
        let Some(list) = list else { return Some(format!("'{what}' must be a list of keys")) };
        if let Some(e) = list.iter().find_map(|k| button::check(d, k).err()) {
            return Some(format!("'{what}': {}", e.to_string().split(". ").next().unwrap_or_default()));
        }
        self.saved.binds.insert(what, list);
        None
    }
    /// Erst daneben schreiben, dann umbenennen: ein Absturz lässt die alte Datei stehen
    pub fn write(&self, p: &Path) -> Result<()> {
        Ok(skald_files::save(p, self.text()?.as_bytes())?)
    }
    pub(super) fn text(&self) -> Result<String> {
        let mut t = Table::new();
        let mut put = |key: &str, v: Value| {
            let (g, n) = key.split_once('.').unwrap_or(("game", key));
            if let Value::Table(g) = t.entry(g).or_insert_with(|| Table::new().into()) {
                g.insert(n.into(), v);
            }
        };
        if !self.saved.preset.is_empty() {
            put(super::PRESET, self.saved.preset.clone().into());
        }
        if self.saved.welcomed {
            put(WELCOMED, true.into());
        }
        self.saved.values.iter().for_each(|(k, v)| put(k, v.toml()));
        self.saved.binds.iter().for_each(|(k, v)| put(k, v.clone().into()));
        Ok(format!("{HEAD}\n{}", toml::to_string(&t)?))
    }
}
/// Zeile für Zeile lesen, was sich noch lesen lässt
fn salvage(text: &str) -> Table {
    let (mut all, mut group) = (Table::new(), String::new());
    for l in text.lines() {
        if let Some(g) = l.trim().strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            group = g.into();
        } else if let Ok(t) = toml::from_str::<Table>(l)
            && let Value::Table(g) = all.entry(group.clone()).or_insert_with(|| Table::new().into())
        {
            g.extend(t);
        }
    }
    all
}
/// Sprache des Betriebssystems, z. B. `de`
pub fn system_language() -> &'static str {
    static L: OnceLock<String> = OnceLock::new();
    L.get_or_init(|| {
        // Eine leere Angabe zählt nicht, dann gilt die nächste
        let told = |v: &&str| std::env::var(v).ok().filter(|t| !t.is_empty());
        let t = native().or_else(|| ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(told));
        t.unwrap_or_default().split(['-', '_', '.']).next().unwrap_or_default().to_lowercase()
    })
}
#[cfg(windows)]
fn native() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
    }
    let mut b = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(b.as_mut_ptr(), b.len() as i32) };
    (n > 1).then(|| String::from_utf16_lossy(&b[..n as usize - 1]))
}
#[cfg(not(windows))]
fn native() -> Option<String> {
    None
}
