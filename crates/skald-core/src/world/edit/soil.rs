use super::{super::World, Follow};
use crate::{
    assets::{Assets, Height},
    land::Country,
};
use anyhow::Result;
use std::sync::Arc;

impl World {
    pub(super) fn follow_land(&mut self, a: &Assets, f: &mut Follow) -> Result<()> {
        let old = self.height.as_ref().and_then(|h| h.soil::<Country>());
        let new = match (self.scene.under.0.take(), &self.scene.land) {
            (Some(land), _) => Height::of_land(land).soil::<Country>(),
            (None, Some(n)) => Some(a.land(n)?),
            (None, None) => None,
        };
        let same = match (&old, &new) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if same {
            return Ok(());
        }
        self.height = match new {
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
