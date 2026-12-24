//! Modelle und Texturen des fertigen Spiels, auch die, die erst aus seinen Szenen entstehen.
use super::items::{Items, mesh, set};
use anyhow::Result;
use skald_core::{
    assets::{Assets, Far, Needs},
    scene::SceneDesc,
};

impl Items {
    pub(super) fn models(&mut self, a: &Assets, need: &Needs) {
        for m in &need.models {
            self.add(a.cook.mesh_files(m).1, mesh(m));
            for (f, to) in a.cook.beside_mesh(m) {
                self.add(f, format!("cache/cooked/{to}"));
            }
        }
    }
    pub(super) fn sets(&mut self, a: &Assets, need: &Needs) {
        for s in &need.sets {
            for (f, to) in a.cook.set_files(s).1.into_iter().zip(set(s)) {
                self.add(f, to);
            }
        }
    }
    /// Fernsichten aller Zonen mit `stand_in = "auto"`. Ein fertiges Spiel kann sie nicht mehr machen
    pub(super) fn outlooks(&mut self, a: &Assets) -> Result<()> {
        let mut a = a.clone();
        a.far = Far::Now;
        for s in a.list("scenes", "toml") {
            let d = SceneDesc::load(&a, &s)?;
            if !d.zone.iter().any(|z| z.is_auto()) {
                continue;
            }
            let land = a.soil_of(&s, &d)?;
            for n in a.outlooks(&d, land.as_ref()).into_iter().flatten() {
                let need = a.outlook_needs(&n)?;
                self.models(&a, &need);
                self.sets(&a, &need);
            }
        }
        Ok(())
    }
}
