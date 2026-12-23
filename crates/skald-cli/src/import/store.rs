//! Ergebnisse ins Spiel schreiben: Texturen, Materialien, Modelle.
use super::{Job, convert::Import, textures::write_set};
use anyhow::Result;
use glam::Vec3;
use skald_asset::RawMesh;
use std::{
    fmt::Write,
    path::{Path, PathBuf},
};

/// Vorhandene `materials.toml` lesen: Text und Inhalt, leer, wenn es sie nicht gibt
fn read(list: &Path) -> Result<(String, toml::Table)> {
    let old = if list.exists() { std::fs::read_to_string(list)? } else { String::new() };
    let known = toml::from_str(&old)?;
    Ok((old, known))
}
pub fn materials(list: &Path) -> Result<toml::Table> {
    Ok(read(list)?.1)
}
impl Job<'_> {
    pub fn list(&self) -> PathBuf {
        self.dir.join("materials.toml")
    }
    /// Textursätze schreiben, außer denen, die `skip` schon kennt
    pub fn write_sets(&self, i: &Import, skip: impl Fn(&str) -> bool) -> Result<()> {
        for s in i.sets.iter().filter(|s| !skip(&s.name)) {
            println!(
                "  Textures   textures/{}_*.png  {}",
                s.name,
                write_set(&self.doc, s, &self.dir.join("textures"))?
            );
        }
        Ok(())
    }
    /// Neue Materialien anhängen, vorhandene bleiben unangetastet
    pub fn add_materials(&self, new: &[(String, String)]) -> Result<()> {
        let list = self.list();
        let (old, known) = read(&list)?;
        let mut text = String::new();
        for (n, t) in new.iter().filter(|m| !known.contains_key(&m.0)) {
            write!(text, "[{n}]\n{t}")?;
        }
        if !text.is_empty() {
            let file = self.o.file.file_name().unwrap_or_default().to_string_lossy().replace(char::is_control, " ");
            let gap = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
            std::fs::write(list, format!("{old}{gap}\n# From {file}\n{text}"))?;
        }
        Ok(())
    }
    /// Datei `<dir>/<name>.toml` anlegen. Gibt es sie schon, bleibt sie
    pub fn keep(&self, what: &str, dir: &str, text: &str) -> Result<()> {
        let p = self.dir.join(dir).join(format!("{}.toml", self.name));
        if !p.exists() {
            std::fs::create_dir_all(self.dir.join(dir))?;
            std::fs::write(p, text.replace("\r\n", "\n"))?;
            println!("  {what} {dir}/{}.toml", self.name);
        }
        Ok(())
    }
    pub fn save_model(&self, m: &RawMesh, name: &str) -> Result<()> {
        m.save(&self.dir.join("models").join(format!("{name}.skraw")))
    }
}
/// Kleinste und größte Ecke des Modells
pub fn bounds(m: &RawMesh) -> (Vec3, Vec3) {
    m.vertices.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.pos.into()), b.max(v.pos.into())))
}
