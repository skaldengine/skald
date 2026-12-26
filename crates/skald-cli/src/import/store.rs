use super::{Job, convert::Import, ours, textures::write_set};
use crate::form;
use anyhow::Result;
use glam::Vec3;
use skald_asset::RawMesh;

impl Job<'_> {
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
    pub fn keep(&self, what: &str, dir: &str, name: &str, text: &str) -> Result<()> {
        let p = self.dir.join(dir).join(format!("{name}.toml"));
        if !p.exists() {
            skald_edit::write(&p, &text.replace("\r\n", "\n"))?;
            println!("  {what} {dir}/{name}.toml");
        }
        Ok(())
    }
    pub fn save_prefab(&self, name: &str, text: &str) -> Result<()> {
        let own = format!("prefabs/{name}.toml");
        let text = if form::of_objects(&self.dir) { form::prefab(name, text)? } else { text.into() };
        ours::write(&self.dir, &own, "Prefab    ", &format!("# {name}, ready to be placed\n{text}")).map(drop)
    }
    pub fn save_model(&self, m: &RawMesh, name: &str) -> Result<()> {
        self.own(name)?;
        m.save(&self.dir.join("models").join(format!("{name}.skraw")))
    }
}
pub fn bounds(m: &RawMesh) -> (Vec3, Vec3) {
    m.vertices.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.pos.into()), b.max(v.pos.into())))
}
