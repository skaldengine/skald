//! Shader und Materialien, die sich im Editor geändert haben, ins Bild bringen.
use super::desk::Desk;

impl Desk {
    pub(super) fn renew_materials(&mut self) {
        // Der Dev-Modus setzt seinen Stand ein, wenn eine Textur neu ist: Es muss derselbe sein
        let mut mats = std::mem::take(&mut self.dev.mats);
        self.supply(|e| {
            let m = e.a.materials()?;
            if let Err(why) = e.use_materials(&m) {
                if !mats.is_empty() {
                    // Die alten können zu einem neuen Shader nicht mehr passen, zu beheben ist der erste Fehler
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
    /// Der Editor hat sie nebenher schon übersetzt, hier entstehen nur noch die Pipelines
    pub(super) fn renew_shaders(&mut self) {
        self.supply(|e| e.renew_shaders());
        // Auch die bearbeitete Welt, während eine andere gespielt wird
        let parked = self.game.as_ref().zip(self.parked.as_ref());
        if let Some(r) = parked.map(|(s, g)| g.world.borrow_mut().know_shaders(&s.e.a)) {
            self.tell(r);
        }
        self.renew_materials();
        self.supply(|e| e.r.res.misfit());
        self.shell.ed.shaders_renewed();
    }
}
