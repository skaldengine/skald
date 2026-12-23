//! Sicherung neben den Dateien: Stürzt der Editor ab, ist das Ungespeicherte noch da.
use super::Project;
use crate::json;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

#[derive(Serialize, Deserialize)]
struct Side {
    files: BTreeMap<String, Kept>,
}
#[derive(Serialize, Deserialize)]
struct Kept {
    text: String,
    /// Wie die Datei auf der Platte aussah, als die Sicherung entstand
    disk: Option<String>,
}
impl Project {
    /// Alles Ungespeicherte in eine Datei schreiben, z. B. `cache/edit/valley.json`. Gibt es nichts, wird sie gelöscht.
    pub fn autosave(&self, to: &Path) -> Result<()> {
        let one = |n: &String| {
            let f = &self.files[n];
            (n.clone(), Kept { text: f.text(), disk: f.disk.as_ref().map(|d| d.text.to_string()) })
        };
        let files: BTreeMap<_, _> = self.unsaved_files().iter().map(one).collect();
        if files.is_empty() {
            std::fs::remove_file(to).ok();
            return Ok(());
        }
        super::disk::write(to, &json!(Side { files }).to_string())
    }
    /// Eine Sicherung zurückholen: als ein Schritt, den man wieder zurücknehmen kann. Was seitdem auf der Platte
    /// geändert wurde, bleibt erhalten. Rückgabe: die betroffenen Dateien
    pub fn restore(&mut self, from: &Path) -> Result<Vec<String>> {
        let text = std::fs::read_to_string(from).with_context(|| format!("{} is missing", from.display()))?;
        let side: Side = serde_json::from_str(&text).with_context(|| from.display().to_string())?;
        let mut done = vec![];
        for (n, k) in side.files {
            self.open_or_create(&n)?;
            self.edit("Restore unsaved changes", |p| p.bring(&n, &k.text, k.disk.as_deref()))?;
            done.push(n);
        }
        Ok(done)
    }
}
