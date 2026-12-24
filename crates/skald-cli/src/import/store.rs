//! Ergebnisse ins Spiel schreiben: Texturen und Modelle. Materialien schreibt `merge.rs`.
use super::{Job, convert::Import, ours, textures::write_set};
use anyhow::Result;
use glam::Vec3;
use skald_asset::RawMesh;

impl Job<'_> {
    /// Textursätze schreiben, außer denen, die `skip` schon kennt
    pub fn write_sets(&self, i: &Import, skip: impl Fn(&str) -> bool) -> Result<()> {
        self.claim(i.sets.iter().map(|s| s.name.as_str()).filter(|n| !skip(n)))?;
        for s in i.sets.iter().filter(|s| !skip(&s.name)) {
            println!(
                "  Textures   textures/{}_*.png  {}",
                s.name,
                write_set(&self.doc, s, &self.dir.join("textures"))?
            );
        }
        Ok(())
    }
    /// Datei `<dir>/<name>.toml` anlegen. Gibt es sie schon, bleibt sie
    pub fn keep(&self, what: &str, dir: &str, name: &str, text: &str) -> Result<()> {
        let p = self.dir.join(dir).join(format!("{name}.toml"));
        if !p.exists() {
            // Eine halbe Datei bliebe für immer, weil der nächste Import sie stehen lässt
            skald_edit::write(&p, &text.replace("\r\n", "\n"))?;
            println!("  {what} {dir}/{name}.toml");
        }
        Ok(())
    }
    /// `prefabs/<name>.toml`. Mit dem Modell ändern sich sein Festkörper und seine Lampen, es sei denn, jemand hat sie
    /// von Hand anders gemacht
    pub fn save_prefab(&self, name: &str, text: &str) -> Result<()> {
        let own = format!("prefabs/{name}.toml");
        ours::write(&self.dir, &own, "Prefab    ", &format!("# {name}, ready to be placed\n{text}")).map(drop)
    }
    pub fn save_model(&self, m: &RawMesh, name: &str) -> Result<()> {
        self.own(name)?;
        m.save(&self.dir.join("models").join(format!("{name}.skraw")))
    }
}
/// Kleinste und größte Ecke des Modells
pub fn bounds(m: &RawMesh) -> (Vec3, Vec3) {
    m.vertices.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.pos.into()), b.max(v.pos.into())))
}
