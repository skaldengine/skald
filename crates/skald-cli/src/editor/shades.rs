use super::desk::Desk;
use std::collections::BTreeSet;

impl Desk {
    pub(super) fn renew_materials(&mut self) {
        let mut mats = std::mem::take(&mut self.dev.mats);
        self.supply(|e| {
            let m = e.a.materials()?;
            let gone: BTreeSet<_> = mats.iter().map(|d| &d.0).filter(|n| m.iter().all(|d| d.0 != **n)).collect();
            if !gone.is_empty() && e.restock().is_ok() {
                e.drop_unmade(&gone);
            }
            if let Err(why) = e.use_materials(&m) {
                if !mats.is_empty() {
                    let _ = e.use_materials(&mats);
                }
                return Err(why);
            }
            e.game.world.borrow_mut().know_materials(&m);
            mats = m;
            Ok(())
        });
        self.dev.mats = mats;
    }
    pub(super) fn renew_shaders(&mut self) {
        self.supply(|e| e.renew_shaders());
        let parked = self.game.as_ref().zip(self.parked.as_ref());
        if let Some(r) = parked.map(|(s, g)| g.world.borrow_mut().know_shaders(&s.e.a)) {
            self.tell(r);
        }
        self.renew_materials();
        self.supply(|e| e.r.res.misfit());
        self.shell.ed.shaders_renewed();
    }
}
