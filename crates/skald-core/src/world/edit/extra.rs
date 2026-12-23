//! Was keine eigenen Dinge in der Welt hat, im Editor aber genauso sofort folgen muss: Aufkleber.
use super::{super::World, plan::hash};
use anyhow::{Context, Result};

/// Inhalt, den die Welt gerade zeigt
#[derive(Default)]
pub(super) struct Extra {
    decal: u64,
}
impl Extra {
    pub fn adopt(w: &World) -> Self {
        Self { decal: hash(&w.scene.decal) }
    }
}
impl World {
    /// Nach allem anderen, `self.scene` ist schon die neue
    pub(super) fn follow_extra(&mut self, f: &mut Extra, bad: &mut Option<anyhow::Error>) {
        if let Err(e) = self.follow_decals(f) {
            bad.get_or_insert(e);
        }
    }
    /// Passt einer nicht, bleiben alle, wie sie waren, bis er passt
    fn follow_decals(&mut self, f: &mut Extra) -> Result<()> {
        let now = hash(&self.scene.decal);
        if now != f.decal {
            for (i, d) in self.scene.decal.iter().enumerate() {
                self.check_decal(d).with_context(|| format!("[[decal]] no. {}", i + 1))?;
            }
            self.collect_decals();
            f.decal = now;
        }
        // Auch eine Zone kann welche gebracht haben
        self.hand_on_decals();
        Ok(())
    }
}
