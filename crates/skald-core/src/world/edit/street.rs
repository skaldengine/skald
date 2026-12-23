//! Eine geänderte Rennstrecke in der laufenden Welt.
use super::{super::World, Follow};
use crate::assets::Assets;
use anyhow::Result;
use std::{collections::HashSet, sync::Arc};

impl World {
    /// Straße und Ideallinie sind sofort neu, und was auf ihr steht, hebt sich mit ihr. Ihr Modell bereitet der Editor
    /// nebenher auf, ihre Wände entstehen beim nächsten Bau der Welt. Eine andere Strecke baut er ganz neu
    pub(super) fn follow_track(&mut self, a: &Assets, f: &mut Follow) -> Result<()> {
        let old = self.garage.as_ref().and_then(|g| g.track.as_ref());
        let Some((t, name)) = old.zip(self.scene.track.as_ref()).filter(|(t, n)| t.name == **n) else { return Ok(()) };
        if t.road.desc == a.track_desc(name)? {
            return Ok(());
        }
        let t = Arc::new(a.track(name)?);
        if let Some(g) = &mut self.garage {
            g.track = Some(t);
        }
        let all = f.entity.iter_mut().chain(&mut f.scatter);
        all.for_each(|o| o.key = 0);
        Ok(())
    }
    /// Dinge, die keine eigene Beschreibung haben: die Straße, Räder und Teile der Autos
    pub(super) fn of_garage(&self) -> HashSet<u32> {
        let g = self.garage.iter();
        g.flat_map(|g| g.cars.values().flat_map(|c| c.things()).chain([g.road])).collect()
    }
}
