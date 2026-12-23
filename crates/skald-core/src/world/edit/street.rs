//! Eine geänderte Rennstrecke in der laufenden Welt.
use super::{super::World, Follow};
use crate::{assets::Assets, land::Country};
use anyhow::Result;
use skald_drive::track::TrackDesc;
use std::sync::Arc;

/// Text einer Strecke, die auf der Straße eines Landes liegt, und dieses Land, wie sie zuletzt gerechnet wurden
pub(super) type Street = (TrackDesc, Arc<Country>);

impl World {
    /// Straße und Ideallinie sind sofort neu, und was auf ihr steht, hebt sich mit ihr. Ihr Modell bereitet der Editor
    /// nebenher auf, ihre Wände entstehen beim nächsten Bau der Welt. Eine andere Strecke baut er ganz neu
    pub(super) fn follow_track(&mut self, a: &Assets, f: &mut Follow) -> Result<()> {
        let old = self.garage.as_ref().and_then(|g| g.track.as_ref());
        let Some((t, name)) = old.zip(self.scene.track.as_ref()).filter(|(t, n)| t.name == **n) else { return Ok(()) };
        let d = a.track_desc(name)?;
        let t = if d.on_land() {
            // Ihr Verlauf steht nicht in ihrer Datei: Erst die fertige Strecke sagt, ob er ein anderer ist
            let land = a.land(&d.land)?;
            if f.street.as_ref().is_some_and(|(o, l)| *o == d && Arc::ptr_eq(l, &land)) {
                return Ok(());
            }
            let new = a.track(name)?;
            let same = new.road.desc == t.road.desc;
            f.street = Some((d, land));
            if same {
                return Ok(());
            }
            new
        } else if t.road.desc == d {
            return Ok(());
        } else {
            a.track(name)?
        };
        if let Some(g) = &mut self.garage {
            g.track = Some(Arc::new(t));
        }
        let all = f.entity.iter_mut().chain(&mut f.scatter);
        all.for_each(|o| o.key = 0);
        Ok(())
    }
}
