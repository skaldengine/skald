//! Ein geändertes Land in der laufenden Welt.
use super::{super::World, Follow};
use crate::{
    assets::{Assets, Height},
    land::Country,
};
use anyhow::Result;
use std::sync::Arc;

impl World {
    /// Ein geänderter Boden hebt alles neu, was auf ihm steht, auch in den Zonen
    pub(super) fn follow_land(&mut self, a: &Assets, f: &mut Follow) -> Result<()> {
        let old = self.height.as_ref().and_then(|h| h.soil::<Country>());
        let new = self.scene.land.as_ref().map(|n| a.land(n)).transpose()?;
        let same = match (&old, &new) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if same {
            return Ok(());
        }
        self.height = match new {
            // Gegraben bleibt gegraben
            Some(c) => Some(Arc::new(Height::of_land(c).with_dug(self.dug().cloned()))),
            None => a.height.clone(),
        };
        self.phys.renew_soil();
        self.renew_scape();
        let all = f.entity.iter_mut().chain(&mut f.scatter);
        all.for_each(|o| o.key = 0);
        (f.weather, f.zone) = (0, 0);
        Ok(())
    }
}
